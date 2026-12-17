// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

pub(crate) fn line_number(text: &str, offset: usize) -> usize {
    let end = offset.min(text.len());
    text.as_bytes()[..end]
        .iter()
        .filter(|byte| **byte == b'\n')
        .count()
        + 1
}

pub(crate) fn strip_bom(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

use super::json::Value;
use super::links::Link;

pub(crate) fn parse_structured(text: &str) -> Result<Value, String> {
    match super::json::parse_value(text, false) {
        Ok(value) => Ok(value),
        Err(json_err) => match super::yaml::parse(text) {
            Ok(value) => Ok(value),
            Err(yaml_err) => Err(format!("JSON: {json_err}; {yaml_err}")),
        },
    }
}

pub(crate) fn resolve_pointer(root: &Value, pointer: &str) -> bool {
    if pointer.is_empty() {
        return true;
    }
    let Some(rest) = pointer.strip_prefix('/') else {
        return false;
    };
    let mut current = root;
    for raw in rest.split('/') {
        let token = raw.replace("~1", "/").replace("~0", "~");
        match current {
            Value::Object(entries) => match entries.iter().find(|(key, _)| key == &token) {
                Some((_, value)) => current = value,
                None => return false,
            },
            Value::Array(items) => match token.parse::<usize>() {
                Ok(index) if index < items.len() => current = &items[index],
                _ => return false,
            },
            _ => return false,
        }
    }
    true
}

pub(crate) fn validate_refs(root: &Value, label: &str, errors: &mut Vec<String>) {
    walk_refs(root, root, label, errors);
}

fn walk_refs(value: &Value, root: &Value, label: &str, errors: &mut Vec<String>) {
    match value {
        Value::Object(entries) => {
            for (key, child) in entries {
                if key == "$ref" {
                    match child {
                        Value::String(target) if target.trim().is_empty() => {
                            errors.push(format!("{label}: empty $ref"));
                        }
                        Value::String(target) if target.starts_with('#') => {
                            let pointer = target.strip_prefix('#').unwrap_or(target);
                            if !resolve_pointer(root, pointer) {
                                errors.push(format!("{label}: unresolved reference '{target}'"));
                            }
                        }
                        Value::String(_) => {}
                        _ => errors.push(format!("{label}: $ref must be a string")),
                    }
                }
                walk_refs(child, root, label, errors);
            }
        }
        Value::Array(items) => {
            for item in items {
                walk_refs(item, root, label, errors);
            }
        }
        _ => {}
    }
}

pub(crate) fn ref_links(text: &str) -> Vec<Link> {
    let text = strip_bom(text);
    let bytes = text.as_bytes();
    let mut links = Vec::new();
    let mut index = 0usize;
    let mut line = 1usize;
    while index < bytes.len() {
        if bytes[index] == b'\n' {
            line += 1;
            index += 1;
            continue;
        }
        if bytes[index..].starts_with(b"$ref") {
            let previous = index.checked_sub(1).and_then(|offset| bytes.get(offset));
            let next = bytes.get(index + 4).copied();
            if !previous
                .is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'_' || *byte == b'$')
                && !next.is_some_and(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
            {
                let mut cursor = index + 4;
                if matches!(bytes.get(cursor), Some(b'"' | b'\'')) {
                    cursor += 1;
                }
                while cursor < bytes.len() && matches!(bytes[cursor], b' ' | b'\t' | b'\r') {
                    cursor += 1;
                }
                if bytes.get(cursor) == Some(&b':') {
                    cursor += 1;
                    while cursor < bytes.len() && matches!(bytes[cursor], b' ' | b'\t' | b'\r') {
                        cursor += 1;
                    }
                    let (target, next_index) = read_ref_target(text, cursor);
                    if let Some(target) = target
                        && !target.is_empty()
                        && !target.starts_with('#')
                    {
                        links.push(Link { line, target });
                    }
                    index = next_index.max(index + 4);
                    continue;
                }
            }
        }
        index += 1;
    }
    links
}

fn read_ref_target(text: &str, start: usize) -> (Option<String>, usize) {
    let bytes = text.as_bytes();
    let Some(&first) = bytes.get(start) else {
        return (None, start);
    };
    if matches!(first, b'"' | b'\'') {
        let quote = first;
        let mut index = start + 1;
        let mut value = String::new();
        let raw_start = index;
        let mut escaped = false;
        while index < bytes.len() {
            if bytes[index] == b'\\' && index + 1 < bytes.len() {
                let raw = &text[raw_start..index];
                if !raw.is_empty() {
                    value.push_str(raw);
                }
                value.push(bytes[index + 1] as char);
                index += 2;
                escaped = true;
                break;
            }
            if bytes[index] == quote {
                break;
            }
            index += 1;
        }
        if escaped {
            let mut remainder_start = index;
            while index < bytes.len() && bytes[index] != quote {
                if bytes[index] == b'\\' && index + 1 < bytes.len() {
                    value.push_str(&text[remainder_start..index]);
                    value.push(bytes[index + 1] as char);
                    index += 2;
                    remainder_start = index;
                    continue;
                }
                index += 1;
            }
            value.push_str(&text[remainder_start..index]);
        } else {
            value.push_str(&text[raw_start..index]);
        }
        if bytes.get(index) == Some(&quote) {
            index += 1;
        }
        return (Some(value.trim().to_string()), index);
    }
    let mut end = start;
    while end < bytes.len() && !matches!(bytes[end], b'\n' | b'\r' | b' ' | b'\t' | b',' | b'}') {
        end += 1;
    }
    let target = text[start..end].trim();
    (Some(target.to_string()), end)
}
