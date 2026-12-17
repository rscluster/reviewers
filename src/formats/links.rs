// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashSet;

use super::DocFormat;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub line: usize,
    pub target: String,
}

pub fn extract(format: DocFormat, text: &str) -> Vec<Link> {
    let text = super::util::strip_bom(text);
    match format {
        DocFormat::Markdown => super::md::links(text),
        DocFormat::Html => super::html::links(text),
        DocFormat::Css => super::css::links(text),
        DocFormat::Svg | DocFormat::Xml => super::xml::links(text),
        _ => Vec::new(),
    }
}

pub fn anchors(format: DocFormat, text: &str) -> HashSet<String> {
    let text = super::util::strip_bom(text);
    match format {
        DocFormat::Markdown => super::md::heading_slugs(text),
        DocFormat::Html => super::html::anchors(text),
        DocFormat::Svg | DocFormat::Xml => super::xml::anchors(text),
        _ => HashSet::new(),
    }
}

pub fn is_external(target: &str) -> bool {
    let lower = target.to_ascii_lowercase();
    lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("mailto:")
        || lower.starts_with("tel:")
        || lower.starts_with("ftp:")
        || lower.starts_with("//")
        || lower.starts_with("data:")
        || lower.starts_with("javascript:")
        || lower.starts_with("blob:")
}

pub fn split_anchor(target: &str) -> (String, Option<String>) {
    match target.split_once('#') {
        Some((path, anchor)) => {
            let anchor = anchor.split('?').next().unwrap_or(anchor).to_string();
            (
                path.split('?').next().unwrap_or(path).to_string(),
                Some(anchor),
            )
        }
        None => (target.split('?').next().unwrap_or(target).to_string(), None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_external_targets() {
        assert!(is_external("https://example.com"));
        assert!(is_external("mailto:dev@example.com"));
        assert!(is_external("//cdn.example.com/app.js"));
        assert!(is_external("data:image/png;base64,AAAA"));
        assert!(is_external("javascript:void(0)"));
        assert!(!is_external("docs/guide.md"));
    }

    #[test]
    fn splits_path_and_anchor() {
        assert_eq!(
            split_anchor("guide.md#intro"),
            ("guide.md".to_string(), Some("intro".to_string()))
        );
        assert_eq!(
            split_anchor("style.css?v=1"),
            ("style.css".to_string(), None)
        );
        assert_eq!(
            split_anchor("#usage"),
            (String::new(), Some("usage".to_string()))
        );
    }

    #[test]
    fn extracts_links_for_supported_formats() {
        assert_eq!(
            extract(DocFormat::Markdown, "[x](doc.md)")[0].target,
            "doc.md"
        );
        assert_eq!(
            extract(DocFormat::Html, "<script src=\"app.js\"></script>")[0].target,
            "app.js"
        );
        assert_eq!(
            extract(DocFormat::Css, "body { background: url(bg.png); }")[0].target,
            "bg.png"
        );
        assert_eq!(
            extract(DocFormat::Svg, "<svg><image href=\"pic.png\"/></svg>")[0].target,
            "pic.png"
        );
        assert!(extract(DocFormat::Json, "{\"href\":\"x\"}").is_empty());
    }

    #[test]
    fn collects_anchors_for_supported_formats() {
        assert!(anchors(DocFormat::Markdown, "# Hello").contains("hello"));
        assert!(anchors(DocFormat::Html, "<div id=\"main\"></div>").contains("main"));
        assert!(anchors(DocFormat::Svg, "<svg><g id=\"layer\"/></svg>").contains("layer"));
        assert!(anchors(DocFormat::Css, "body {}").is_empty());
    }
}
