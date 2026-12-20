// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::{HashMap, HashSet};

use super::links::Link;

pub(super) fn validate(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let mut stack: Vec<(u8, usize)> = Vec::new();
    let mut labels: HashMap<String, usize> = HashMap::new();
    let mut references: Vec<(String, usize)> = Vec::new();
    let bytes = text.as_bytes();
    let mut index = 0;
    let mut line = 1usize;

    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'\n' {
            line += 1;
            index += 1;
            continue;
        }
        if byte == b'"' {
            let start_line = line;
            index += 1;
            let mut closed = false;
            while index < bytes.len() {
                match bytes[index] {
                    b'\\' => index += 2,
                    b'"' => {
                        index += 1;
                        closed = true;
                        break;
                    }
                    b'\n' => {
                        line += 1;
                        index += 1;
                    }
                    _ => index += 1,
                }
            }
            if !closed {
                errors.push(format!("line {start_line}: unclosed string"));
            }
            continue;
        }
        if byte == b'/' && index + 1 < bytes.len() && bytes[index + 1] == b'/' {
            while index < bytes.len() && bytes[index] != b'\n' {
                index += 1;
            }
            continue;
        }
        if byte == b'/' && index + 1 < bytes.len() && bytes[index + 1] == b'*' {
            let start_line = line;
            index += 2;
            let mut closed = false;
            while index + 1 < bytes.len() {
                if bytes[index] == b'*' && bytes[index + 1] == b'/' {
                    index += 2;
                    closed = true;
                    break;
                }
                if bytes[index] == b'\n' {
                    line += 1;
                }
                index += 1;
            }
            if !closed {
                errors.push(format!("line {start_line}: unclosed block comment"));
                index = bytes.len();
            }
            continue;
        }
        match byte {
            b'(' | b'[' | b'{' => stack.push((byte, line)),
            b')' | b']' | b'}' => {
                let expected = match byte {
                    b')' => b'(',
                    b']' => b'[',
                    _ => b'{',
                };
                match stack.pop() {
                    Some((open, _)) if open == expected => {}
                    Some((open, open_line)) => errors.push(format!(
                        "line {line}: closing {} does not match {} from line {open_line}",
                        byte as char, open as char
                    )),
                    None => {
                        errors.push(format!("line {line}: unexpected closing {}", byte as char))
                    }
                }
            }
            b'<' => {
                if let Some((label, end)) = parse_label(text, index) {
                    if let Some(first) = labels.get(&label) {
                        errors.push(format!(
                            "line {line}: duplicate label '<{label}>' (first at line {first})"
                        ));
                    } else {
                        labels.insert(label, line);
                    }
                    index = end;
                    continue;
                }
            }
            b'@' => {
                let previous = index
                    .checked_sub(1)
                    .and_then(|offset| bytes.get(offset))
                    .copied();
                if !previous.is_some_and(|byte| byte.is_ascii_alphanumeric() || byte == b'.') {
                    let mut end = index + 1;
                    while end < bytes.len() && is_label_char(bytes[end]) {
                        end += 1;
                    }
                    if end > index + 1 {
                        let mut label = text[index + 1..end].to_string();
                        while label.ends_with(['.', ':', '-', '_']) {
                            label.pop();
                            end -= 1;
                        }
                        if !label.is_empty() {
                            references.push((label, line));
                            index = end;
                            continue;
                        }
                    }
                }
            }
            _ => {}
        }
        index += 1;
    }

    for (open, open_line) in stack {
        errors.push(format!("line {open_line}: unclosed {}", open as char));
    }
    for (label, line) in references {
        if !labels.contains_key(&label) {
            errors.push(format!("line {line}: unresolved reference '@{label}'"));
        }
    }
    errors
}

fn parse_label(text: &str, start: usize) -> Option<(String, usize)> {
    let bytes = text.as_bytes();
    let mut end = start + 1;
    if end >= bytes.len() || !bytes[end].is_ascii_alphabetic() && bytes[end] != b'_' {
        return None;
    }
    while end < bytes.len() && is_label_char(bytes[end]) {
        end += 1;
    }
    if bytes.get(end) != Some(&b'>') || end == start + 1 {
        return None;
    }
    Some((text[start + 1..end].to_string(), end + 1))
}

fn is_label_char(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b':' | b'.')
}

pub(super) fn links(text: &str) -> Vec<Link> {
    let chars: Vec<char> = text.chars().collect();
    let mut links = Vec::new();
    let mut index = 0;
    let mut line = 1usize;
    while index < chars.len() {
        match chars[index] {
            '\n' => {
                line += 1;
                index += 1;
            }
            '/' if chars.get(index + 1) == Some(&'/') => {
                while index < chars.len() && chars[index] != '\n' {
                    index += 1;
                }
            }
            '/' if chars.get(index + 1) == Some(&'*') => {
                index += 2;
                while index < chars.len() {
                    if chars[index] == '*' && chars.get(index + 1) == Some(&'/') {
                        index += 2;
                        break;
                    }
                    if chars[index] == '\n' {
                        line += 1;
                    }
                    index += 1;
                }
            }
            '"' => {
                let _ = read_string(&chars, &mut index, &mut line);
            }
            '#' => {
                let mut end = index + 1;
                while end < chars.len() && chars[end].is_ascii_alphabetic() {
                    end += 1;
                }
                let command: String = chars[index + 1..end].iter().collect();
                let start_line = line;
                if matches!(
                    command.as_str(),
                    "link" | "image" | "include" | "import" | "read" | "bibliography"
                ) {
                    let mut cursor = end;
                    skip_space(&chars, &mut cursor, &mut line);
                    if chars.get(cursor) == Some(&'(') {
                        cursor += 1;
                        skip_space(&chars, &mut cursor, &mut line);
                    }
                    if let Some(target) = peek_string(&chars, cursor) {
                        let target = target.trim();
                        if !target.is_empty() && (command != "import" || !target.starts_with('@')) {
                            links.push(Link {
                                line: start_line,
                                target: target.to_string(),
                            });
                        }
                        let mut next = cursor;
                        let _ = read_string(&chars, &mut next, &mut line);
                        index = next;
                        continue;
                    }
                } else if command == "ref" {
                    let mut cursor = end;
                    skip_space(&chars, &mut cursor, &mut line);
                    if chars.get(cursor) == Some(&'(') {
                        cursor += 1;
                        skip_space(&chars, &mut cursor, &mut line);
                        if let Some((label, next)) = parse_label_at(&chars, cursor) {
                            links.push(Link {
                                line: start_line,
                                target: format!("#{label}"),
                            });
                            index = next;
                            continue;
                        }
                    }
                }
                index = end;
            }
            '@' => {
                let previous = index
                    .checked_sub(1)
                    .and_then(|offset| chars.get(offset))
                    .copied();
                if !previous
                    .is_some_and(|character| character.is_ascii_alphanumeric() || character == '.')
                {
                    let mut end = index + 1;
                    while end < chars.len() && is_typst_label_char(chars[end]) {
                        end += 1;
                    }
                    let mut label: String = chars[index + 1..end].iter().collect();
                    while label.ends_with(['.', ':', '-', '_']) {
                        label.pop();
                    }
                    if !label.is_empty() {
                        links.push(Link {
                            line,
                            target: format!("#{label}"),
                        });
                    }
                    index = end;
                    continue;
                }
                index += 1;
            }
            _ => index += 1,
        }
    }
    links
}

pub(super) fn anchors(text: &str) -> HashSet<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut anchors = HashSet::new();
    let mut index = 0;
    let mut line = 1usize;
    while index < chars.len() {
        match chars[index] {
            '\n' => {
                line += 1;
                index += 1;
            }
            '/' if chars.get(index + 1) == Some(&'/') => {
                while index < chars.len() && chars[index] != '\n' {
                    index += 1;
                }
            }
            '/' if chars.get(index + 1) == Some(&'*') => {
                index += 2;
                while index < chars.len() {
                    if chars[index] == '*' && chars.get(index + 1) == Some(&'/') {
                        index += 2;
                        break;
                    }
                    if chars[index] == '\n' {
                        line += 1;
                    }
                    index += 1;
                }
            }
            '"' => {
                let _ = read_string(&chars, &mut index, &mut line);
            }
            '<' => {
                if let Some((label, next)) = parse_label_at(&chars, index) {
                    anchors.insert(label);
                    index = next;
                    continue;
                }
                index += 1;
            }
            _ => index += 1,
        }
    }
    anchors
}

fn is_typst_label_char(byte: char) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, '_' | '-' | ':' | '.')
}

fn parse_label_at(chars: &[char], start: usize) -> Option<(String, usize)> {
    if chars.get(start) != Some(&'<') {
        return None;
    }
    let first = *chars.get(start + 1)?;
    if !first.is_ascii_alphabetic() && first != '_' {
        return None;
    }
    let mut end = start + 2;
    while end < chars.len() && is_typst_label_char(chars[end]) {
        end += 1;
    }
    if chars.get(end) != Some(&'>') || end == start + 1 {
        return None;
    }
    Some((chars[start + 1..end].iter().collect(), end + 1))
}

fn skip_space(chars: &[char], index: &mut usize, line: &mut usize) {
    while *index < chars.len() && chars[*index].is_whitespace() {
        if chars[*index] == '\n' {
            *line += 1;
        }
        *index += 1;
    }
}

fn peek_string(chars: &[char], start: usize) -> Option<String> {
    if chars.get(start) != Some(&'"') {
        return None;
    }
    let mut index = start + 1;
    let mut value = String::new();
    while index < chars.len() {
        let character = chars[index];
        if character == '\\' && index + 1 < chars.len() {
            value.push(chars[index + 1]);
            index += 2;
            continue;
        }
        if character == '"' {
            return Some(value);
        }
        value.push(character);
        index += 1;
    }
    None
}

fn read_string(chars: &[char], index: &mut usize, line: &mut usize) -> Option<String> {
    if chars.get(*index) != Some(&'"') {
        return None;
    }
    *index += 1;
    let mut value = String::new();
    while *index < chars.len() {
        let character = chars[*index];
        if character == '\\' && *index + 1 < chars.len() {
            if chars[*index + 1] == '\n' {
                *line += 1;
            }
            value.push(chars[*index + 1]);
            *index += 2;
            continue;
        }
        if character == '"' {
            *index += 1;
            return Some(value);
        }
        if character == '\n' {
            *line += 1;
        }
        value.push(character);
        *index += 1;
    }
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_typst() {
        assert!(validate("#let title = \"Hello )\"\n= Title\n#text(title) [body]\n").is_empty());
        assert_eq!(validate("#let x = (1, 2]\n").len(), 1);
        assert_eq!(validate("text \"unclosed\n").len(), 1);
        assert!(validate("// comment (\n/* block [ */\n#let x = 1\n").is_empty());
        assert!(validate("= Intro <intro>\nSee @intro.\n").is_empty());
        assert_eq!(validate("<a> <a>\n").len(), 1);
        assert_eq!(validate("@missing\n").len(), 1);
    }
    #[test]
    fn extracts_typst_links_and_anchors() {
        let text = "= Intro <intro>\nSee @intro and <other>.\n#link(\"https://example.com\")[site]\n#image(\"img/pic.png\")\n#include \"chapter.typ\"\n#import \"@preview/pkg:1.0\": *\n// #link(\"ignored.html\")\n#ref(<intro>)\n";
        let extracted: Vec<(usize, String)> = links(text)
            .into_iter()
            .map(|link| (link.line, link.target))
            .collect();
        assert!(extracted.contains(&(2, "#intro".to_string())));
        assert!(extracted.contains(&(3, "https://example.com".to_string())));
        assert!(extracted.contains(&(4, "img/pic.png".to_string())));
        assert!(extracted.contains(&(5, "chapter.typ".to_string())));
        assert!(extracted.contains(&(8, "#intro".to_string())));
        assert!(!extracted.iter().any(|(_, target)| target == "ignored.html"));
        assert!(
            !extracted
                .iter()
                .any(|(_, target)| target == "@preview/pkg:1.0")
        );
        let ids = anchors(text);
        assert!(ids.contains("intro"));
        assert!(ids.contains("other"));
    }
}
