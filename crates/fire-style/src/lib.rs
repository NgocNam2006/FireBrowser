use cssparser::{Parser, ParserInput, Token};
use fire_dom::DomNode;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use taffy::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RgbaColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl RgbaColor {
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }
}

#[derive(Debug, Clone)]
pub struct ComputedStyle {
    pub color: RgbaColor,
    pub background: Option<RgbaColor>,
    pub left_accent: Option<RgbaColor>,
    pub font_size: f32,
    pub bold: bool,
    pub margin_bottom: f32,
    pub padding: f32,
    pub display_none: bool,
}

impl Default for ComputedStyle {
    fn default() -> Self {
        Self {
            color: RgbaColor::rgb(232, 234, 237),
            background: None,
            left_accent: None,
            font_size: 16.0,
            bold: false,
            margin_bottom: 8.0,
            padding: 0.0,
            display_none: false,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Stylesheet {
    rules: HashMap<String, HashMap<String, String>>,
}

impl Stylesheet {
    pub fn parse(css: &str) -> Self {
        let mut sheet = Self::default();
        let mut input = ParserInput::new(css);
        let mut parser = Parser::new(&mut input);

        while !parser.is_exhausted() {
            let mut selector = String::new();
            while let Ok(tok) = parser.next() {
                match tok {
                    Token::CurlyBracketBlock => break,
                    Token::Ident(s) => selector.push_str(s),
                    Token::Delim(c) => selector.push(*c),
                    Token::IDHash(id) | Token::Hash(id) => {
                        selector.push('#');
                        selector.push_str(id);
                    }
                    Token::WhiteSpace(_) if !selector.is_empty() && !selector.ends_with(' ') => {
                        selector.push(' ');
                    }
                    _ => {}
                }
            }
            let selector_key = selector.trim().to_ascii_lowercase();
            let mut decls = HashMap::new();
            let _ =
                parser.parse_nested_block(|block| -> Result<(), cssparser::ParseError<'_, ()>> {
                    while !block.is_exhausted() {
                        let prop = match block.next() {
                            Ok(Token::Ident(ident)) => ident.to_ascii_lowercase(),
                            Ok(_) => continue,
                            Err(_) => break,
                        };
                        if block.expect_colon().is_err() {
                            continue;
                        }
                        let mut val = String::new();
                        while let Ok(tok) = block.next() {
                            match tok {
                                Token::Semicolon => break,
                                Token::Ident(s) => val.push_str(s),
                                Token::IDHash(s) | Token::Hash(s) => {
                                    val.push('#');
                                    val.push_str(s);
                                }
                                Token::Dimension { value, unit, .. } => {
                                    val.push_str(&format!("{value}{unit}"));
                                }
                                Token::Number { value, .. } => {
                                    val.push_str(&format!("{value}"));
                                }
                                Token::WhiteSpace(_) if !val.is_empty() => {
                                    val.push(' ');
                                }
                                _ => {}
                            }
                        }
                        if !val.trim().is_empty() {
                            decls.insert(prop, val.trim().to_string());
                        }
                    }
                    Ok(())
                });
            if !selector_key.is_empty() && !decls.is_empty() {
                for part in selector_key.split(',') {
                    let k = part.trim().to_string();
                    sheet.rules.entry(k).or_default().extend(decls.clone());
                }
            }
        }
        sheet
    }

    pub fn merge(&mut self, other: Stylesheet) {
        for (sel, decls) in other.rules {
            self.rules.entry(sel).or_default().extend(decls);
        }
    }

    pub fn resolve_element_style(
        &self,
        tag: &str,
        attrs: &BTreeMap<String, String>,
        dark_mode: bool,
        font_scale: f32,
    ) -> ComputedStyle {
        let mut style = ComputedStyle {
            color: if dark_mode {
                RgbaColor::rgb(232, 234, 237)
            } else {
                RgbaColor::rgb(32, 33, 36)
            },
            ..ComputedStyle::default()
        };

        match tag {
            "h1" => {
                style.font_size = 24.0;
                style.bold = true;
                style.margin_bottom = 14.0;
            }
            "h2" => {
                style.font_size = 20.0;
                style.bold = true;
                style.margin_bottom = 12.0;
            }
            "h3" | "h4" => {
                style.font_size = 18.0;
                style.bold = true;
                style.margin_bottom = 10.0;
            }
            "a" => {
                style.color = if dark_mode {
                    RgbaColor::rgb(112, 214, 132)
                } else {
                    RgbaColor::rgb(26, 115, 232)
                };
            }
            "pre" | "code" => {
                style.font_size = 13.5;
                style.background = Some(if dark_mode {
                    RgbaColor::rgb(36, 40, 46)
                } else {
                    RgbaColor::rgb(240, 242, 245)
                });
                style.padding = 10.0;
            }
            "blockquote" => {
                style.background = Some(if dark_mode {
                    RgbaColor::rgb(34, 38, 44)
                } else {
                    RgbaColor::rgb(244, 240, 238)
                });
                style.left_accent = Some(RgbaColor::rgb(244, 98, 42));
                style.padding = 12.0;
            }
            "button" | "input" => {
                style.font_size = 14.0;
                style.background = Some(if dark_mode {
                    RgbaColor::rgb(50, 55, 62)
                } else {
                    RgbaColor::rgb(232, 235, 240)
                });
                style.padding = 9.0;
            }
            _ => {}
        }

        if let Some(decls) = self.rules.get(tag) {
            apply_declarations(decls, &mut style);
        }
        if let Some(class_attr) = attrs.get("class") {
            for cls in class_attr.split_whitespace() {
                let key = format!(".{}", cls.to_ascii_lowercase());
                if let Some(decls) = self.rules.get(&key) {
                    apply_declarations(decls, &mut style);
                }
            }
        }
        if let Some(id_attr) = attrs.get("id") {
            let key = format!("#{}", id_attr.to_ascii_lowercase());
            if let Some(decls) = self.rules.get(&key) {
                apply_declarations(decls, &mut style);
            }
        }
        if let Some(inline) = attrs.get("style") {
            let inline_decls = parse_inline_style(inline);
            apply_declarations(&inline_decls, &mut style);
        }

        style.font_size = (style.font_size * font_scale).clamp(11.0, 96.0);
        style.padding *= font_scale.clamp(1.0, 3.5);
        style.margin_bottom *= font_scale.clamp(1.0, 3.5);
        style
    }
}

fn parse_inline_style(raw: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for decl in raw.split(';') {
        if let Some((k, v)) = decl.split_once(':') {
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim().to_string();
            if !key.is_empty() && !val.is_empty() {
                map.insert(key, val);
            }
        }
    }
    map
}

fn apply_declarations(decls: &HashMap<String, String>, style: &mut ComputedStyle) {
    if let Some(c) = decls.get("color").and_then(|v| parse_color(v)) {
        style.color = c;
    }
    if let Some(bg) = decls
        .get("background-color")
        .or_else(|| decls.get("background"))
        .and_then(|v| parse_color(v))
    {
        style.background = Some(bg);
    }
    if let Some(fs) = decls.get("font-size").and_then(|v| parse_px(v)) {
        style.font_size = fs;
    }
    if let Some(p) = decls.get("padding").and_then(|v| parse_px(v)) {
        style.padding = p;
    }
    if let Some(d) = decls.get("display") {
        if d.eq_ignore_ascii_case("none") {
            style.display_none = true;
        }
    }
}

pub fn parse_px(v: &str) -> Option<f32> {
    v.trim()
        .strip_suffix("px")
        .unwrap_or(v.trim())
        .parse::<f32>()
        .ok()
}

pub fn parse_color(v: &str) -> Option<RgbaColor> {
    let s = v.trim().to_ascii_lowercase();
    if let Some(hex) = s.strip_prefix('#') {
        if hex.len() == 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            return Some(RgbaColor::rgb(r, g, b));
        }
        if hex.len() == 3 {
            let r = u8::from_str_radix(&hex[0..1], 16).ok()? * 17;
            let g = u8::from_str_radix(&hex[1..2], 16).ok()? * 17;
            let b = u8::from_str_radix(&hex[2..3], 16).ok()? * 17;
            return Some(RgbaColor::rgb(r, g, b));
        }
    }
    match s.as_str() {
        "white" => Some(RgbaColor::rgb(255, 255, 255)),
        "black" => Some(RgbaColor::rgb(0, 0, 0)),
        "red" => Some(RgbaColor::rgb(234, 67, 53)),
        "green" => Some(RgbaColor::rgb(52, 168, 83)),
        "blue" => Some(RgbaColor::rgb(66, 133, 244)),
        "gray" | "grey" => Some(RgbaColor::rgb(154, 160, 166)),
        _ => None,
    }
}

#[derive(Debug, Clone)]
pub enum DisplayItem {
    Rect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        color: RgbaColor,
        radius: f32,
    },
    Divider {
        x: f32,
        y: f32,
        w: f32,
        color: RgbaColor,
    },
    Image {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        src: String,
        alt: String,
    },
    Text {
        x: f32,
        y: f32,
        text: String,
        font_size: f32,
        color: RgbaColor,
        bold: bool,
        href: Option<String>,
    },
}

#[derive(Debug, Clone)]
pub struct LinkHitbox {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub href: String,
}

#[derive(Debug, Clone, Default)]
pub struct DisplayList {
    pub items: Vec<DisplayItem>,
    pub link_hitboxes: Vec<LinkHitbox>,
    pub content_height: f32,
}

enum DraftKind {
    Text {
        lines: Vec<String>,
        style: ComputedStyle,
        href: Option<String>,
    },
    Image {
        src: String,
        alt: String,
        width: f32,
        height: f32,
        href: Option<String>,
    },
    Divider {
        color: RgbaColor,
    },
}

pub fn build_display_list(
    root: &DomNode,
    stylesheet: &Stylesheet,
    viewport_width: f32,
    dark_mode: bool,
    font_scale: f32,
    find_query: Option<&str>,
) -> DisplayList {
    let empty_dims = HashMap::new();
    build_display_list_with_images(
        root,
        stylesheet,
        viewport_width,
        dark_mode,
        font_scale,
        find_query,
        &empty_dims,
    )
}

pub fn build_display_list_with_images(
    root: &DomNode,
    stylesheet: &Stylesheet,
    viewport_width: f32,
    dark_mode: bool,
    font_scale: f32,
    find_query: Option<&str>,
    image_dims: &HashMap<String, (u32, u32)>,
) -> DisplayList {
    let mut drafts = Vec::new();
    let side_pad = (16.0 * font_scale.clamp(1.0, 3.0)).min(viewport_width * 0.08);
    let max_text_width = (viewport_width - side_pad * 2.0).max(120.0);
    collect_blocks(
        root,
        stylesheet,
        max_text_width,
        dark_mode,
        font_scale,
        None,
        image_dims,
        &mut drafts,
    );

    let mut tree: TaffyTree<()> = TaffyTree::new();
    let mut child_nodes = Vec::with_capacity(drafts.len());

    for draft in &drafts {
        let (w_box, h_box, mb) = match draft {
            DraftKind::Text { lines, style, .. } => {
                let lh = style.font_size * 1.42;
                let h = (lines.len().max(1) as f32) * lh + style.padding * 2.0;
                (max_text_width, h, style.margin_bottom)
            }
            DraftKind::Image { width, height, .. } => {
                (*width, *height, 12.0 * font_scale.clamp(1.0, 3.0))
            }
            DraftKind::Divider { .. } => (max_text_width, 2.0, 12.0 * font_scale.clamp(1.0, 3.0)),
        };

        let node = tree
            .new_leaf(Style {
                size: Size {
                    width: length(w_box),
                    height: length(h_box),
                },
                margin: Rect {
                    left: length(0.0_f32),
                    right: length(0.0_f32),
                    top: length(0.0_f32),
                    bottom: length(mb),
                },
                ..Default::default()
            })
            .expect("taffy leaf");
        child_nodes.push(node);
    }

    let root_node = tree
        .new_with_children(
            Style {
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                padding: Rect {
                    left: length(side_pad),
                    right: length(side_pad),
                    top: length(side_pad),
                    bottom: length(side_pad * 1.8),
                },
                size: Size {
                    width: length(viewport_width),
                    height: auto(),
                },
                ..Default::default()
            },
            &child_nodes,
        )
        .expect("taffy root");

    let _ = tree.compute_layout(
        root_node,
        Size {
            width: AvailableSpace::Definite(viewport_width),
            height: AvailableSpace::MaxContent,
        },
    );

    let mut list = DisplayList::default();
    let highlight_needle = find_query
        .map(|q| q.trim().to_lowercase())
        .filter(|q| !q.is_empty());

    for (draft, node_id) in drafts.into_iter().zip(child_nodes) {
        let Ok(layout) = tree.layout(node_id) else {
            continue;
        };
        let bx = layout.location.x;
        let by = layout.location.y;
        let bw = layout.size.width;
        let bh = layout.size.height;

        match draft {
            DraftKind::Divider { color } => {
                list.items.push(DisplayItem::Divider {
                    x: bx,
                    y: by,
                    w: bw,
                    color,
                });
            }
            DraftKind::Image { src, alt, href, .. } => {
                if let Some(ref href_url) = href {
                    list.link_hitboxes.push(LinkHitbox {
                        x: bx,
                        y: by,
                        w: bw,
                        h: bh,
                        href: href_url.clone(),
                    });
                }
                list.items.push(DisplayItem::Image {
                    x: bx,
                    y: by,
                    w: bw,
                    h: bh,
                    src,
                    alt,
                });
            }
            DraftKind::Text { lines, style, href } => {
                if let Some(bg) = style.background {
                    list.items.push(DisplayItem::Rect {
                        x: bx,
                        y: by,
                        w: bw,
                        h: bh,
                        color: bg,
                        radius: 10.0,
                    });
                }
                if let Some(accent) = style.left_accent {
                    list.items.push(DisplayItem::Rect {
                        x: bx,
                        y: by,
                        w: 4.0 * font_scale.clamp(1.0, 3.0),
                        h: bh,
                        color: accent,
                        radius: 2.0,
                    });
                }

                if let Some(ref href_url) = href {
                    list.link_hitboxes.push(LinkHitbox {
                        x: bx,
                        y: by,
                        w: bw,
                        h: bh,
                        href: href_url.clone(),
                    });
                }

                let line_height = style.font_size * 1.42;
                let text_x = bx
                    + style.padding
                    + if style.left_accent.is_some() {
                        6.0 * font_scale.clamp(1.0, 3.0)
                    } else {
                        0.0
                    };
                for (i, line) in lines.into_iter().enumerate() {
                    let ly = by + style.padding + (i as f32) * line_height;
                    if let Some(ref needle) = highlight_needle {
                        if line.to_lowercase().contains(needle) {
                            list.items.push(DisplayItem::Rect {
                                x: text_x - 2.0,
                                y: ly,
                                w: (bw - style.padding * 2.0).max(20.0),
                                h: line_height,
                                color: RgbaColor::rgba(251, 188, 4, 90),
                                radius: 4.0,
                            });
                        }
                    }
                    list.items.push(DisplayItem::Text {
                        x: text_x,
                        y: ly,
                        text: line,
                        font_size: style.font_size,
                        color: style.color,
                        bold: style.bold,
                        href: href.clone(),
                    });
                }
            }
        }
    }

    list.content_height = tree.layout(root_node).map(|l| l.size.height).unwrap_or(0.0);
    list
}

#[allow(clippy::too_many_arguments)]
fn collect_blocks(
    node: &DomNode,
    stylesheet: &Stylesheet,
    max_width: f32,
    dark_mode: bool,
    font_scale: f32,
    active_href: Option<&str>,
    image_dims: &HashMap<String, (u32, u32)>,
    out: &mut Vec<DraftKind>,
) {
    match node {
        DomNode::Text(text) => {
            let tag = if active_href.is_some() { "a" } else { "p" };
            let empty_attrs = BTreeMap::new();
            let style = stylesheet.resolve_element_style(tag, &empty_attrs, dark_mode, font_scale);
            let lines = wrap_text(text, max_width, style.font_size);
            if !lines.is_empty() {
                out.push(DraftKind::Text {
                    lines,
                    style,
                    href: active_href.map(ToOwned::to_owned),
                });
            }
        }
        DomNode::Element {
            tag,
            attrs,
            children,
        } => {
            let style = stylesheet.resolve_element_style(tag, attrs, dark_mode, font_scale);
            if style.display_none {
                return;
            }

            if tag == "hr" {
                out.push(DraftKind::Divider {
                    color: if dark_mode {
                        RgbaColor::rgb(62, 66, 74)
                    } else {
                        RgbaColor::rgb(218, 220, 226)
                    },
                });
                return;
            }

            if tag == "img" {
                let src = attrs.get("src").cloned().unwrap_or_default();
                let alt = attrs
                    .get("alt")
                    .cloned()
                    .filter(|a| !a.trim().is_empty())
                    .unwrap_or_else(|| "Hình ảnh".to_string());
                if !src.is_empty() {
                    let (w_img, h_img) = if let Some(&(iw, ih)) = image_dims.get(&src) {
                        let scale = (max_width / (iw.max(1) as f32)).min(1.0);
                        let rw = (iw as f32 * scale).max(48.0);
                        let rh = (ih as f32 * scale).clamp(32.0, max_width * 1.15);
                        (rw, rh)
                    } else {
                        (max_width, (120.0 * font_scale.clamp(1.0, 2.5)).min(260.0))
                    };
                    out.push(DraftKind::Image {
                        src,
                        alt,
                        width: w_img,
                        height: h_img,
                        href: active_href.map(ToOwned::to_owned),
                    });
                }
                return;
            }

            if matches!(tag.as_str(), "video" | "audio") {
                let label = if tag == "video" {
                    "[Video] Nội dung media trên trang"
                } else {
                    "[Audio] Tệp âm thanh trên trang"
                };
                out.push(DraftKind::Text {
                    lines: vec![label.to_string()],
                    style: ComputedStyle {
                        background: Some(if dark_mode {
                            RgbaColor::rgb(42, 46, 54)
                        } else {
                            RgbaColor::rgb(236, 238, 242)
                        }),
                        padding: 12.0 * font_scale.clamp(1.0, 2.5),
                        ..style
                    },
                    href: active_href.map(ToOwned::to_owned),
                });
                return;
            }

            if tag == "tr" {
                let cells: Vec<String> = children
                    .iter()
                    .map(|c| match c {
                        DomNode::Element { children: cc, .. } => flatten_text(cc),
                        DomNode::Text(t) => t.clone(),
                    })
                    .filter(|s| !s.is_empty())
                    .collect();
                if !cells.is_empty() {
                    let row_text = cells.join("  |  ");
                    let lines = wrap_text(&row_text, max_width, style.font_size);
                    out.push(DraftKind::Text {
                        lines,
                        style,
                        href: active_href.map(ToOwned::to_owned),
                    });
                }
                return;
            }

            if tag == "input" {
                let placeholder = attrs
                    .get("placeholder")
                    .or_else(|| attrs.get("value"))
                    .cloned()
                    .unwrap_or_else(|| "Ô nhập liệu".to_string());
                out.push(DraftKind::Text {
                    lines: vec![format!("[ {placeholder} ]")],
                    style,
                    href: active_href.map(ToOwned::to_owned),
                });
                return;
            }

            let next_href = if tag == "a" {
                attrs.get("href").map(String::as_str).or(active_href)
            } else {
                active_href
            };

            if matches!(
                tag.as_str(),
                "h1" | "h2" | "h3" | "h4" | "p" | "li" | "a" | "pre" | "blockquote" | "button"
            ) && !contains_img(children)
            {
                let text = flatten_text(children);
                if !text.is_empty() {
                    let prefix = if tag == "li" { "• " } else { "" };
                    let full = format!("{prefix}{text}");
                    let lines = wrap_text(
                        &full,
                        (max_width - style.padding * 2.0).max(80.0),
                        style.font_size,
                    );
                    out.push(DraftKind::Text {
                        lines,
                        style,
                        href: next_href.map(ToOwned::to_owned),
                    });
                    return;
                }
            }

            for child in children {
                collect_blocks(
                    child, stylesheet, max_width, dark_mode, font_scale, next_href, image_dims, out,
                );
            }
        }
    }
}

fn contains_img(nodes: &[DomNode]) -> bool {
    nodes.iter().any(|n| match n {
        DomNode::Element { tag, children, .. } => tag == "img" || contains_img(children),
        DomNode::Text(_) => false,
    })
}

fn flatten_text(nodes: &[DomNode]) -> String {
    let mut out = String::new();
    for n in nodes {
        match n {
            DomNode::Text(t) => {
                if !out.is_empty() {
                    out.push(' ');
                }
                out.push_str(t);
            }
            DomNode::Element { children, .. } => {
                let sub = flatten_text(children);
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

pub fn wrap_text(text: &str, max_width: f32, font_size: f32) -> Vec<String> {
    let approx_char_w = (font_size * 0.54).max(5.0);
    let max_chars = ((max_width / approx_char_w).floor() as usize).max(12);
    let mut lines = Vec::new();
    let mut current = String::new();

    for word in text.split_whitespace() {
        if current.is_empty() {
            current.push_str(word);
        } else if current.chars().count() + 1 + word.chars().count() <= max_chars {
            current.push(' ');
            current.push_str(word);
        } else {
            lines.push(current);
            current = word.to_string();
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use fire_dom::HtmlDocument;

    #[test]
    fn parses_css_images_and_builds_taffy_display_list() {
        let html = r#"
            <h1 style="color: #ff5722">FireBrowser</h1>
            <img src="https://example.com/pic.png" alt="Demo">
            <hr>
            <blockquote>Fast pure Rust layout.</blockquote>
            <a href="https://google.com">Google</a>
        "#;
        let doc = HtmlDocument::parse(html, true);
        let css = Stylesheet::parse("h1 { font-size: 28px; }");
        let mut dims = HashMap::new();
        dims.insert("https://example.com/pic.png".to_string(), (800, 400));
        let list =
            build_display_list_with_images(&doc.root, &css, 360.0, true, 1.0, Some("Rust"), &dims);
        assert!(list.content_height > 120.0);
        assert_eq!(list.link_hitboxes.len(), 1);
        assert!(list
            .items
            .iter()
            .any(|it| matches!(it, DisplayItem::Image { .. })));
        assert!(list
            .items
            .iter()
            .any(|it| matches!(it, DisplayItem::Divider { .. })));
    }
}
