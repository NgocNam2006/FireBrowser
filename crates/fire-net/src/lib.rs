use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use image::imageops::FilterType;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs;
use std::io::Read;
use std::path::Path;
use std::time::Duration;
use thiserror::Error;
use url::Url;

pub const MOBILE_USER_AGENT: &str =
    "Mozilla/5.0 (Linux; Android 14; Mobile) FireBrowser/0.0.1-beta.1";
pub const DESKTOP_USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) FireBrowser/0.0.1-beta.1";

const DEFAULT_AD_DOMAINS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "adservice.google.com",
    "pagead2.googlesyndication.com",
    "google-analytics.com",
    "googletagmanager.com",
    "taboola.com",
    "outbrain.com",
    "adnxs.com",
    "criteo.com",
    "pubmatic.com",
    "rubiconproject.com",
    "moatads.com",
    "adsrvr.org",
    "amazon-adsystem.com",
    "adcolony.com",
    "applovin.com",
    "unityads.unity3d.com",
    "vungle.com",
    "scorecardresearch.com",
    "quantserve.com",
    "zedo.com",
    "popads.net",
    "propellerads.com",
    "mgid.com",
    "revcontent.com",
    "adroll.com",
    "hotjar.com",
    "mixpanel.com",
];

const DEFAULT_AD_PATH_PATTERNS: &[&str] = &[
    "/pagead/",
    "/adserver/",
    "/ads/banner",
    "/doubleclick/",
    "/sponsored-ads/",
    "/track/pixel",
];

#[derive(Debug, Error)]
pub enum NetError {
    #[error("invalid URL: {0}")]
    InvalidUrl(#[from] url::ParseError),
    #[error("request blocked by FireBrowser AdBlock: {0}")]
    BlockedByAdBlock(String),
    #[error("HTTP/HTTPS transport error: {0}")]
    Transport(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdBlocker {
    pub enabled: bool,
    pub blocked_count: u64,
    blocked_domains: HashSet<String>,
    allowlist_domains: HashSet<String>,
}

impl Default for AdBlocker {
    fn default() -> Self {
        Self::new()
    }
}

impl AdBlocker {
    pub fn new() -> Self {
        let blocked_domains = DEFAULT_AD_DOMAINS
            .iter()
            .map(|d| (*d).to_string())
            .collect();
        Self {
            enabled: true,
            blocked_count: 0,
            blocked_domains,
            allowlist_domains: HashSet::new(),
        }
    }

    pub fn toggle(&mut self) -> bool {
        self.enabled = !self.enabled;
        self.enabled
    }

    pub fn add_custom_domain(&mut self, domain: &str) {
        let normalized = domain.trim().to_ascii_lowercase();
        if !normalized.is_empty() {
            self.blocked_domains.insert(normalized);
        }
    }

    pub fn allow_domain(&mut self, domain: &str) {
        let normalized = domain.trim().to_ascii_lowercase();
        if !normalized.is_empty() {
            self.allowlist_domains.insert(normalized);
        }
    }

    pub fn should_block(&self, raw_url: &str) -> bool {
        if !self.enabled {
            return false;
        }
        let Ok(parsed) = Url::parse(raw_url) else {
            return false;
        };
        let Some(host) = parsed.host_str() else {
            return false;
        };
        let host_lower = host.to_ascii_lowercase();
        if self.is_domain_listed(&host_lower, &self.allowlist_domains) {
            return false;
        }
        if self.is_domain_listed(&host_lower, &self.blocked_domains) {
            return true;
        }
        let path_lower = parsed.path().to_ascii_lowercase();
        DEFAULT_AD_PATH_PATTERNS
            .iter()
            .any(|pattern| path_lower.contains(pattern))
    }

    pub fn check_and_record(&mut self, raw_url: &str) -> bool {
        if self.should_block(raw_url) {
            self.blocked_count = self.blocked_count.saturating_add(1);
            true
        } else {
            false
        }
    }

    fn is_domain_listed(&self, host: &str, set: &HashSet<String>) -> bool {
        if set.contains(host) {
            return true;
        }
        let mut rest = host;
        while let Some((_, suffix)) = rest.split_once('.') {
            if set.contains(suffix) {
                return true;
            }
            rest = suffix;
        }
        false
    }
}

#[derive(Debug, Clone)]
pub struct RequestOptions {
    pub desktop_mode: bool,
    pub https_only: bool,
    pub do_not_track: bool,
    pub timeout_secs: u64,
}

impl Default for RequestOptions {
    fn default() -> Self {
        Self {
            desktop_mode: false,
            https_only: false,
            do_not_track: true,
            timeout_secs: 15,
        }
    }
}

#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub final_url: String,
    pub status: u16,
    pub content_type: String,
    pub body: Vec<u8>,
}

impl HttpResponse {
    pub fn text_lossy(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

#[derive(Debug, Default, Clone)]
pub struct HttpClient;

impl HttpClient {
    pub fn new() -> Self {
        Self
    }

    pub fn fetch(
        &self,
        raw_url: &str,
        options: &RequestOptions,
        adblock: &mut AdBlocker,
    ) -> Result<HttpResponse, NetError> {
        let mut parsed = Url::parse(raw_url)?;
        if options.https_only && parsed.scheme() == "http" {
            let _ = parsed.set_scheme("https");
        }
        let target = parsed.to_string();
        if adblock.check_and_record(&target) {
            return Err(NetError::BlockedByAdBlock(target));
        }

        let agent = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(options.timeout_secs))
            .timeout_read(Duration::from_secs(options.timeout_secs))
            .redirects(8)
            .build();

        let ua = if options.desktop_mode {
            DESKTOP_USER_AGENT
        } else {
            MOBILE_USER_AGENT
        };

        let mut req = agent
            .get(&target)
            .set("User-Agent", ua)
            .set(
                "Accept",
                "text/html,application/xhtml+xml,text/css,*/*;q=0.8",
            )
            .set("Accept-Language", "vi-VN,vi;q=0.9,en-US;q=0.8,en;q=0.7");

        if options.do_not_track {
            req = req.set("DNT", "1");
        }

        let resp = match req.call() {
            Ok(r) => r,
            Err(ureq::Error::Status(_, r)) => r,
            Err(e) => return Err(NetError::Transport(e.to_string())),
        };

        let final_url = resp.get_url().to_string();
        let status = resp.status();
        let content_type = resp.content_type().to_string();
        let mut body = Vec::new();
        resp.into_reader()
            .take(8 * 1024 * 1024)
            .read_to_end(&mut body)?;

        Ok(HttpResponse {
            final_url,
            status,
            content_type,
            body,
        })
    }

    pub fn download_to_file(
        &self,
        raw_url: &str,
        dest: &Path,
        options: &RequestOptions,
        adblock: &mut AdBlocker,
    ) -> Result<usize, NetError> {
        let resp = self.fetch(raw_url, options, adblock)?;
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(dest, &resp.body)?;
        Ok(resp.body.len())
    }

    pub fn fetch_image(
        &self,
        raw_url: &str,
        max_width: u32,
        options: &RequestOptions,
        adblock: &mut AdBlocker,
    ) -> Result<DecodedImage, NetError> {
        let resp = self.fetch(raw_url, options, adblock)?;
        decode_image_bytes(&resp.body, max_width)
            .ok_or_else(|| NetError::Transport("unsupported or corrupt image format".to_string()))
    }
}

#[derive(Debug, Clone)]
pub struct DecodedImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

pub fn decode_image_bytes(bytes: &[u8], max_width: u32) -> Option<DecodedImage> {
    let img = image::load_from_memory(bytes).ok()?;
    let resized = if max_width > 0 && img.width() > max_width {
        let new_h =
            ((img.height() as f32 * (max_width as f32 / img.width() as f32)).round() as u32).max(1);
        img.resize(max_width, new_h, FilterType::Triangle)
    } else {
        img
    };
    let rgba = resized.to_rgba8();
    Some(DecodedImage {
        width: rgba.width(),
        height: rgba.height(),
        rgba: rgba.into_raw(),
    })
}

/// Fetches live autocomplete search suggestions from Google Suggest.
pub fn fetch_google_suggestions(query: &str) -> Vec<String> {
    let trimmed = query.trim();
    if trimmed.is_empty() || trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return Vec::new();
    }
    let Ok(mut url) = Url::parse("https://suggestqueries.google.com/complete/search") else {
        return Vec::new();
    };
    url.query_pairs_mut()
        .append_pair("client", "firefox")
        .append_pair("hl", "vi")
        .append_pair("q", trimmed);

    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(3))
        .timeout_read(Duration::from_secs(3))
        .build();

    let Ok(resp) = agent
        .get(url.as_str())
        .set("User-Agent", MOBILE_USER_AGENT)
        .set("Accept", "application/json")
        .call()
    else {
        return Vec::new();
    };

    let Ok(raw) = resp.into_string() else {
        return Vec::new();
    };
    parse_google_suggestions_json(&raw)
}

pub fn parse_google_suggestions_json(raw: &str) -> Vec<String> {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(raw) else {
        return Vec::new();
    };
    let Some(arr) = val.as_array() else {
        return Vec::new();
    };
    let Some(items) = arr.get(1).and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|v| v.as_str().map(ToOwned::to_owned))
        .take(7)
        .collect()
}

pub fn resolve_url(base: &str, href: &str) -> Option<String> {
    let trimmed = href.trim();
    if trimmed.is_empty() || trimmed.starts_with("javascript:") || trimmed.starts_with("mailto:") {
        return None;
    }
    if let Ok(abs) = Url::parse(trimmed) {
        return Some(abs.to_string());
    }
    let base_url = Url::parse(base).ok()?;
    base_url.join(trimmed).ok().map(|u| u.to_string())
}

#[derive(Debug, Clone)]
pub struct GoogleOAuthPkce {
    pub code_verifier: String,
    pub code_challenge: String,
    pub state: String,
}

impl GoogleOAuthPkce {
    pub fn generate() -> Self {
        let mut verifier_bytes = [0u8; 32];
        let mut state_bytes = [0u8; 16];
        rand::thread_rng().fill_bytes(&mut verifier_bytes);
        rand::thread_rng().fill_bytes(&mut state_bytes);

        let code_verifier = URL_SAFE_NO_PAD.encode(verifier_bytes);
        let digest = Sha256::digest(code_verifier.as_bytes());
        let code_challenge = URL_SAFE_NO_PAD.encode(digest);
        let state = URL_SAFE_NO_PAD.encode(state_bytes);

        Self {
            code_verifier,
            code_challenge,
            state,
        }
    }

    pub fn build_auth_url(&self, client_id: &str, redirect_uri: &str) -> Result<String, NetError> {
        let mut auth_url = Url::parse("https://accounts.google.com/o/oauth2/v2/auth")?;
        auth_url
            .query_pairs_mut()
            .append_pair("client_id", client_id)
            .append_pair("redirect_uri", redirect_uri)
            .append_pair("response_type", "code")
            .append_pair("scope", "openid email profile")
            .append_pair("code_challenge", &self.code_challenge)
            .append_pair("code_challenge_method", "S256")
            .append_pair("state", &self.state)
            .append_pair("access_type", "offline")
            .append_pair("prompt", "select_account");
        Ok(auth_url.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adblock_blocks_known_ad_domains_and_subdomains() {
        let mut ab = AdBlocker::new();
        assert!(ab.check_and_record("https://pagead2.googlesyndication.com/pagead/js/ads.js"));
        assert!(ab.check_and_record("https://sub.doubleclick.net/track"));
        assert!(!ab.check_and_record("https://example.com/index.html"));
        assert_eq!(ab.blocked_count, 2);

        ab.toggle();
        assert!(!ab.check_and_record("https://doubleclick.net/ad"));
        assert_eq!(ab.blocked_count, 2);
    }

    #[test]
    fn resolve_relative_and_absolute_urls() {
        assert_eq!(
            resolve_url("https://example.com/docs/intro.html", "guide.html").as_deref(),
            Some("https://example.com/docs/guide.html")
        );
        assert_eq!(
            resolve_url("https://example.com/", "https://rust-lang.org").as_deref(),
            Some("https://rust-lang.org/")
        );
        assert_eq!(
            resolve_url("https://example.com/", "javascript:void(0)"),
            None
        );
    }

    #[test]
    fn google_oauth_pkce_generates_valid_url() {
        let pkce = GoogleOAuthPkce::generate();
        let url = pkce
            .build_auth_url("demo-client-id", "http://127.0.0.1:43821/callback")
            .expect("valid oauth url");
        assert!(url.contains("accounts.google.com/o/oauth2/v2/auth"));
        assert!(url.contains("code_challenge_method=S256"));
        assert!(url.contains("client_id=demo-client-id"));
    }

    #[test]
    fn parses_google_suggest_json_response() {
        let sample = r#"["rust",["rust programming","rust android","rust browser"]]"#;
        let suggestions = parse_google_suggestions_json(sample);
        assert_eq!(
            suggestions,
            vec!["rust programming", "rust android", "rust browser"]
        );
    }
}
