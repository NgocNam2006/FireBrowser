use html5ever::parse_document;
use html5ever::tendril::TendrilSink;
use markup5ever_rcdom::{Handle, NodeData, RcDom};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const AD_CLASS_OR_ID_TOKENS: &[&str] = &[
    "adsbygoogle",
    "ad-banner",
    "ad-container",
    "ad-slot",
    "adsbox",
    "sponsored-post",
    "sponsored-banner",
    "popup-ad",
];

const HIDDEN_OR_SR_TOKENS: &[&str] = &[
    "sr-only",
    "visually-hidden",
    "screen-reader-text",
    "skip-to-content",
    "d-none",
    "hidden",
    "dropdown-menu",
    "header-menu-wrapper",
    "header-menu",
    "mega-menu",
    "offscreen",
    "assistive-text",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContentKind {
    Html,
    Json,
    RssAtom,
    PlainText,
    Image,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DomNode {
    Element {
        tag: String,
        attrs: BTreeMap<String, String>,
        children: Vec<DomNode>,
    },
    Text(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkEntry {
    pub text: String,
    pub href: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReaderArticle {
    pub title: String,
    pub paragraphs: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct HtmlDocument {
    pub kind: ContentKind,
    pub title: String,
    pub description: String,
    pub root: DomNode,
    pub inline_styles: Vec<String>,
    pub stylesheet_hrefs: Vec<String>,
    pub image_srcs: Vec<String>,
    pub links: Vec<LinkEntry>,
    pub blocked_ad_nodes: usize,
}

impl HtmlDocument {
    pub fn parse_response(body: &[u8], content_type: &str, url: &str, filter_ads: bool) -> Self {
        let ct = content_type.to_ascii_lowercase();
        if ct.starts_with("image/") {
            let mut attrs = BTreeMap::new();
            attrs.insert("src".to_string(), url.to_string());
            attrs.insert("alt".to_string(), "Image".to_string());
            return Self {
                kind: ContentKind::Image,
                title: url.to_string(),
                description: String::new(),
                root: DomNode::Element {
                    tag: "document".to_string(),
                    attrs: BTreeMap::new(),
                    children: vec![DomNode::Element {
                        tag: "img".to_string(),
                        attrs,
                        children: Vec::new(),
                    }],
                },
                inline_styles: Vec::new(),
                stylesheet_hrefs: Vec::new(),
                image_srcs: vec![url.to_string()],
                links: Vec::new(),
                blocked_ad_nodes: 0,
            };
        }

        let text = String::from_utf8_lossy(body);

        if ct.contains("json")
            || ((text.trim_start().starts_with('{') || text.trim_start().starts_with('['))
                && serde_json::from_str::<serde_json::Value>(&text).is_ok())
        {
            return Self::parse_json(&text, url);
        }

        if ct.contains("rss")
            || ct.contains("atom")
            || (ct.contains("xml") && (text.contains("<rss") || text.contains("<feed")))
        {
            return Self::parse_rss_or_atom(&text, url);
        }

        if ct.starts_with("text/plain") {
            return Self::parse_plain_text(&text, url);
        }

        Self::parse(&text, filter_ads)
    }

    pub fn parse_json(raw: &str, url: &str) -> Self {
        let formatted = serde_json::from_str::<serde_json::Value>(raw)
            .and_then(|v| serde_json::to_string_pretty(&v))
            .unwrap_or_else(|_| raw.to_string());
        let html = format!(
            "<html><head><title>JSON Viewer</title></head><body><h1>JSON Viewer</h1><p>{url}</p><pre>{}</pre></body></html>",
            escape_html(&formatted)
        );
        let mut doc = Self::parse(&html, false);
        doc.kind = ContentKind::Json;
        doc
    }

    pub fn parse_plain_text(raw: &str, url: &str) -> Self {
        let html = format!(
            "<html><head><title>{url}</title></head><body><h1>Văn bản thuần</h1><pre>{}</pre></body></html>",
            escape_html(raw)
        );
        let mut doc = Self::parse(&html, false);
        doc.kind = ContentKind::PlainText;
        doc
    }

    pub fn parse_rss_or_atom(xml: &str, url: &str) -> Self {
        let mut html = String::from("<html><head><title>RSS / Atom Feed</title></head><body>");
        let feed_title = extract_xml_tag(xml, "title").unwrap_or_else(|| url.to_string());
        html.push_str(&format!("<h1>{}</h1>", escape_html(&feed_title)));

        let mut cursor = xml;
        let mut count = 0usize;
        while count < 25 {
            let next_pos = cursor.find("<item").or_else(|| cursor.find("<entry"));
            let Some(start) = next_pos else {
                break;
            };
            let rest = &cursor[start..];
            let end_tag = if rest.starts_with("<item") {
                "</item>"
            } else {
                "</entry>"
            };
            let Some(end) = rest.find(end_tag) else {
                break;
            };
            let block = &rest[..end];
            if let Some(title) = extract_xml_tag(block, "title") {
                let link = extract_xml_tag(block, "link")
                    .or_else(|| extract_xml_attr(block, "link", "href"));
                if let Some(href) = link {
                    html.push_str(&format!(
                        "<h3><a href=\"{}\">{}</a></h3>",
                        escape_html(&href),
                        escape_html(&title)
                    ));
                } else {
                    html.push_str(&format!("<h3>{}</h3>", escape_html(&title)));
                }
                if let Some(desc) = extract_xml_tag(block, "description")
                    .or_else(|| extract_xml_tag(block, "summary"))
                {
                    html.push_str(&format!("<p>{}</p>", escape_html(&strip_tags(&desc))));
                }
                html.push_str("<hr>");
                count += 1;
            }
            cursor = &rest[end + end_tag.len()..];
        }

        html.push_str("</body></html>");
        let mut doc = Self::parse(&html, false);
        doc.kind = ContentKind::RssAtom;
        doc.title = feed_title;
        doc
    }

    pub fn parse(html: &str, filter_ads: bool) -> Self {
        let dom = parse_document(RcDom::default(), Default::default())
            .from_utf8()
            .read_from(&mut html.as_bytes())
            .unwrap_or_default();

        let mut ctx = ExtractContext {
            title: String::new(),
            description: String::new(),
            inline_styles: Vec::new(),
            stylesheet_hrefs: Vec::new(),
            image_srcs: Vec::new(),
            links: Vec::new(),
            filter_ads,
            blocked_ad_nodes: 0,
        };

        let root = convert_handle(&dom.document, &mut ctx).unwrap_or(DomNode::Element {
            tag: "document".to_string(),
            attrs: BTreeMap::new(),
            children: Vec::new(),
        });

        // Prioritize <main> landmark if the page has one, avoiding giant boilerplate nav dumps
        let preferred_root = find_landmark(&root, "main")
            .or_else(|| find_landmark(&root, "article"))
            .unwrap_or(root);

        let mut doc = Self {
            kind: ContentKind::Html,
            title: ctx.title.trim().to_string(),
            description: ctx.description.trim().to_string(),
            root: preferred_root,
            inline_styles: ctx.inline_styles,
            stylesheet_hrefs: ctx.stylesheet_hrefs,
            image_srcs: ctx.image_srcs,
            links: ctx.links,
            blocked_ad_nodes: ctx.blocked_ad_nodes,
        };

        // Never render a completely blank screen for JS-only SPA shells
        if doc.plain_text_lines().is_empty() && doc.image_srcs.is_empty() {
            let mut fallback_children = Vec::new();
            let heading = if doc.title.is_empty() {
                "Trang web yêu cầu JavaScript".to_string()
            } else {
                doc.title.clone()
            };
            fallback_children.push(DomNode::Element {
                tag: "h1".to_string(),
                attrs: BTreeMap::new(),
                children: vec![DomNode::Text(heading)],
            });
            if !doc.description.is_empty() {
                fallback_children.push(DomNode::Element {
                    tag: "p".to_string(),
                    attrs: BTreeMap::new(),
                    children: vec![DomNode::Text(doc.description.clone())],
                });
            }
            fallback_children.push(DomNode::Element {
                tag: "p".to_string(),
                attrs: BTreeMap::new(),
                children: vec![DomNode::Text(
                    "Trang này sử dụng nhiều JavaScript để hiển thị nội dung. Bạn có thể dùng thanh tìm kiếm phía trên hoặc bật 'Xem bản máy tính' trong Menu.".to_string(),
                )],
            });
            doc.root = DomNode::Element {
                tag: "document".to_string(),
                attrs: BTreeMap::new(),
                children: fallback_children,
            };
        }

        doc
    }

    pub fn extract_reader_mode(&self) -> ReaderArticle {
        let mut paragraphs = Vec::new();
        collect_reader_paragraphs(&self.root, &mut paragraphs);
        ReaderArticle {
            title: if self.title.is_empty() {
                "FireBrowser Reader".to_string()
            } else {
                self.title.clone()
            },
            paragraphs,
        }
    }

    pub fn find_in_page(&self, query: &str) -> Vec<String> {
        let needle = query.trim().to_lowercase();
        if needle.is_empty() {
            return Vec::new();
        }
        let mut matches = Vec::new();
        collect_text_matches(&self.root, &needle, &mut matches);
        matches
    }

    pub fn plain_text_lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        collect_plain_lines(&self.root, &mut lines);
        lines
    }
}

struct ExtractContext {
    title: String,
    description: String,
    inline_styles: Vec<String>,
    stylesheet_hrefs: Vec<String>,
    image_srcs: Vec<String>,
    links: Vec<LinkEntry>,
    filter_ads: bool,
    blocked_ad_nodes: usize,
}

fn is_ad_element(attrs: &BTreeMap<String, String>) -> bool {
    for key in ["id", "class", "data-ad-slot"] {
        if let Some(val) = attrs.get(key) {
            let lower = val.to_ascii_lowercase();
            if key == "data-ad-slot" && !lower.is_empty() {
                return true;
            }
            if AD_CLASS_OR_ID_TOKENS
                .iter()
                .any(|token| lower.contains(token))
            {
                return true;
            }
        }
    }
    false
}

fn is_hidden_or_boilerplate(attrs: &BTreeMap<String, String>) -> bool {
    if attrs.contains_key("hidden") {
        return true;
    }
    if attrs
        .get("aria-hidden")
        .map(|v| v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
    {
        return true;
    }
    if let Some(style) = attrs.get("style") {
        let compact = style.replace(' ', "").to_ascii_lowercase();
        if compact.contains("display:none") || compact.contains("visibility:hidden") {
            return true;
        }
    }
    if let Some(class) = attrs.get("class") {
        let lower = class.to_ascii_lowercase();
        for tok in lower.split_whitespace() {
            if HIDDEN_OR_SR_TOKENS.contains(&tok) {
                return true;
            }
        }
    }
    false
}

fn convert_handle(handle: &Handle, ctx: &mut ExtractContext) -> Option<DomNode> {
    match &handle.data {
        NodeData::Document => {
            let children = handle
                .children
                .borrow()
                .iter()
                .filter_map(|c| convert_handle(c, ctx))
                .collect();
            Some(DomNode::Element {
                tag: "document".to_string(),
                attrs: BTreeMap::new(),
                children,
            })
        }
        NodeData::Text { contents } => {
            let text = normalize_whitespace(&contents.borrow());
            if text.is_empty() {
                None
            } else {
                Some(DomNode::Text(text))
            }
        }
        NodeData::Element { name, attrs, .. } => {
            let tag = name.local.to_string().to_ascii_lowercase();
            if matches!(
                tag.as_str(),
                "script" | "noscript" | "template" | "svg" | "canvas" | "dialog"
            ) {
                return None;
            }

            let mut attr_map = BTreeMap::new();
            for attr in attrs.borrow().iter() {
                attr_map.insert(
                    attr.name.local.to_string().to_ascii_lowercase(),
                    attr.value.to_string(),
                );
            }

            if is_hidden_or_boilerplate(&attr_map) {
                return None;
            }

            if ctx.filter_ads && is_ad_element(&attr_map) {
                ctx.blocked_ad_nodes += 1;
                return None;
            }

            if tag == "meta" {
                if let (Some(name_val), Some(content)) =
                    (attr_map.get("name"), attr_map.get("content"))
                {
                    if name_val.eq_ignore_ascii_case("description") && ctx.description.is_empty() {
                        ctx.description = content.clone();
                    }
                }
                if let (Some(prop), Some(content)) =
                    (attr_map.get("property"), attr_map.get("content"))
                {
                    if prop.eq_ignore_ascii_case("og:image") && !content.trim().is_empty() {
                        ctx.image_srcs.push(content.trim().to_string());
                    }
                }
                return None;
            }

            if tag == "style" {
                let css = collect_raw_text(handle);
                if !css.trim().is_empty() {
                    ctx.inline_styles.push(css);
                }
                return None;
            }

            if tag == "link" {
                let rel = attr_map
                    .get("rel")
                    .map(|s| s.to_ascii_lowercase())
                    .unwrap_or_default();
                if rel.contains("stylesheet") {
                    if let Some(href) = attr_map.get("href") {
                        ctx.stylesheet_hrefs.push(href.clone());
                    }
                }
                return None;
            }

            if tag == "title" {
                if ctx.title.is_empty() {
                    ctx.title = normalize_whitespace(&collect_raw_text(handle));
                }
                return None;
            }

            if tag == "img" {
                let src = attr_map
                    .get("src")
                    .or_else(|| attr_map.get("data-src"))
                    .cloned()
                    .unwrap_or_default();
                if !src.is_empty() && !src.starts_with("data:image/svg") {
                    ctx.image_srcs.push(src.clone());
                    attr_map.insert("src".to_string(), src);
                }
                return Some(DomNode::Element {
                    tag,
                    attrs: attr_map,
                    children: Vec::new(),
                });
            }

            if tag == "hr" {
                return Some(DomNode::Element {
                    tag,
                    attrs: attr_map,
                    children: Vec::new(),
                });
            }

            let children: Vec<DomNode> = handle
                .children
                .borrow()
                .iter()
                .filter_map(|c| convert_handle(c, ctx))
                .collect();

            if tag == "a" {
                let link_text = collect_dom_text_from_slice(&children);
                if link_text.eq_ignore_ascii_case("skip to content")
                    || link_text.eq_ignore_ascii_case("skip to main content")
                {
                    return None;
                }
                if let Some(href) = attr_map.get("href") {
                    ctx.links.push(LinkEntry {
                        text: if link_text.is_empty() {
                            href.clone()
                        } else {
                            link_text
                        },
                        href: href.clone(),
                    });
                }
            }

            Some(DomNode::Element {
                tag,
                attrs: attr_map,
                children,
            })
        }
        _ => None,
    }
}

fn find_landmark(node: &DomNode, target_tag: &str) -> Option<DomNode> {
    if let DomNode::Element { tag, children, .. } = node {
        if tag == target_tag && !collect_dom_text_from_slice(children).is_empty() {
            return Some(node.clone());
        }
        for child in children {
            if let Some(found) = find_landmark(child, target_tag) {
                return Some(found);
            }
        }
    }
    None
}

fn collect_raw_text(handle: &Handle) -> String {
    let mut out = String::new();
    for child in handle.children.borrow().iter() {
        if let NodeData::Text { contents } = &child.data {
            out.push_str(&contents.borrow());
        }
    }
    out
}

fn collect_dom_text_from_slice(nodes: &[DomNode]) -> String {
    let mut out = String::new();
    for node in nodes {
        match node {
            DomNode::Text(t) => {
                if !out.is_empty() {
                    out.push(' ');
                }
                out.push_str(t);
            }
            DomNode::Element { children, .. } => {
                let sub = collect_dom_text_from_slice(children);
                if !sub.is_empty() {
                    if !out.is_empty() {
                        out.push(' ');
                    }
                    out.push_str(&sub);
                }
            }
        }
    }
    out
}

fn collect_reader_paragraphs(node: &DomNode, out: &mut Vec<String>) {
    match node {
        DomNode::Element { tag, children, .. } => {
            if matches!(tag.as_str(), "nav" | "footer" | "aside" | "header") {
                return;
            }
            if matches!(tag.as_str(), "p" | "h1" | "h2" | "h3" | "li" | "blockquote") {
                let text = collect_dom_text_from_slice(children);
                if !text.is_empty() {
                    out.push(text);
                }
                return;
            }
            for child in children {
                collect_reader_paragraphs(child, out);
            }
        }
        DomNode::Text(_) => {}
    }
}

fn collect_text_matches(node: &DomNode, needle: &str, out: &mut Vec<String>) {
    match node {
        DomNode::Text(t) => {
            if t.to_lowercase().contains(needle) {
                out.push(t.clone());
            }
        }
        DomNode::Element { children, .. } => {
            for child in children {
                collect_text_matches(child, needle, out);
            }
        }
    }
}

fn collect_plain_lines(node: &DomNode, out: &mut Vec<String>) {
    match node {
        DomNode::Text(t) => {
            if !t.is_empty() {
                out.push(t.clone());
            }
        }
        DomNode::Element { children, .. } => {
            for child in children {
                collect_plain_lines(child, out);
            }
        }
    }
}

fn normalize_whitespace(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut prev_ws = true;
    for ch in input.chars() {
        if ch.is_whitespace() {
            if !prev_ws {
                out.push(' ');
                prev_ws = true;
            }
        } else {
            out.push(ch);
            prev_ws = false;
        }
    }
    out.trim().to_string()
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn extract_xml_tag(xml: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let start = xml.find(&open)?;
    let after_open = &xml[start + open.len()..];
    let gt = after_open.find('>')?;
    let content_start = &after_open[gt + 1..];
    let end = content_start.find(&close)?;
    let raw = content_start[..end].trim();
    let cleaned = raw
        .strip_prefix("<![CDATA[")
        .and_then(|s| s.strip_suffix("]]>"))
        .unwrap_or(raw);
    Some(cleaned.trim().to_string())
}

fn extract_xml_attr(xml: &str, tag: &str, attr: &str) -> Option<String> {
    let open = format!("<{tag}");
    let start = xml.find(&open)?;
    let after_open = &xml[start + open.len()..];
    let end = after_open.find('>')?;
    let header = &after_open[..end];
    let needle = format!("{attr}=\"");
    let a_start = header.find(&needle)?;
    let rest = &header[a_start + needle.len()..];
    let a_end = rest.find('"')?;
    Some(rest[..a_end].to_string())
}

fn strip_tags(input: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    normalize_whitespace(&out)
}

/// Pure-Rust minimal PDF 1.4 generator for "Lưu dưới dạng PDF".
pub fn export_minimal_pdf(title: &str, lines: &[String]) -> Vec<u8> {
    let mut content = String::from("BT\n/F1 14 Tf\n48 760 Td\n");
    content.push_str(&format!(
        "({}) Tj\n/F1 11 Tf\n0 -24 Td\n",
        escape_pdf_ascii(title)
    ));
    for line in lines.iter().take(42) {
        content.push_str(&format!("({}) Tj\n0 -16 Td\n", escape_pdf_ascii(line)));
    }
    content.push_str("ET\n");

    let mut pdf = Vec::new();
    let mut offsets = Vec::new();
    pdf.extend_from_slice(b"%PDF-1.4\n");

    let objects = vec![
        "1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n".to_string(),
        "2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n".to_string(),
        "3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>\nendobj\n".to_string(),
        "4 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>\nendobj\n".to_string(),
        format!(
            "5 0 obj\n<< /Length {} >>\nstream\n{}endstream\nendobj\n",
            content.len(),
            content
        ),
    ];

    for obj in &objects {
        offsets.push(pdf.len());
        pdf.extend_from_slice(obj.as_bytes());
    }

    let xref_offset = pdf.len();
    pdf.extend_from_slice(
        format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes(),
    );
    for off in offsets {
        pdf.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
            objects.len() + 1,
            xref_offset
        )
        .as_bytes(),
    );
    pdf
}

fn escape_pdf_ascii(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars().take(90) {
        let ascii = if ch.is_ascii() && !ch.is_control() {
            ch
        } else {
            '?'
        };
        match ascii {
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            '\\' => out.push_str("\\\\"),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_html_filters_ads_hidden_and_extracts_images() {
        let html = r#"
            <html>
                <head>
                    <title>FireBrowser Test</title>
                    <style>body { color: #ffffff; }</style>
                    <link rel="stylesheet" href="/app.css">
                </head>
                <body>
                    <div class="ad-banner">Buy Now!</div>
                    <div class="sr-only">Hidden nav noise</div>
                    <h1>Welcome</h1>
                    <img src="https://example.com/hero.png" alt="Hero">
                    <p>Pure Rust browser engine.</p>
                    <a href="https://example.com">Visit Example</a>
                </body>
            </html>
        "#;
        let doc = HtmlDocument::parse(html, true);
        assert_eq!(doc.title, "FireBrowser Test");
        assert_eq!(doc.blocked_ad_nodes, 1);
        assert_eq!(doc.image_srcs, vec!["https://example.com/hero.png"]);
        assert_eq!(doc.find_in_page("Hidden nav").len(), 0);
        assert_eq!(doc.find_in_page("rust").len(), 1);
    }

    #[test]
    fn parses_json_and_rss_responses() {
        let json_doc = HtmlDocument::parse_response(
            br#"{"name":"FireBrowser","rust":true}"#,
            "application/json",
            "https://api.example.com/info",
            true,
        );
        assert_eq!(json_doc.kind, ContentKind::Json);
        assert_eq!(json_doc.find_in_page("FireBrowser").len(), 1);

        let rss_doc = HtmlDocument::parse_response(
            b"<rss><channel><title>Tech</title><item><title>Rust 2027</title><link>https://rust-lang.org</link></item></channel></rss>",
            "application/rss+xml",
            "https://news.example.com/rss",
            true,
        );
        assert_eq!(rss_doc.kind, ContentKind::RssAtom);
        assert_eq!(rss_doc.links.len(), 1);
    }

    #[test]
    fn exports_valid_pdf_header() {
        let pdf = export_minimal_pdf("FireBrowser", &["Line 1".into(), "Line 2".into()]);
        assert!(pdf.starts_with(b"%PDF-1.4"));
        assert!(pdf.ends_with(b"%%EOF\n"));
    }
}
