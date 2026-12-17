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
        DocFormat::Rst => super::rst::links(text),
        DocFormat::Asciidoc => super::adoc::links(text),
        DocFormat::Org => super::org::links(text),
        DocFormat::Tex => super::tex::links(text),
        DocFormat::Typst => super::typ::links(text),
        DocFormat::Bib => super::bib::links(text),
        DocFormat::Proto => super::proto::links(text),
        DocFormat::OpenApi => super::openapi::links(text),
        DocFormat::AsyncApi => super::asyncapi::links(text),
        DocFormat::JsonSchema => super::jsonschema::links(text),
        DocFormat::Json => super::json::links(text),
        DocFormat::Jsonc => super::jsonc::links(text),
        DocFormat::Json5 => super::json5::links(text),
        DocFormat::Jsonl => super::jsonl::links(text),
        DocFormat::Yaml => super::yaml::links(text),
        DocFormat::Ics => super::ics::links(text),
        _ => Vec::new(),
    }
}

pub fn supports_anchors(format: DocFormat) -> bool {
    matches!(
        format,
        DocFormat::Markdown
            | DocFormat::Html
            | DocFormat::Svg
            | DocFormat::Xml
            | DocFormat::Rst
            | DocFormat::Asciidoc
            | DocFormat::Org
            | DocFormat::Tex
            | DocFormat::Typst
    )
}

pub fn anchors(format: DocFormat, text: &str) -> HashSet<String> {
    let text = super::util::strip_bom(text);
    match format {
        DocFormat::Markdown => super::md::heading_slugs(text),
        DocFormat::Html => super::html::anchors(text),
        DocFormat::Svg | DocFormat::Xml => super::xml::anchors(text),
        DocFormat::Rst => super::rst::anchors(text),
        DocFormat::Asciidoc => super::adoc::anchors(text),
        DocFormat::Org => super::org::anchors(text),
        DocFormat::Tex => super::tex::anchors(text),
        DocFormat::Typst => super::typ::anchors(text),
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
        assert_eq!(
            extract(DocFormat::Rst, "See `home <index.html>`_.")[0].target,
            "index.html"
        );
        assert_eq!(
            extract(DocFormat::Asciidoc, "link:index.html[home]")[0].target,
            "index.html"
        );
        assert_eq!(
            extract(DocFormat::Org, "[[file:guide.org][guide]]")[0].target,
            "guide.org"
        );
        assert_eq!(
            extract(DocFormat::Tex, "\\href{guide.pdf}{guide}")[0].target,
            "guide.pdf"
        );
        assert_eq!(
            extract(DocFormat::Typst, "#link(\"guide.pdf\")[guide]")[0].target,
            "guide.pdf"
        );
        assert_eq!(
            extract(DocFormat::Bib, "@misc{a, url = {https://example.com}}")[0].target,
            "https://example.com"
        );
        assert_eq!(
            extract(DocFormat::Proto, "import \"common.proto\";")[0].target,
            "common.proto"
        );
        assert_eq!(
            extract(DocFormat::OpenApi, "$ref: ./schemas.yaml#/User")[0].target,
            "./schemas.yaml#/User"
        );
        assert!(extract(DocFormat::OpenApi, "$ref: \"#/components/schemas/User\"").is_empty());
    }

    #[test]
    fn collects_anchors_for_supported_formats() {
        assert!(anchors(DocFormat::Markdown, "# Hello").contains("hello"));
        assert!(anchors(DocFormat::Html, "<div id=\"main\"></div>").contains("main"));
        assert!(anchors(DocFormat::Svg, "<svg><g id=\"layer\"/></svg>").contains("layer"));
        assert!(anchors(DocFormat::Css, "body {}").is_empty());
        assert!(anchors(DocFormat::Rst, ".. _intro:\n").contains("intro"));
        assert!(anchors(DocFormat::Asciidoc, "[[intro]]").contains("intro"));
        assert!(anchors(DocFormat::Org, ":CUSTOM_ID: intro").contains("intro"));
        assert!(anchors(DocFormat::Tex, "\\label{intro}").contains("intro"));
        assert!(anchors(DocFormat::Typst, "= Intro <intro>").contains("intro"));
    }

    #[test]
    fn reports_anchor_support() {
        assert!(supports_anchors(DocFormat::Markdown));
        assert!(supports_anchors(DocFormat::Html));
        assert!(supports_anchors(DocFormat::Typst));
        assert!(!supports_anchors(DocFormat::Css));
        assert!(!supports_anchors(DocFormat::Json));
    }
}
