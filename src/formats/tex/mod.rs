// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::{HashMap, HashSet};

use super::links::Link;

pub(super) fn validate(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let mut labels: HashMap<String, usize> = HashMap::new();
    let mut references: Vec<(String, usize)> = Vec::new();
    let mut braces = 0usize;
    let mut brace_line = 1usize;
    let mut environments: Vec<(String, usize)> = Vec::new();
    let bytes = text.as_bytes();
    let mut index = 0;
    let mut line = 1usize;

    while index < bytes.len() {
        match bytes[index] {
            b'\n' => {
                line += 1;
                index += 1;
            }
            b'%' => {
                while index < bytes.len() && bytes[index] != b'\n' {
                    index += 1;
                }
            }
            b'\\' => {
                if index + 1 >= bytes.len() {
                    index += 1;
                    continue;
                }
                let mut command_end = index + 1;
                while command_end < bytes.len() && bytes[command_end].is_ascii_alphabetic() {
                    command_end += 1;
                }
                let command = &text[index + 1..command_end];
                if text[index..].starts_with("\\begin{") || text[index..].starts_with("\\end{") {
                    let is_begin = text[index..].starts_with("\\begin{");
                    let name_start = index + if is_begin { 7 } else { 5 };
                    if let Some(relative) = text[name_start..].find('}') {
                        let name = text[name_start..name_start + relative].to_string();
                        if is_begin {
                            environments.push((name, line));
                        } else {
                            match environments.pop() {
                                Some((open, _)) if open == name => {}
                                Some((open, open_line)) => errors.push(format!(
                                    "line {line}: \\end{{{name}}} closes \\begin{{{open}}} from line {open_line}"
                                )),
                                None => errors.push(format!(
                                    "line {line}: \\end{{{name}}} without matching \\begin"
                                )),
                            }
                        }
                        index = name_start + relative + 1;
                        continue;
                    }
                }
                if matches!(
                    command,
                    "label"
                        | "ref"
                        | "eqref"
                        | "pageref"
                        | "autoref"
                        | "vref"
                        | "cref"
                        | "Cref"
                        | "nameref"
                ) {
                    let mut cursor = command_end;
                    if bytes.get(cursor) == Some(&b'*') {
                        cursor += 1;
                    }
                    while cursor < bytes.len() && matches!(bytes[cursor], b' ' | b'\t') {
                        cursor += 1;
                    }
                    if bytes.get(cursor) == Some(&b'{')
                        && let Some(relative) = text[cursor + 1..].find('}')
                    {
                        let name = text[cursor + 1..cursor + 1 + relative].trim().to_string();
                        if name.is_empty() {
                            errors.push(format!("line {line}: \\{command}{{}} has an empty name"));
                        } else if command == "label" {
                            if let Some(first) = labels.get(&name) {
                                errors.push(format!(
                                    "line {line}: duplicate label '{name}' (first at line {first})"
                                ));
                            } else {
                                labels.insert(name, line);
                            }
                        } else {
                            references.push((name, line));
                        }
                        index = cursor + 1 + relative + 1;
                        continue;
                    }
                }
                index += 2;
            }
            b'{' => {
                if braces == 0 {
                    brace_line = line;
                }
                braces += 1;
                index += 1;
            }
            b'}' => {
                if braces == 0 {
                    errors.push(format!("line {line}: unmatched closing brace"));
                } else {
                    braces -= 1;
                }
                index += 1;
            }
            _ => index += 1,
        }
    }

    if braces > 0 {
        errors.push(format!("line {brace_line}: unclosed brace"));
    }
    for (name, open_line) in environments {
        errors.push(format!("line {open_line}: unclosed \\begin{{{name}}}"));
    }
    for (name, line) in references {
        if !labels.contains_key(&name) {
            errors.push(format!(
                "line {line}: unresolved reference to label '{name}'"
            ));
        }
    }
    errors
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
            '%' => {
                while index < chars.len() && chars[index] != '\n' {
                    index += 1;
                }
            }
            '\\' => {
                let start_line = line;
                let mut end = index + 1;
                while end < chars.len() && chars[end].is_ascii_alphabetic() {
                    end += 1;
                }
                let command: String = chars[index + 1..end].iter().collect();
                let mut cursor = end;
                let target = match command.as_str() {
                    "href" | "url" | "nolinkurl" | "includegraphics" | "input" | "include"
                    | "lstinputlisting" | "verbatiminput" => {
                        if command == "href" || command == "includegraphics" {
                            let _ = read_optional(&chars, &mut cursor, &mut line);
                        }
                        read_braced(&chars, &mut cursor, &mut line).map(|value| (value, false))
                    }
                    "hyperref" => {
                        if let Some(label) = read_optional(&chars, &mut cursor, &mut line) {
                            Some((format!("#{}", label.trim()), true))
                        } else {
                            read_braced(&chars, &mut cursor, &mut line).map(|value| (value, false))
                        }
                    }
                    "hyperlink" | "ref" | "eqref" | "pageref" | "autoref" | "vref" | "cref"
                    | "Cref" | "nameref" => read_braced(&chars, &mut cursor, &mut line)
                        .map(|label| (format!("#{}", label.trim()), true)),
                    _ => {
                        index = end;
                        continue;
                    }
                };
                if let Some((target, _)) = target {
                    let target = target.trim();
                    if !target.is_empty() {
                        links.push(Link {
                            line: start_line,
                            target: target.to_string(),
                        });
                    }
                }
                index = if cursor > index { cursor } else { end };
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
            '%' => {
                while index < chars.len() && chars[index] != '\n' {
                    index += 1;
                }
            }
            '\\' => {
                let mut end = index + 1;
                while end < chars.len() && chars[end].is_ascii_alphabetic() {
                    end += 1;
                }
                let command: String = chars[index + 1..end].iter().collect();
                if matches!(command.as_str(), "label" | "hypertarget") {
                    let mut cursor = end;
                    if let Some(name) = read_braced(&chars, &mut cursor, &mut line) {
                        let name = name.trim();
                        if !name.is_empty() {
                            anchors.insert(name.to_string());
                        }
                        index = cursor;
                        continue;
                    }
                }
                index = end;
            }
            _ => index += 1,
        }
    }
    anchors
}

fn skip_space(chars: &[char], index: &mut usize, line: &mut usize) {
    while *index < chars.len() && chars[*index].is_whitespace() {
        if chars[*index] == '\n' {
            *line += 1;
        }
        *index += 1;
    }
}

fn read_braced(chars: &[char], index: &mut usize, line: &mut usize) -> Option<String> {
    skip_space(chars, index, line);
    if chars.get(*index) != Some(&'{') {
        return None;
    }
    *index += 1;
    let mut depth = 1usize;
    let mut value = String::new();
    while *index < chars.len() {
        let character = chars[*index];
        match character {
            '\\' => {
                value.push(character);
                *index += 1;
                if *index < chars.len() {
                    if chars[*index] == '\n' {
                        *line += 1;
                    }
                    value.push(chars[*index]);
                    *index += 1;
                }
            }
            '{' => {
                depth += 1;
                value.push(character);
                *index += 1;
            }
            '}' => {
                depth -= 1;
                *index += 1;
                if depth == 0 {
                    return Some(value);
                }
                value.push(character);
            }
            '\n' => {
                *line += 1;
                value.push(' ');
                *index += 1;
            }
            _ => {
                value.push(character);
                *index += 1;
            }
        }
    }
    (!value.is_empty()).then_some(value)
}

fn read_optional(chars: &[char], index: &mut usize, line: &mut usize) -> Option<String> {
    skip_space(chars, index, line);
    if chars.get(*index) != Some(&'[') {
        return None;
    }
    *index += 1;
    let mut depth = 1usize;
    let mut value = String::new();
    while *index < chars.len() {
        let character = chars[*index];
        *index += 1;
        match character {
            '[' => {
                depth += 1;
                value.push(character);
            }
            ']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(value);
                }
                value.push(character);
            }
            '\n' => *line += 1,
            _ => value.push(character),
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_tex() {
        assert!(
            validate(
                "\\documentclass{article}\n\\begin{document}\nText \\textbf{ok}.\n\\end{document}\n"
            )
            .is_empty()
        );
        assert_eq!(
            validate("\\begin{document}\ntext\n\\end{itemize}\n").len(),
            1
        );
        assert_eq!(validate("\\begin{document}\ntext\n").len(), 1);
        assert_eq!(validate("unclosed { brace\n").len(), 1);
        assert!(validate("escaped \\{ is fine % } comment\n").is_empty());
        assert!(validate("\\label{sec:intro}\\section{Intro}\\ref{sec:intro}\n").is_empty());
        assert_eq!(validate("\\label{a}\\label{a}\n").len(), 1);
        assert_eq!(validate("\\label{a}\\ref{b}\n").len(), 1);
    }
    #[test]
    fn extracts_tex_links_and_anchors() {
        let text = "\\label{sec:intro}\nSee \\ref{sec:intro} and \\hyperref[sec:intro]{intro}.\n\\href{https://example.com}{site}\n\\url{guide.pdf}\n\\includegraphics[width=2cm]{img/pic.png}\n\\input{chapters/one}\n% \\href{ignored.html}{x}\n";
        let extracted: Vec<(usize, String)> = links(text)
            .into_iter()
            .map(|link| (link.line, link.target))
            .collect();
        assert!(extracted.contains(&(2, "#sec:intro".to_string())));
        assert!(extracted.contains(&(3, "https://example.com".to_string())));
        assert!(extracted.contains(&(4, "guide.pdf".to_string())));
        assert!(extracted.contains(&(5, "img/pic.png".to_string())));
        assert!(extracted.contains(&(6, "chapters/one".to_string())));
        assert!(!extracted.iter().any(|(_, target)| target == "ignored.html"));
        assert!(anchors(text).contains("sec:intro"));
    }
}
