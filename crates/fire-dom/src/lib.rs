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
    pub title: String,
    pub root: DomNode,
    pub inline_styles: Vec<String>,
    pub stylesheet_hrefs: Vec<String>,
    pub links: Vec<LinkEntry>,
    pub blocked_ad_nodes: usize,
}

impl HtmlDocument {
    pub fn parse(html: &str, filter_ads: bool) -> Self {
        let dom = parse_document(RcDom::default(), Default::default())
            .from_utf8()
            .read_from(&mut html.as_bytes())
            .unwrap_or_default();

        let mut ctx = ExtractContext {
            title: String::new(),
            inline_styles: Vec::new(),
            stylesheet_hrefs: Vec::new(),
            links: Vec::new(),
            filter_ads,
            blocked_ad_nodes: 0,
        };

        let root = convert_handle(&dom.document, &mut ctx).unwrap_or(DomNode::Element {
            tag: "document".to_string(),
            attrs: BTreeMap::new(),
            children: Vec::new(),
        });

        Self {
            title: ctx.title.trim().to_string(),
            root,
            inline_styles: ctx.inline_styles,
            stylesheet_hrefs: ctx.stylesheet_hrefs,
            links: ctx.links,
            blocked_ad_nodes: ctx.blocked_ad_nodes,
        }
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
    inline_styles: Vec<String>,
    stylesheet_hrefs: Vec<String>,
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
            if matches!(tag.as_str(), "script" | "noscript" | "template") {
                return None;
            }

            let mut attr_map = BTreeMap::new();
            for attr in attrs.borrow().iter() {
                attr_map.insert(
                    attr.name.local.to_string().to_ascii_lowercase(),
                    attr.value.to_string(),
                );
            }

            if ctx.filter_ads && is_ad_element(&attr_map) {
                ctx.blocked_ad_nodes += 1;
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

            let children: Vec<DomNode> = handle
                .children
                .borrow()
                .iter()
                .filter_map(|c| convert_handle(c, ctx))
                .collect();

            if tag == "a" {
                if let Some(href) = attr_map.get("href") {
                    let link_text = collect_dom_text_from_slice(&children);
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
    fn parses_html_filters_ads_and_extracts_reader_mode() {
        let html = r#"
            <html>
                <head>
                    <title>FireBrowser Test</title>
                    <style>body { color: #ffffff; }</style>
                    <link rel="stylesheet" href="/app.css">
                </head>
                <body>
                    <div class="ad-banner">Buy Now!</div>
                    <h1>Welcome</h1>
                    <p>Pure Rust browser engine.</p>
                    <a href="https://example.com">Visit Example</a>
                </body>
            </html>
        "#;
        let doc = HtmlDocument::parse(html, true);
        assert_eq!(doc.title, "FireBrowser Test");
        assert_eq!(doc.blocked_ad_nodes, 1);
        assert_eq!(doc.inline_styles.len(), 1);
        assert_eq!(doc.stylesheet_hrefs, vec!["/app.css"]);
        assert_eq!(doc.links.len(), 1);
        assert_eq!(doc.find_in_page("rust").len(), 1);

        let reader = doc.extract_reader_mode();
        assert_eq!(reader.paragraphs.len(), 2);
    }

    #[test]
    fn exports_valid_pdf_header() {
        let pdf = export_minimal_pdf("FireBrowser", &["Line 1".into(), "Line 2".into()]);
        assert!(pdf.starts_with(b"%PDF-1.4"));
        assert!(pdf.ends_with(b"%%EOF\n"));
    }
}
