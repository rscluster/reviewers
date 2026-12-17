// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::{HashMap, HashSet};

use super::links::Link;

pub(super) fn validate(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let mut stack: Vec<(String, usize)> = Vec::new();
    let mut anchors: HashSet<String> = HashSet::new();
    let mut references: Vec<(String, usize)> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line_number = index + 1;
        let trimmed = line.trim();
        collect_anchors(line, trimmed, line_number, &mut anchors, &mut errors);
        collect_references(line, line_number, &mut references);
        if stack
            .last()
            .is_some_and(|(delimiter, _)| delimiter == "////")
        {
            if trimmed == "////" {
                stack.pop();
            }
            continue;
        }
        let Some(delimiter) = block_delimiter(trimmed) else {
            continue;
        };
        if stack.last().is_some_and(|(open, _)| open == &delimiter) {
            stack.pop();
        } else {
            stack.push((delimiter, line_number));
        }
    }
    for (delimiter, line) in stack {
        errors.push(format!("line {line}: unclosed block '{delimiter}'"));
    }
    for (target, line) in references {
        if !anchors.contains(&target) {
            errors.push(format!("line {line}: unresolved reference '{target}'"));
        }
    }
    errors
}

fn collect_anchors(
    line: &str,
    trimmed: &str,
    line_number: usize,
    anchors: &mut HashSet<String>,
    errors: &mut Vec<String>,
) {
    let bytes = line.as_bytes();
    let mut index = 0;
    while index + 1 < bytes.len() {
        if &bytes[index..index + 2] == b"[["
            && let Some(relative) = bytes[index + 2..]
                .windows(2)
                .position(|window| window == b"]]")
        {
            let content = &line[index + 2..index + 2 + relative];
            let id = content.split(',').next().unwrap_or("").trim();
            if !id.is_empty() {
                record_anchor(id, line_number, anchors, errors);
            }
            index += 2 + relative + 2;
            continue;
        }
        index += 1;
    }
    if let Some(rest) = trimmed.strip_prefix("[#")
        && let Some((id, _)) = rest.split_once(']')
    {
        let id = id.trim();
        if !id.is_empty() {
            record_anchor(id, line_number, anchors, errors);
        }
    }
}

fn record_anchor(
    id: &str,
    line_number: usize,
    anchors: &mut HashSet<String>,
    errors: &mut Vec<String>,
) {
    if !anchors.insert(id.to_string()) {
        errors.push(format!("line {line_number}: duplicate anchor '{id}'"));
    }
}

fn collect_references(line: &str, line_number: usize, references: &mut Vec<(String, usize)>) {
    let bytes = line.as_bytes();
    let mut index = 0;
    while index + 1 < bytes.len() {
        if &bytes[index..index + 2] == b"<<"
            && let Some(relative) = bytes[index + 2..]
                .windows(2)
                .position(|window| window == b">>")
        {
            let content = &line[index + 2..index + 2 + relative];
            let target = content.split(',').next().unwrap_or("").trim();
            if !target.is_empty() {
                references.push((target.to_string(), line_number));
            }
            index += 2 + relative + 2;
            continue;
        }
        if bytes[index..].starts_with(b"xref:") {
            let mut end = index + 5;
            while end < bytes.len() && !bytes[end].is_ascii_whitespace() && bytes[end] != b'[' {
                end += 1;
            }
            let target = line[index + 5..end].trim();
            if !target.is_empty() {
                references.push((target.to_string(), line_number));
            }
            index = end;
            continue;
        }
        index += 1;
    }
}

fn block_delimiter(line: &str) -> Option<String> {
    if line.starts_with("|===") {
        return Some("|===".to_string());
    }
    let first = line.chars().next()?;
    if !matches!(first, '-' | '.' | '*' | '_' | '+' | '/' | '=') {
        return None;
    }
    if line.chars().count() >= 4 && line.chars().all(|ch| ch == first) {
        Some(line.to_string())
    } else {
        None
    }
}

pub(super) fn links(text: &str) -> Vec<Link> {
    let mut links = Vec::new();
    let mut comment_block = false;
    for (index, line) in text.lines().enumerate() {
        let line_number = index + 1;
        let trimmed = line.trim();
        if trimmed == "////" {
            comment_block = !comment_block;
            continue;
        }
        if comment_block || trimmed.starts_with("//") {
            continue;
        }
        collect_line_links(line, line_number, &mut links);
    }
    links
}

pub(super) fn anchors(text: &str) -> HashSet<String> {
    let mut anchors = HashSet::new();
    let mut comment_block = false;
    let mut headings: HashMap<String, usize> = HashMap::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed == "////" {
            comment_block = !comment_block;
            continue;
        }
        if comment_block || trimmed.starts_with("//") {
            continue;
        }
        collect_anchors_line(line, &mut anchors);
        if let Some(title) = heading_title(trimmed) {
            let base = heading_anchor(title);
            if !base.is_empty() {
                let count = headings.entry(base.clone()).or_insert(0);
                let anchor = if *count == 0 {
                    base.clone()
                } else {
                    format!("{base}_{}", *count + 1)
                };
                *count += 1;
                anchors.insert(anchor);
            }
        }
    }
    anchors
}

fn heading_title(line: &str) -> Option<&str> {
    let count = line.bytes().take_while(|byte| *byte == b'=').count();
    if !(1..=6).contains(&count) {
        return None;
    }
    let rest = line[count..].strip_prefix(' ')?.trim();
    (!rest.is_empty()).then_some(rest)
}

fn heading_anchor(title: &str) -> String {
    let mut anchor = String::from("_");
    let mut previous_underscore = false;
    for character in title.chars() {
        if character.is_ascii_alphanumeric() {
            anchor.push(character.to_ascii_lowercase());
            previous_underscore = false;
        } else if (character.is_whitespace() || matches!(character, '-' | '_'))
            && !previous_underscore
        {
            anchor.push('_');
            previous_underscore = true;
        }
    }
    let trimmed = anchor.trim_end_matches('_');
    if trimmed.len() <= 1 {
        String::new()
    } else {
        trimmed.to_string()
    }
}

fn collect_anchors_line(line: &str, anchors: &mut HashSet<String>) {
    let bytes = line.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index..].starts_with(b"[[")
            && let Some(relative) = bytes[index + 2..]
                .windows(2)
                .position(|window| window == b"]]")
        {
            let content = &line[index + 2..index + 2 + relative];
            let id = content.split(',').next().unwrap_or("").trim();
            if !id.is_empty() {
                anchors.insert(id.to_string());
            }
            index += 2 + relative + 2;
            continue;
        }
        if bytes[index..].starts_with(b"anchor:")
            && let Some((id, _)) = line[index + 7..].split_once('[')
            && !id.trim().is_empty()
        {
            anchors.insert(id.trim().to_string());
        }
        index += 1;
    }
    let trimmed = line.trim_start();
    if let Some(rest) = trimmed.strip_prefix("[#")
        && let Some((id, _)) = rest.split_once(']')
        && !id.trim().is_empty()
    {
        anchors.insert(id.trim().to_string());
    }
}

fn collect_line_links(line: &str, line_number: usize, links: &mut Vec<Link>) {
    let bytes = line.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index..].starts_with(b"<<")
            && let Some(relative) = bytes[index + 2..]
                .windows(2)
                .position(|window| window == b">>")
        {
            let content = &line[index + 2..index + 2 + relative];
            let target = content.split(',').next().unwrap_or("").trim();
            let target = cross_reference(target);
            if !target.is_empty() {
                links.push(Link {
                    line: line_number,
                    target,
                });
            }
            index += 2 + relative + 2;
            continue;
        }
        let macro_name = if bytes[index..].starts_with(b"image::") {
            Some(("image::", 7usize, false))
        } else if bytes[index..].starts_with(b"include::") {
            Some(("include::", 9usize, true))
        } else if bytes[index..].starts_with(b"link:") {
            Some(("link:", 5usize, true))
        } else if bytes[index..].starts_with(b"xref:") {
            Some(("xref:", 5usize, false))
        } else if bytes[index..].starts_with(b"image:") {
            Some(("image:", 6usize, true))
        } else {
            None
        };
        if let Some((_, offset, is_path)) = macro_name
            && let Some(relative) = line[index + offset..].find('[')
        {
            let target = line[index + offset..index + offset + relative].trim();
            let target = if is_path {
                target.to_string()
            } else {
                cross_reference(target)
            };
            if !target.is_empty() {
                links.push(Link {
                    line: line_number,
                    target,
                });
            }
            index += offset + relative + 1;
            continue;
        }
        index += 1;
    }
}

fn cross_reference(target: &str) -> String {
    let target = target.trim();
    if target.is_empty()
        || target.starts_with('#')
        || target.contains("://")
        || target.contains('/')
        || target.contains('.')
    {
        target.to_string()
    } else {
        format!("#{target}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_adoc() {
        assert!(validate("= Title\n\n----\ncode\n----\n").is_empty());
        assert_eq!(validate("----\ncode\n").len(), 1);
        assert!(validate("////\n----\n////\n").is_empty());
        assert!(validate("[[intro]]\nSee <<intro>> and xref:intro[Intro].\n").is_empty());
        assert_eq!(validate("[[intro]]\n[[intro]]\n").len(), 1);
        assert_eq!(validate("See <<missing>>.\n").len(), 1);
    }
    #[test]
    fn extracts_adoc_links_and_anchors() {
        let text = "= Guide\n\n[[intro]]\nSee <<intro>> and xref:other.adoc#part[Part].\nlink:index.html[Home]\nimage::img/pic.png[Pic]\ninclude::shared.adoc[]\nanchor:inline[]\n////\nlink:ignored.html[x]\n////\n";
        let extracted: Vec<(usize, String)> = links(text)
            .into_iter()
            .map(|link| (link.line, link.target))
            .collect();
        assert!(extracted.contains(&(4, "#intro".to_string())));
        assert!(extracted.contains(&(4, "other.adoc#part".to_string())));
        assert!(extracted.contains(&(5, "index.html".to_string())));
        assert!(extracted.contains(&(6, "img/pic.png".to_string())));
        assert!(extracted.contains(&(7, "shared.adoc".to_string())));
        assert!(!extracted.iter().any(|(_, target)| target == "ignored.html"));
        let ids = anchors(text);
        assert!(ids.contains("intro"));
        assert!(ids.contains("inline"));
        assert!(ids.contains("_guide"));
    }
}
