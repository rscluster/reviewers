// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashSet;

use super::links::Link;

pub(super) fn validate(text: &str) -> Vec<String> {
    let mut parser = Parser::new(text);
    match parser.parse() {
        Ok(()) => Vec::new(),
        Err(err) => vec![format!("BibTeX: {err}")],
    }
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    keys: HashSet<String>,
}

impl Parser {
    fn new(text: &str) -> Self {
        Self {
            chars: text
                .strip_prefix('\u{feff}')
                .unwrap_or(text)
                .chars()
                .collect(),
            pos: 0,
            line: 1,
            keys: HashSet::new(),
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += 1;
        if ch == '\n' {
            self.line += 1;
        }
        Some(ch)
    }

    fn error<T>(&self, message: impl Into<String>) -> Result<T, String> {
        Err(format!("line {}: {}", self.line, message.into()))
    }

    fn skip_ws_comments(&mut self) {
        loop {
            while self.peek().is_some_and(char::is_whitespace) {
                self.bump();
            }
            if self.peek() == Some('%') {
                while self.peek().is_some_and(|ch| ch != '\n') {
                    self.bump();
                }
                continue;
            }
            break;
        }
    }

    fn parse(&mut self) -> Result<(), String> {
        loop {
            self.skip_ws_comments();
            if self.peek().is_none() {
                return Ok(());
            }
            if self.peek() != Some('@') {
                return self.error("expected '@' at entry start");
            }
            self.bump();
            let kind = self.parse_ident()?.to_ascii_lowercase();
            self.skip_ws_comments();
            let open = match self.peek() {
                Some('{') => '{',
                Some('(') => '(',
                _ => return self.error("expected '{' or '(' after entry type"),
            };
            let close = if open == '{' { '}' } else { ')' };
            self.bump();
            match kind.as_str() {
                "comment" | "string" | "preamble" => {
                    self.skip_balanced(open, close)?;
                }
                _ => self.parse_entry(open, close)?,
            }
        }
    }

    fn parse_ident(&mut self) -> Result<String, String> {
        let Some(first) = self.peek() else {
            return self.error("expected identifier");
        };
        if !(first.is_alphabetic() || first == '_') {
            return self.error("expected identifier");
        }
        let mut value = String::new();
        while self
            .peek()
            .is_some_and(|ch| ch.is_alphanumeric() || matches!(ch, '_' | '-' | ':' | '.'))
        {
            value.push(self.bump().unwrap());
        }
        Ok(value)
    }

    fn parse_entry(&mut self, open: char, close: char) -> Result<(), String> {
        self.skip_ws_comments();
        let key_start_line = self.line;
        let mut key = String::new();
        while let Some(ch) = self.peek() {
            if ch == ',' || ch == close {
                break;
            }
            if ch.is_whitespace() {
                self.bump();
                continue;
            }
            if ch == '{' || ch == '}' || ch == '(' || ch == ')' || ch == '=' || ch == '"' {
                return self.error("invalid citation key");
            }
            key.push(self.bump().unwrap());
        }
        if key.is_empty() {
            return self.error("empty citation key");
        }
        if !self.keys.insert(key.clone()) {
            return Err(format!(
                "line {key_start_line}: duplicate citation key '{key}'"
            ));
        }
        if self.peek() != Some(',') {
            if self.peek() == Some(close) {
                self.bump();
                return Ok(());
            }
            return self.error("expected ',' after citation key");
        }
        self.bump();
        let mut fields = HashSet::new();
        loop {
            self.skip_ws_comments();
            match self.peek() {
                Some(ch) if ch == close => {
                    self.bump();
                    return Ok(());
                }
                None => return self.error("unclosed entry"),
                Some(',') => {
                    self.bump();
                    continue;
                }
                _ => {}
            }
            let field_line = self.line;
            let field = self.parse_ident()?.to_ascii_lowercase();
            if !fields.insert(field.clone()) {
                return Err(format!(
                    "line {field_line}: duplicate field '{field}' in entry '{key}'"
                ));
            }
            self.skip_ws_comments();
            if self.peek() != Some('=') {
                return self.error(format!("expected '=' after field '{field}'"));
            }
            self.bump();
            self.parse_value(open, close)?;
            self.skip_ws_comments();
            match self.peek() {
                Some(',') => {
                    self.bump();
                }
                Some(ch) if ch == close => {
                    self.bump();
                    return Ok(());
                }
                _ => return self.error("expected ',' or closing delimiter after field value"),
            }
        }
    }

    fn parse_value(&mut self, _open: char, _close: char) -> Result<(), String> {
        loop {
            self.skip_ws_comments();
            match self.peek() {
                Some('{') => self.skip_balanced('{', '}')?,
                Some('"') => self.parse_quoted()?,
                Some(ch) if ch.is_alphanumeric() || matches!(ch, '_' | '-' | '.') => {
                    while self
                        .peek()
                        .is_some_and(|ch| ch.is_alphanumeric() || matches!(ch, '_' | '-' | '.'))
                    {
                        self.bump();
                    }
                }
                _ => return self.error("expected field value"),
            }
            self.skip_ws_comments();
            if self.peek() == Some('#') {
                self.bump();
                continue;
            }
            return Ok(());
        }
    }

    fn parse_quoted(&mut self) -> Result<(), String> {
        let start_line = self.line;
        self.bump();
        let mut brace_depth = 0usize;
        while let Some(ch) = self.bump() {
            match ch {
                '{' => brace_depth += 1,
                '}' => brace_depth = brace_depth.saturating_sub(1),
                '"' if brace_depth == 0 => return Ok(()),
                _ => {}
            }
        }
        Err(format!("line {start_line}: unclosed quoted value"))
    }

    fn skip_balanced(&mut self, open: char, close: char) -> Result<(), String> {
        let start_line = self.line;
        self.bump();
        let mut depth = 1usize;
        let mut in_quote = false;
        while let Some(ch) = self.bump() {
            if in_quote {
                if ch == '"' {
                    in_quote = false;
                }
                continue;
            }
            match ch {
                '"' => in_quote = true,
                ch if ch == open => depth += 1,
                ch if ch == close => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(());
                    }
                }
                _ => {}
            }
        }
        Err(format!("line {start_line}: unclosed '{open}'"))
    }
}

pub(super) fn links(text: &str) -> Vec<Link> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let chars: Vec<char> = text.chars().collect();
    let mut links = Vec::new();
    let mut index = 0;
    let mut line = 1usize;
    while index < chars.len() {
        let character = chars[index];
        match character {
            '\n' => {
                line += 1;
                index += 1;
            }
            '%' => {
                while index < chars.len() && chars[index] != '\n' {
                    index += 1;
                }
            }
            character if character.is_alphabetic() || character == '_' => {
                let mut end = index + 1;
                while end < chars.len()
                    && (chars[end].is_alphanumeric() || matches!(chars[end], '_' | '-' | '.'))
                {
                    end += 1;
                }
                let field: String = chars[index..end]
                    .iter()
                    .collect::<String>()
                    .to_ascii_lowercase();
                let mut cursor = end;
                skip_space(&chars, &mut cursor, &mut line);
                if chars.get(cursor) == Some(&'=') {
                    cursor += 1;
                    skip_space(&chars, &mut cursor, &mut line);
                    let value_line = line;
                    if let Some((value, next)) = read_value(&chars, cursor, &mut line) {
                        record_value(&field, &value, value_line, &mut links);
                        index = next;
                        continue;
                    }
                }
                index = end;
            }
            _ => index += 1,
        }
    }
    links
}

fn skip_space(chars: &[char], index: &mut usize, line: &mut usize) {
    loop {
        while *index < chars.len() && chars[*index].is_whitespace() {
            if chars[*index] == '\n' {
                *line += 1;
            }
            *index += 1;
        }
        if *index < chars.len() && chars[*index] == '%' {
            while *index < chars.len() && chars[*index] != '\n' {
                *index += 1;
            }
            continue;
        }
        break;
    }
}

fn read_value(chars: &[char], start: usize, line: &mut usize) -> Option<(String, usize)> {
    let mut index = start;
    match chars.get(index)? {
        '{' => {
            index += 1;
            let mut depth = 1usize;
            let mut value = String::new();
            while index < chars.len() {
                let character = chars[index];
                index += 1;
                match character {
                    '{' => {
                        depth += 1;
                        value.push(character);
                    }
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            return Some((value.trim().to_string(), index));
                        }
                        value.push(character);
                    }
                    '\n' => {
                        *line += 1;
                        value.push(' ');
                    }
                    '\\' if index < chars.len() => {
                        value.push(character);
                        if chars[index] == '\n' {
                            *line += 1;
                        }
                        value.push(chars[index]);
                        index += 1;
                    }
                    _ => value.push(character),
                }
            }
            Some((value.trim().to_string(), index))
        }
        '"' => {
            index += 1;
            let mut depth = 0usize;
            let mut value = String::new();
            while index < chars.len() {
                let character = chars[index];
                if character == '\\' && index + 1 < chars.len() {
                    value.push(character);
                    if chars[index + 1] == '\n' {
                        *line += 1;
                    }
                    value.push(chars[index + 1]);
                    index += 2;
                    continue;
                }
                if character == '{' {
                    depth += 1;
                } else if character == '}' {
                    depth = depth.saturating_sub(1);
                } else if character == '"' && depth == 0 {
                    index += 1;
                    return Some((value.trim().to_string(), index));
                }
                if character == '\n' {
                    *line += 1;
                    value.push(' ');
                } else {
                    value.push(character);
                }
                index += 1;
            }
            Some((value.trim().to_string(), index))
        }
        _ => {
            let start = index;
            while index < chars.len()
                && !chars[index].is_whitespace()
                && !matches!(chars[index], ',' | '}' | ')' | '#')
            {
                index += 1;
            }
            Some((chars[start..index].iter().collect::<String>(), index))
        }
    }
}

fn record_value(field: &str, value: &str, line: usize, links: &mut Vec<Link>) {
    let mut found_command = false;
    for target in url_commands(value) {
        if !target.is_empty() {
            links.push(Link { line, target });
            found_command = true;
        }
    }
    if field == "url" && !found_command && !value.is_empty() {
        links.push(Link {
            line,
            target: value.to_string(),
        });
    } else if field == "file" && !found_command && !value.is_empty() {
        let path = file_path(value);
        if !path.is_empty() {
            links.push(Link { line, target: path });
        }
    }
}

fn url_commands(value: &str) -> Vec<String> {
    let mut targets = Vec::new();
    let mut rest = value;
    while let Some(position) = rest.find("\\url{") {
        let after = &rest[position + 5..];
        let Some(end) = after.find('}') else {
            break;
        };
        let target = after[..end].trim();
        if !target.is_empty() {
            targets.push(target.to_string());
        }
        rest = &after[end + 1..];
    }
    targets
}

fn file_path(value: &str) -> String {
    let value = value.trim();
    if let Some(rest) = value.strip_prefix(':')
        && let Some((path, _)) = rest.split_once(':')
    {
        return path.trim().to_string();
    }
    if let Some((path, kind)) = value.rsplit_once(':')
        && matches!(kind, "PDF" | "PS" | "DVI" | "HTML" | "TXT")
    {
        return path.trim().to_string();
    }
    value.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_bibtex() {
        let valid = "@article{dev2026,\n  author = {Dev},\n  title = {Docs},\n  year = 2026\n}\n";
        assert!(validate(valid).is_empty(), "{:?}", validate(valid));
        assert_eq!(validate("@article{dev, title = {unclosed}").len(), 1);
        assert_eq!(
            validate("@article{dev, title = {a}\n@article{dev, title = {b}}").len(),
            1
        );
        assert_eq!(validate("@article{dev, title = {a}, title = {b}}").len(), 1);
    }
    #[test]
    fn extracts_bib_links() {
        let text = "@article{dev,\n  title = {Docs},\n  url = {https://example.com},\n  file = {papers/doc.pdf},\n  note = {\\url{https://mirror.example.com}}\n}\n";
        let extracted: Vec<(usize, String)> = links(text)
            .into_iter()
            .map(|link| (link.line, link.target))
            .collect();
        assert_eq!(
            extracted,
            vec![
                (3, "https://example.com".to_string()),
                (4, "papers/doc.pdf".to_string()),
                (5, "https://mirror.example.com".to_string()),
            ]
        );
    }
}
