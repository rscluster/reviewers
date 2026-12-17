// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::{HashMap, HashSet};

use super::links::Link;

const ADORNMENTS: &str = "!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~";

pub(super) fn validate(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let mut labels: HashMap<String, usize> = HashMap::new();
    let mut references: Vec<(String, usize)> = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    for (index, line) in lines.iter().enumerate() {
        let line_number = index + 1;
        let trimmed = line.trim();
        if let Some(label) = trimmed
            .strip_prefix(".. _")
            .and_then(|rest| rest.split(':').next())
        {
            let label = normalize(label);
            if !label.is_empty() {
                if let Some(first) = labels.get(&label) {
                    errors.push(format!(
                        "line {line_number}: duplicate label '{label}' (first at line {first})"
                    ));
                } else {
                    labels.insert(label, line_number);
                }
            }
        }
        collect_references(line, line_number, &mut references);
    }
    for (label, line) in references {
        if !labels.contains_key(&label) {
            errors.push(format!("line {line}: unresolved reference '{label}'"));
        }
    }
    for (index, line) in lines.iter().enumerate().skip(1) {
        let trimmed = line.trim();
        if !is_adornment(trimmed) {
            continue;
        }
        let previous = lines[index - 1].trim();
        if previous.is_empty()
            || is_adornment(previous)
            || previous.starts_with(".. ")
            || previous.starts_with('.')
        {
            continue;
        }
        let width = trimmed.chars().count();
        let title_width = previous.chars().count();
        if width < title_width {
            errors.push(format!(
                "line {}: title underline is shorter than the title",
                index + 1
            ));
        }
    }
    errors
}

fn normalize(label: &str) -> String {
    label
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase()
}

fn collect_references(line: &str, line_number: usize, references: &mut Vec<(String, usize)>) {
    let bytes = line.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index..].starts_with(b":ref:`")
            && let Some(relative) = bytes[index + 6..].iter().position(|byte| *byte == b'`')
        {
            let content = &line[index + 6..index + 6 + relative];
            let target = content
                .rsplit_once('<')
                .and_then(|(_, rest)| rest.strip_suffix('>'))
                .unwrap_or(content);
            let label = normalize(target);
            if !label.is_empty() {
                references.push((label, line_number));
            }
            index += 6 + relative + 1;
            continue;
        }
        if bytes[index] == b'_'
            && index > 0
            && bytes
                .get(index + 1)
                .is_none_or(|byte| !byte.is_ascii_alphanumeric() && *byte != b'_')
            && bytes
                .get(index.wrapping_sub(1))
                .is_some_and(u8::is_ascii_alphanumeric)
            && bytes.get(index.wrapping_sub(2)) != Some(&b'\\')
        {
            let mut start = index;
            while start > 0
                && (bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'-')
            {
                start -= 1;
            }
            let label = normalize(&line[start..index]);
            if !label.is_empty() {
                references.push((label, line_number));
            }
        }
        index += 1;
    }
}

fn is_adornment(line: &str) -> bool {
    let Some(first) = line.chars().next() else {
        return false;
    };
    ADORNMENTS.contains(first) && line.chars().count() >= 2 && line.chars().all(|ch| ch == first)
}

pub(super) fn links(text: &str) -> Vec<Link> {
    let mut links = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line_number = index + 1;
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix(".. ") {
            let rest = rest.trim_start();
            if let Some(rest) = rest.strip_prefix('_')
                && let Some((_, value)) = rest.split_once(':')
            {
                push_target(&mut links, line_number, value.trim());
            } else if let Some((name, value)) = rest.split_once("::")
                && matches!(
                    name.trim().to_ascii_lowercase().as_str(),
                    "image" | "figure" | "include" | "literalinclude"
                )
            {
                push_target(&mut links, line_number, value.trim());
            }
        } else if let Some(rest) = trimmed.strip_prefix("__ ")
            && !rest.trim_start().starts_with('_')
        {
            push_target(&mut links, line_number, rest.trim());
        }
        collect_line_links(line, line_number, &mut links);
    }
    links
}

pub(super) fn anchors(text: &str) -> HashSet<String> {
    let mut anchors = HashSet::new();
    let lines: Vec<&str> = text.lines().collect();
    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix(".. _")
            && let Some((label, _)) = rest.split_once(':')
        {
            let label = normalize(label);
            if !label.is_empty() {
                anchors.insert(label);
            }
        }
        if index + 1 < lines.len()
            && is_adornment(lines[index + 1].trim())
            && !trimmed.is_empty()
            && !trimmed.starts_with(".. ")
            && !is_adornment(trimmed)
            && lines[index + 1].trim().chars().count() >= trimmed.chars().count()
        {
            let slug = super::md::slugify(trimmed);
            if !slug.is_empty() {
                anchors.insert(slug);
            }
        }
    }
    anchors
}

fn push_target(links: &mut Vec<Link>, line: usize, target: &str) {
    let target = target
        .trim()
        .strip_prefix('<')
        .and_then(|value| value.strip_suffix('>'))
        .unwrap_or(target.trim())
        .trim();
    if !target.is_empty() {
        links.push(Link {
            line,
            target: target.to_string(),
        });
    }
}

fn collect_line_links(line: &str, line_number: usize, links: &mut Vec<Link>) {
    let bytes = line.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'`' {
            let Some(relative) = bytes[index + 1..].iter().position(|byte| *byte == b'`') else {
                break;
            };
            let end = index + 1 + relative;
            let content = &line[index + 1..end];
            if let Some((role, target)) = role_prefix(line, index) {
                if matches!(role, "doc" | "download") {
                    push_embedded(links, line_number, target);
                } else if role == "ref" {
                    push_embedded_reference(links, line_number, target);
                }
            } else if bytes.get(end + 1).is_some_and(|byte| *byte == b'_') {
                if let Some(target) = embedded_target(content) {
                    push_target(links, line_number, target);
                } else {
                    let label = normalize(content);
                    if !label.is_empty() {
                        links.push(Link {
                            line: line_number,
                            target: format!("#{label}"),
                        });
                    }
                }
            }
            index = end + 1;
            continue;
        }
        if bytes[index] == b'_' && index > 0 {
            let next = bytes.get(index + 1).copied();
            let previous = bytes[index - 1];
            if !next.is_some_and(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
                && previous.is_ascii_alphanumeric()
                && bytes.get(index.wrapping_sub(2)) != Some(&b'\\')
            {
                let mut start = index - 1;
                while start > 0
                    && (bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'-')
                {
                    start -= 1;
                }
                let label = normalize(&line[start..index]);
                if !label.is_empty() {
                    links.push(Link {
                        line: line_number,
                        target: format!("#{label}"),
                    });
                }
            }
        }
        index += 1;
    }
}

fn role_prefix(line: &str, backtick: usize) -> Option<(&str, &str)> {
    let before = line.get(..backtick)?;
    let role_end = before.strip_suffix(':')?;
    let role_start = role_end.rfind(':')? + 1;
    let role = &role_end[role_start..];
    if role.is_empty()
        || !role
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
    {
        return None;
    }
    let rest = line.get(backtick + 1..)?;
    let close = rest.find('`')?;
    Some((role, rest[..close].trim()))
}

fn embedded_target(content: &str) -> Option<&str> {
    let start = content.rfind('<')?;
    let target = content[start + 1..].strip_suffix('>')?;
    (!target.trim().is_empty() && !content[..start].is_empty()).then_some(target.trim())
}

fn push_embedded(links: &mut Vec<Link>, line: usize, content: &str) {
    if let Some(target) = embedded_target(content) {
        push_target(links, line, target);
    } else {
        push_target(links, line, content);
    }
}

fn push_embedded_reference(links: &mut Vec<Link>, line: usize, content: &str) {
    let label = embedded_target(content).unwrap_or(content);
    let label = normalize(label);
    if !label.is_empty() {
        links.push(Link {
            line,
            target: format!("#{label}"),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_rst() {
        assert!(validate("Title\n=====\n\nBody\n").is_empty());
        assert_eq!(validate("Long Title\n====\n").len(), 1);
        assert!(validate("Title\n=====\n\n----\n").is_empty());
        assert!(validate(".. _target:\n\nSee target_.\n").is_empty());
        assert_eq!(validate(".. _a:\n.. _a:\n").len(), 1);
        assert_eq!(validate("See missing_.\n").len(), 1);
        assert_eq!(validate(":ref:`missing`\n").len(), 1);
    }
    #[test]
    fn extracts_rst_links_and_anchors() {
        let text = "Title\n=====\n\n.. _intro:\nSee `Home <index.html>`_ and target_.\n.. _ext: https://example.com\n.. image:: img/pic.png\n:doc:`guide <guide.rst>`\n:ref:`here <intro>`\n";
        let extracted: Vec<(usize, String)> = links(text)
            .into_iter()
            .map(|link| (link.line, link.target))
            .collect();
        assert!(extracted.contains(&(5, "index.html".to_string())));
        assert!(extracted.contains(&(5, "#target".to_string())));
        assert!(extracted.contains(&(6, "https://example.com".to_string())));
        assert!(extracted.contains(&(7, "img/pic.png".to_string())));
        assert!(extracted.contains(&(8, "guide.rst".to_string())));
        assert!(extracted.contains(&(9, "#intro".to_string())));
        let ids = anchors(text);
        assert!(ids.contains("intro"));
        assert!(ids.contains("title"));
    }
}
