// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use super::links::Link;

pub(super) fn validate(text: &str) -> Vec<String> {
    match validate_css(text) {
        Ok(()) => Vec::new(),
        Err(err) => vec![format!("CSS: {err}")],
    }
}

fn validate_css(raw: &str) -> Result<(), String> {
    let text = strip_comments(raw)?;
    let chars: Vec<char> = text.chars().collect();
    let mut pos = 0usize;
    let mut line = 1usize;
    let mut statement = String::new();
    let mut statement_line = 1usize;
    let mut braces: Vec<usize> = Vec::new();
    let mut groups: Vec<(char, usize)> = Vec::new();
    while pos < chars.len() {
        let ch = chars[pos];
        match ch {
            '\n' => {
                line += 1;
                statement.push(' ');
                pos += 1;
            }
            '"' | '\'' => {
                let quote = ch;
                let start_line = line;
                statement.push(ch);
                pos += 1;
                let mut closed = false;
                while pos < chars.len() {
                    let current = chars[pos];
                    if current == '\\' {
                        statement.push(current);
                        pos += 1;
                        if pos < chars.len() {
                            if chars[pos] == '\n' {
                                line += 1;
                            }
                            statement.push(chars[pos]);
                            pos += 1;
                        }
                        continue;
                    }
                    if current == '\n' {
                        return Err(format!("line {start_line}: unclosed string"));
                    }
                    statement.push(current);
                    pos += 1;
                    if current == quote {
                        closed = true;
                        break;
                    }
                }
                if !closed {
                    return Err(format!("line {start_line}: unclosed string"));
                }
            }
            '(' | '[' => {
                groups.push((ch, line));
                statement.push(ch);
                pos += 1;
            }
            ')' | ']' => {
                let open = if ch == ')' { '(' } else { '[' };
                let Some((expected, open_line)) = groups.pop() else {
                    return Err(format!("line {line}: unexpected '{ch}'"));
                };
                if expected != open {
                    return Err(format!(
                        "line {line}: '{ch}' does not match '{expected}' opened at line {open_line}"
                    ));
                }
                statement.push(ch);
                pos += 1;
            }
            '{' => {
                let prelude = statement.trim();
                if prelude.is_empty() {
                    return Err(format!("line {line}: block without selector or at-rule"));
                }
                if !groups.is_empty() {
                    return Err(format!("line {line}: unclosed '(' before block"));
                }
                braces.push(line);
                statement.clear();
                statement_line = line;
                pos += 1;
            }
            '}' => {
                validate_statement(statement.trim(), statement_line, !braces.is_empty())?;
                statement.clear();
                if braces.pop().is_none() {
                    return Err(format!("line {line}: unexpected '}}'"));
                }
                statement_line = line;
                pos += 1;
            }
            ';' => {
                validate_statement(statement.trim(), statement_line, !braces.is_empty())?;
                statement.clear();
                statement_line = line + 1;
                pos += 1;
            }
            other => {
                if statement.trim().is_empty() {
                    statement_line = line;
                }
                statement.push(other);
                pos += 1;
            }
        }
    }
    if let Some((open, open_line)) = groups.last() {
        return Err(format!("line {open_line}: unclosed '{open}'"));
    }
    if let Some(open_line) = braces.last() {
        return Err(format!("line {open_line}: unclosed '{{'"));
    }
    validate_statement(statement.trim(), statement_line, false)
}

fn validate_statement(text: &str, line: usize, in_block: bool) -> Result<(), String> {
    if text.is_empty() {
        return Ok(());
    }
    if text.starts_with('@') {
        return Ok(());
    }
    if let Some(colon) = find_colon(text) {
        let property = text[..colon].trim();
        let value = text[colon + 1..].trim();
        if property.is_empty()
            || !property
                .chars()
                .all(|ch| ch.is_alphanumeric() || matches!(ch, '-' | '_'))
        {
            return Err(format!("line {line}: invalid property name '{property}'"));
        }
        if value.is_empty() {
            return Err(format!(
                "line {line}: empty value for property '{property}'"
            ));
        }
        return Ok(());
    }
    if in_block {
        Err(format!(
            "line {line}: expected declaration 'property: value'"
        ))
    } else {
        Err(format!("line {line}: unexpected statement '{}'", text))
    }
}

fn find_colon(text: &str) -> Option<usize> {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut depth = 0i32;
    for (index, ch) in text.char_indices() {
        if let Some(active) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == active {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            ':' if depth == 0 => return Some(index),
            _ => {}
        }
    }
    None
}

fn strip_comments(raw: &str) -> Result<String, String> {
    let chars: Vec<char> = raw.chars().collect();
    let mut output = String::new();
    let mut pos = 0usize;
    let mut line = 1usize;
    let mut quote: Option<char> = None;
    while pos < chars.len() {
        let ch = chars[pos];
        if let Some(active) = quote {
            output.push(ch);
            if ch == '\n' {
                line += 1;
            }
            if ch == '\\' && pos + 1 < chars.len() {
                pos += 1;
                let next = chars[pos];
                if next == '\n' {
                    line += 1;
                }
                output.push(next);
            } else if ch == active {
                quote = None;
            }
            pos += 1;
            continue;
        }
        if matches!(ch, '"' | '\'') {
            quote = Some(ch);
            output.push(ch);
            pos += 1;
            continue;
        }
        if ch == '/' && chars.get(pos + 1) == Some(&'*') {
            let start_line = line;
            pos += 2;
            let mut closed = false;
            while pos + 1 < chars.len() {
                if chars[pos] == '*' && chars[pos + 1] == '/' {
                    pos += 2;
                    closed = true;
                    break;
                }
                if chars[pos] == '\n' {
                    line += 1;
                    output.push('\n');
                }
                pos += 1;
            }
            if !closed {
                return Err(format!("line {start_line}: unclosed comment"));
            }
            continue;
        }
        if ch == '\n' {
            line += 1;
        }
        output.push(ch);
        pos += 1;
    }
    Ok(output)
}

pub(super) fn links(text: &str) -> Vec<Link> {
    let chars: Vec<char> = text.chars().collect();
    let mut links = Vec::new();
    let mut line = 1usize;
    let mut index = 0usize;
    while index < chars.len() {
        let character = chars[index];
        if character == '\n' {
            line += 1;
            index += 1;
            continue;
        }
        if character == '/' && chars.get(index + 1) == Some(&'*') {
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
            continue;
        }
        if character == '\'' || character == '"' {
            index = skip_string(&chars, index, &mut line);
            continue;
        }
        if character == '@'
            && starts_keyword(&chars, index + 1, "import")
            && !chars.get(index + 7).is_some_and(|ch| is_ident_char(*ch))
        {
            let mut cursor = index + 7;
            skip_whitespace(&chars, &mut cursor, &mut line);
            if cursor < chars.len() && matches!(chars[cursor], '"' | '\'') {
                let target_line = line;
                let (target, next) = read_string(&chars, cursor, &mut line);
                push_link(&mut links, target_line, &target);
                index = next;
            } else {
                index = cursor;
            }
            continue;
        }
        if matches!(character, 'u' | 'U')
            && (index == 0 || !is_ident_char(chars[index - 1]))
            && starts_keyword(&chars, index, "url")
            && chars.get(index + 3) == Some(&'(')
        {
            let mut cursor = index + 4;
            skip_whitespace(&chars, &mut cursor, &mut line);
            let target_line = line;
            let (target, next) = if cursor < chars.len() && matches!(chars[cursor], '"' | '\'') {
                let (target, mut next) = read_string(&chars, cursor, &mut line);
                while next < chars.len() && chars[next] != ')' {
                    if chars[next] == '\n' {
                        line += 1;
                    }
                    next += 1;
                }
                if next < chars.len() {
                    next += 1;
                }
                (target, next)
            } else {
                let mut target = String::new();
                while cursor < chars.len() && chars[cursor] != ')' {
                    let ch = chars[cursor];
                    if ch == '\\' && cursor + 1 < chars.len() {
                        cursor += 1;
                        if chars[cursor] == '\n' {
                            line += 1;
                        } else {
                            target.push(chars[cursor]);
                        }
                        cursor += 1;
                        continue;
                    }
                    if ch == '\n' {
                        line += 1;
                        cursor += 1;
                        continue;
                    }
                    target.push(ch);
                    cursor += 1;
                }
                if cursor < chars.len() {
                    cursor += 1;
                }
                (target, cursor)
            };
            push_link(&mut links, target_line, &target);
            index = next;
            continue;
        }
        index += 1;
    }
    links
}

fn push_link(links: &mut Vec<Link>, line: usize, target: &str) {
    let target = target.trim();
    if !target.is_empty() && !target.starts_with('#') {
        links.push(Link {
            line,
            target: target.to_string(),
        });
    }
}

fn is_ident_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_')
}

fn starts_keyword(chars: &[char], start: usize, keyword: &str) -> bool {
    let Some(end) = start.checked_add(keyword.chars().count()) else {
        return false;
    };
    if end > chars.len() {
        return false;
    }
    chars[start..end]
        .iter()
        .zip(keyword.chars())
        .all(|(actual, expected)| actual.eq_ignore_ascii_case(&expected))
}

fn skip_whitespace(chars: &[char], index: &mut usize, line: &mut usize) {
    while *index < chars.len() && chars[*index].is_whitespace() {
        if chars[*index] == '\n' {
            *line += 1;
        }
        *index += 1;
    }
}

fn read_string(chars: &[char], start: usize, line: &mut usize) -> (String, usize) {
    let quote = chars[start];
    let mut index = start + 1;
    let mut target = String::new();
    while index < chars.len() {
        let ch = chars[index];
        if ch == '\\' && index + 1 < chars.len() {
            index += 1;
            if chars[index] == '\n' {
                *line += 1;
            } else {
                target.push(chars[index]);
            }
            index += 1;
            continue;
        }
        if ch == quote {
            index += 1;
            break;
        }
        if ch == '\n' {
            *line += 1;
            index += 1;
            break;
        }
        target.push(ch);
        index += 1;
    }
    (target, index)
}

fn skip_string(chars: &[char], start: usize, line: &mut usize) -> usize {
    read_string(chars, start, line).1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_css_links() {
        let text = "@import \"base.css\";\n/* url(ignored.png) */\nbody {\n  background: URL('img/bg.png');\n  src: url(\"font.woff2\") format(\"woff2\");\n}\n.a { content: \"url(not-a-link.png)\"; }\n";
        let targets: Vec<(usize, String)> = links(text)
            .into_iter()
            .map(|link| (link.line, link.target))
            .collect();
        assert_eq!(
            targets,
            vec![
                (1, "base.css".to_string()),
                (4, "img/bg.png".to_string()),
                (5, "font.woff2".to_string()),
            ]
        );
    }

    #[test]
    fn validates_css() {
        let valid = "body { color: red; margin: 0; }\n@media (min-width: 600px) { .a { display: block; } }\n";
        assert!(validate(valid).is_empty(), "{:?}", validate(valid));
        assert_eq!(validate("body { color: ; }").len(), 1);
        assert_eq!(validate("body { color: red;").len(), 1);
        assert_eq!(validate("body { broken }").len(), 1);
        assert_eq!(validate("/* unclosed").len(), 1);
    }
}
