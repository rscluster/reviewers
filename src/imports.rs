// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportKind {
    Static,
    Export,
    Require,
    Dynamic,
}

impl ImportKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Static => "import",
            Self::Export => "export",
            Self::Require => "require",
            Self::Dynamic => "dynamic",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Import {
    pub line: usize,
    pub specifier: String,
    pub kind: ImportKind,
}

pub const SOURCE_EXTENSIONS: &[&str] = &[
    ".ts", ".tsx", ".mts", ".cts", ".d.ts", ".js", ".jsx", ".mjs", ".cjs", ".json",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TokenKind {
    Ident,
    String,
    Punct,
    Other,
}

#[derive(Debug, Clone)]
struct Token {
    kind: TokenKind,
    value: String,
    line: usize,
}

pub fn is_supported(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            matches!(
                extension.to_ascii_lowercase().as_str(),
                "js" | "jsx" | "mjs" | "cjs" | "ts" | "tsx" | "mts" | "cts"
            )
        })
}

pub fn extract(source: &str) -> Vec<Import> {
    let tokens = tokenize(source);
    let mut imports = Vec::new();
    let mut index = 0;
    while index < tokens.len() {
        let token = &tokens[index];
        if token.kind == TokenKind::Ident && !is_member(&tokens, index) {
            let parsed = match token.value.as_str() {
                "import" => parse_import(&tokens, index),
                "export" => parse_export(&tokens, index),
                "require" => parse_require(&tokens, index),
                _ => None,
            };
            if let Some((next, import)) = parsed {
                imports.push(import);
                index = next;
                continue;
            }
        }
        index += 1;
    }
    imports
}

pub fn is_relative(specifier: &str) -> bool {
    specifier == "."
        || specifier == ".."
        || specifier.starts_with("./")
        || specifier.starts_with("../")
}

pub fn is_external(specifier: &str) -> bool {
    !is_relative(specifier) && !is_absolute_specifier(specifier)
}

fn is_absolute_specifier(specifier: &str) -> bool {
    if specifier.starts_with(['/', '\\']) || Path::new(specifier).is_absolute() {
        return true;
    }
    let bytes = specifier.as_bytes();
    bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'/' | b'\\')
}

pub fn resolve(
    from_file: &Path,
    specifier: &str,
    exists: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    if is_external(specifier) {
        return None;
    }
    let specifier = specifier
        .split(['?', '#'])
        .next()
        .filter(|value| !value.is_empty())?;
    let path = Path::new(specifier);
    let base = from_file.parent().unwrap_or_else(|| Path::new("."));
    let target = if is_absolute_specifier(specifier) {
        path.to_path_buf()
    } else {
        base.join(path)
    };
    candidates(&target)
        .into_iter()
        .find(|candidate| exists(candidate))
}

fn candidates(target: &Path) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    push_unique(&mut candidates, target.to_path_buf());
    let trailing_separator = target
        .to_string_lossy()
        .ends_with(std::path::MAIN_SEPARATOR);
    if target.extension().is_none() && !trailing_separator {
        for extension in SOURCE_EXTENSIONS {
            push_unique(&mut candidates, append_extension(target, extension));
        }
    }
    if let Some(extension) = target.extension().and_then(|value| value.to_str())
        && matches!(
            extension.to_ascii_lowercase().as_str(),
            "js" | "jsx" | "mjs" | "cjs"
        )
    {
        for extension in [".ts", ".tsx", ".mts", ".cts", ".d.ts"] {
            push_unique(
                &mut candidates,
                target.with_extension(extension.trim_start_matches('.')),
            );
        }
    }
    for extension in SOURCE_EXTENSIONS {
        push_unique(&mut candidates, target.join(format!("index{extension}")));
    }
    candidates
}

fn append_extension(path: &Path, extension: &str) -> PathBuf {
    let mut value = path.as_os_str().to_os_string();
    value.push(extension);
    PathBuf::from(value)
}

fn push_unique(candidates: &mut Vec<PathBuf>, candidate: PathBuf) {
    if !candidates.contains(&candidate) {
        candidates.push(candidate);
    }
}

fn is_member(tokens: &[Token], index: usize) -> bool {
    index > 0 && tokens[index - 1].kind == TokenKind::Punct && tokens[index - 1].value == "."
}

fn parse_import(tokens: &[Token], index: usize) -> Option<(usize, Import)> {
    let line = tokens[index].line;
    let next = tokens.get(index + 1)?;
    if next.kind == TokenKind::Punct && next.value == "." {
        return None;
    }
    if next.kind == TokenKind::Punct && next.value == "(" {
        return parse_call(tokens, index, ImportKind::Dynamic);
    }
    if next.kind == TokenKind::String && !next.value.contains("${") {
        return Some((
            index + 2,
            Import {
                line,
                specifier: next.value.clone(),
                kind: ImportKind::Static,
            },
        ));
    }
    parse_from(tokens, index, ImportKind::Static)
}

fn parse_export(tokens: &[Token], index: usize) -> Option<(usize, Import)> {
    let next = tokens.get(index + 1)?;
    if next.kind == TokenKind::Punct && matches!(next.value.as_str(), "*" | "{") {
        return parse_from(tokens, index, ImportKind::Export);
    }
    if next.kind == TokenKind::Ident && next.value == "type" {
        let after_type = tokens.get(index + 2)?;
        if after_type.kind == TokenKind::Punct && matches!(after_type.value.as_str(), "*" | "{") {
            return parse_from(tokens, index, ImportKind::Export);
        }
    }
    None
}

fn parse_require(tokens: &[Token], index: usize) -> Option<(usize, Import)> {
    let next = tokens.get(index + 1)?;
    if next.kind == TokenKind::Punct && next.value == "(" {
        return parse_call(tokens, index, ImportKind::Require);
    }
    None
}

fn parse_call(tokens: &[Token], index: usize, kind: ImportKind) -> Option<(usize, Import)> {
    let specifier = tokens.get(index + 2)?;
    if specifier.kind != TokenKind::String || specifier.value.contains("${") {
        return None;
    }
    Some((
        index + 3,
        Import {
            line: tokens[index].line,
            specifier: specifier.value.clone(),
            kind,
        },
    ))
}

fn parse_from(tokens: &[Token], index: usize, kind: ImportKind) -> Option<(usize, Import)> {
    let mut cursor = index + 1;
    while let Some(token) = tokens.get(cursor) {
        if token.kind == TokenKind::Punct && token.value == ";" {
            return None;
        }
        if cursor > index + 1
            && token.kind == TokenKind::Ident
            && matches!(token.value.as_str(), "import" | "export")
        {
            return None;
        }
        if token.kind == TokenKind::Ident
            && token.value == "from"
            && let Some(specifier) = tokens.get(cursor + 1)
            && specifier.kind == TokenKind::String
            && !specifier.value.contains("${")
        {
            return Some((
                cursor + 2,
                Import {
                    line: tokens[index].line,
                    specifier: specifier.value.clone(),
                    kind,
                },
            ));
        }
        cursor += 1;
    }
    None
}

fn tokenize(source: &str) -> Vec<Token> {
    let bytes = source.as_bytes();
    let mut tokens = Vec::new();
    let mut index = 0;
    let mut line = 1;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'\n' {
            line += 1;
            index += 1;
            continue;
        }
        if byte.is_ascii_whitespace() {
            index += 1;
            continue;
        }
        if byte == b'/' {
            if bytes.get(index + 1) == Some(&b'/') {
                index += 2;
                while index < bytes.len() && bytes[index] != b'\n' {
                    index += 1;
                }
                continue;
            }
            if bytes.get(index + 1) == Some(&b'*') {
                index += 2;
                while index < bytes.len() {
                    if bytes[index] == b'\n' {
                        line += 1;
                        index += 1;
                    } else if bytes[index] == b'*' && bytes.get(index + 1) == Some(&b'/') {
                        index += 2;
                        break;
                    } else {
                        index += 1;
                    }
                }
                continue;
            }
            if regex_allowed(tokens.last()) {
                (index, line) = skip_regex(bytes, index, line);
                continue;
            }
            tokens.push(Token {
                kind: TokenKind::Punct,
                value: "/".to_string(),
                line,
            });
            index += 1;
            continue;
        }
        if matches!(byte, b'\'' | b'"' | b'`') {
            let (token, next, next_line) = scan_string(source, bytes, index, line);
            tokens.push(token);
            index = next;
            line = next_line;
            continue;
        }
        if is_ident_start(byte) {
            let start = index;
            let start_line = line;
            index += 1;
            while index < bytes.len() && is_ident_continue(bytes[index]) {
                index += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Ident,
                value: source[start..index].to_string(),
                line: start_line,
            });
            continue;
        }
        if byte.is_ascii_digit() {
            let start = index;
            let start_line = line;
            index += 1;
            while index < bytes.len()
                && (bytes[index].is_ascii_alphanumeric() || matches!(bytes[index], b'_' | b'.'))
            {
                index += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Other,
                value: source[start..index].to_string(),
                line: start_line,
            });
            continue;
        }
        if byte.is_ascii() {
            tokens.push(Token {
                kind: TokenKind::Punct,
                value: source[index..index + 1].to_string(),
                line,
            });
            index += 1;
        } else {
            let character = source[index..].chars().next().unwrap_or('\0');
            index += character.len_utf8();
        }
    }
    tokens
}

fn is_ident_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || matches!(byte, b'_' | b'$')
}

fn is_ident_continue(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'$')
}

fn regex_allowed(previous: Option<&Token>) -> bool {
    let Some(previous) = previous else {
        return true;
    };
    match previous.kind {
        TokenKind::Punct => matches!(
            previous.value.as_str(),
            "(" | "["
                | "{"
                | ","
                | ";"
                | ":"
                | "="
                | "!"
                | "?"
                | "&"
                | "|"
                | "+"
                | "-"
                | "*"
                | "%"
                | "^"
                | "~"
                | "<"
                | ">"
        ),
        TokenKind::Ident => matches!(
            previous.value.as_str(),
            "return"
                | "case"
                | "throw"
                | "else"
                | "do"
                | "typeof"
                | "instanceof"
                | "in"
                | "of"
                | "new"
                | "delete"
                | "void"
                | "yield"
                | "await"
        ),
        TokenKind::String | TokenKind::Other => false,
    }
}

fn skip_regex(bytes: &[u8], start: usize, line: usize) -> (usize, usize) {
    let mut index = start + 1;
    let mut line = line;
    let mut in_class = false;
    while index < bytes.len() {
        match bytes[index] {
            b'\\' => index = (index + 2).min(bytes.len()),
            b'\n' => {
                line += 1;
                index += 1;
            }
            b'[' => {
                in_class = true;
                index += 1;
            }
            b']' => {
                in_class = false;
                index += 1;
            }
            b'/' if !in_class => {
                index += 1;
                while index < bytes.len() && bytes[index].is_ascii_alphabetic() {
                    index += 1;
                }
                break;
            }
            _ => index += 1,
        }
    }
    (index, line)
}

fn scan_string(source: &str, bytes: &[u8], start: usize, line: usize) -> (Token, usize, usize) {
    let quote = bytes[start];
    let start_line = line;
    let mut line = line;
    let mut index = start + 1;
    let mut value = String::new();
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'\\' {
            if let Some(&escaped) = bytes.get(index + 1) {
                match escaped {
                    b'n' => {
                        value.push('\n');
                        index += 2;
                    }
                    b'r' => {
                        value.push('\r');
                        index += 2;
                    }
                    b't' => {
                        value.push('\t');
                        index += 2;
                    }
                    b'\\' => {
                        value.push('\\');
                        index += 2;
                    }
                    b'\'' => {
                        value.push('\'');
                        index += 2;
                    }
                    b'"' => {
                        value.push('"');
                        index += 2;
                    }
                    b'`' => {
                        value.push('`');
                        index += 2;
                    }
                    b'\n' => {
                        line += 1;
                        value.push('\n');
                        index += 2;
                    }
                    _ => {
                        let character = source[index + 1..].chars().next().unwrap_or('\0');
                        value.push(character);
                        index += 1 + character.len_utf8();
                    }
                }
                continue;
            }
            index += 1;
            continue;
        }
        if byte == quote {
            index += 1;
            break;
        }
        if byte == b'\n' {
            line += 1;
            value.push('\n');
            index += 1;
            continue;
        }
        let character = source[index..].chars().next().unwrap_or('\0');
        value.push(character);
        index += character.len_utf8();
    }
    (
        Token {
            kind: TokenKind::String,
            value,
            line: start_line,
        },
        index,
        line,
    )
}

#[cfg(test)]
mod tests;
