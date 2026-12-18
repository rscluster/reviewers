// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

//! Semantic validation for `.editorconfig` files.
//!
//! The checker is pure text processing: it validates section structure, the
//! root declaration and common EditorConfig property values. No filesystem or
//! network access is performed.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub sections: usize,
    pub errors: Vec<String>,
}

impl Report {
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }
}

pub fn validate(text: &str) -> Report {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut sections = 0usize;
    let mut errors = Vec::new();
    let mut in_section = false;
    let mut saw_root = false;
    for (number, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') {
            if line.ends_with(']') && line.len() > 2 {
                sections += 1;
                in_section = true;
            } else {
                errors.push(format!("line {}: malformed section header", number + 1));
            }
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            errors.push(format!("line {}: expected 'key = value'", number + 1));
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        if !in_section {
            if key.eq_ignore_ascii_case("root") {
                saw_root = value.eq_ignore_ascii_case("true");
                if !saw_root {
                    errors.push("root must be true at the top of the file".to_string());
                }
            } else {
                errors.push(format!("line {}: property outside a section", number + 1));
            }
            continue;
        }
        if let Some(problem) = validate_property(key, value) {
            errors.push(format!("line {}: {problem}", number + 1));
        }
    }
    if !saw_root {
        errors.push("missing 'root = true'".to_string());
    }
    Report { sections, errors }
}

fn validate_property(key: &str, value: &str) -> Option<String> {
    let key = key.to_ascii_lowercase();
    let value_lower = value.to_ascii_lowercase();
    match key.as_str() {
        "indent_style" if !matches!(value_lower.as_str(), "tab" | "space") => {
            Some("indent_style must be tab or space".to_string())
        }
        "end_of_line" if !matches!(value_lower.as_str(), "lf" | "crlf" | "cr") => {
            Some("end_of_line must be lf, crlf or cr".to_string())
        }
        "charset"
            if !matches!(
                value_lower.as_str(),
                "utf-8" | "utf-8-bom" | "latin1" | "utf-16be" | "utf-16le"
            ) =>
        {
            Some("charset is not a known value".to_string())
        }
        "trim_trailing_whitespace" | "insert_final_newline"
            if !matches!(value_lower.as_str(), "true" | "false") =>
        {
            Some(format!("{key} must be true or false"))
        }
        "indent_size" | "max_line_length" | "tab_width"
            if !value_lower.eq_ignore_ascii_case("tab") && value_lower.parse::<u32>().is_err() =>
        {
            Some(format!("{key} must be a number or 'tab'"))
        }
        _ => None,
    }
}

/// Matches an EditorConfig section glob against a relative path.
///
/// Patterns containing a slash are matched against the whole path; patterns
/// without a slash are matched against the file name at any depth. Supported
/// wildcards are `*`, `**`, `?`, character classes (`[abc]`, `[!abc]`) and
/// brace alternatives (`{a,b}`).
pub fn matches(pattern: &str, path: &str) -> bool {
    let pattern = pattern.trim();
    if pattern.is_empty() {
        return false;
    }
    let path = path.replace('\\', "/");
    let path = path.trim_start_matches("./").trim_start_matches('/');
    if pattern.contains('/') {
        return glob_matches(pattern.trim_start_matches('/'), path);
    }
    let name = path.rsplit('/').next().unwrap_or(path);
    glob_matches(pattern, name)
}

/// Matches a single EditorConfig glob against a path without basename logic.
pub fn glob_matches(pattern: &str, path: &str) -> bool {
    expand_braces(pattern)
        .iter()
        .any(|expanded| glob(expanded, path))
}

fn expand_braces(pattern: &str) -> Vec<String> {
    let Some(open) = pattern.find('{') else {
        return vec![pattern.to_string()];
    };
    let mut depth = 0usize;
    let mut close = None;
    for (offset, character) in pattern[open..].char_indices() {
        match character {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    close = Some(open + offset);
                    break;
                }
            }
            _ => {}
        }
    }
    let Some(close) = close else {
        return vec![pattern.to_string()];
    };
    let inner = &pattern[open + 1..close];
    let parts = split_braces(inner);
    if parts.len() <= 1 {
        return vec![pattern.to_string()];
    }
    let prefix = &pattern[..open];
    let suffix = &pattern[close + 1..];
    let mut expanded = Vec::new();
    for part in parts {
        let combined = format!("{prefix}{part}{suffix}");
        expanded.extend(expand_braces(&combined));
    }
    expanded
}

fn split_braces(inner: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (index, character) in inner.char_indices() {
        match character {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                parts.push(&inner[start..index]);
                start = index + 1;
            }
            _ => {}
        }
    }
    parts.push(&inner[start..]);
    parts
}

fn glob(pattern: &str, path: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let path: Vec<char> = path.chars().collect();
    match_glob(&pattern, &path)
}

fn match_glob(pattern: &[char], path: &[char]) -> bool {
    let Some(&head) = pattern.first() else {
        return path.is_empty();
    };
    match head {
        '*' => {
            let mut stars = 1;
            while pattern.get(stars) == Some(&'*') {
                stars += 1;
            }
            let rest = &pattern[stars..];
            if rest.first() == Some(&'/') {
                let rest = &rest[1..];
                if match_glob(rest, path) {
                    return true;
                }
                for (index, character) in path.iter().enumerate() {
                    if *character == '/' && match_glob(rest, &path[index + 1..]) {
                        return true;
                    }
                }
                return false;
            }
            let crosses_slash = stars > 1;
            if match_glob(rest, path) {
                return true;
            }
            for (index, character) in path.iter().enumerate() {
                if !crosses_slash && *character == '/' {
                    break;
                }
                if match_glob(rest, &path[index + 1..]) {
                    return true;
                }
            }
            false
        }
        '?' => !path.is_empty() && path[0] != '/' && match_glob(&pattern[1..], &path[1..]),
        '[' => match_class(pattern, path),
        '\\' => {
            if pattern.len() <= 1 {
                return path.first() == Some(&'\\') && match_glob(&[], &path[1..]);
            }
            !path.is_empty() && path[0] == pattern[1] && match_glob(&pattern[2..], &path[1..])
        }
        literal => !path.is_empty() && path[0] == literal && match_glob(&pattern[1..], &path[1..]),
    }
}

fn match_class(pattern: &[char], path: &[char]) -> bool {
    if path.is_empty() || path[0] == '/' {
        return false;
    }
    let Some(&'[') = pattern.first() else {
        return false;
    };
    let mut index = 1;
    let negate = matches!(pattern.get(index), Some('!') | Some('^'));
    if negate {
        index += 1;
    }
    let mut matched = false;
    let mut first = true;
    let mut closed = false;
    let target = path[0];
    while index < pattern.len() {
        let character = pattern[index];
        if character == ']' && !first {
            closed = true;
            index += 1;
            break;
        }
        first = false;
        if index + 2 < pattern.len() && pattern[index + 1] == '-' && pattern[index + 2] != ']' {
            let start = character;
            let end = pattern[index + 2];
            if start <= target && target <= end {
                matched = true;
            }
            index += 3;
        } else {
            if character == target {
                matched = true;
            }
            index += 1;
        }
    }
    if !closed {
        return target == '[' && match_glob(&pattern[1..], &path[1..]);
    }
    matched != negate && match_glob(&pattern[index..], &path[1..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_editorconfig_globs() {
        assert!(matches("*.rs", "src/main.rs"));
        assert!(matches("src/*.rs", "src/main.rs"));
        assert!(!matches("src/*.rs", "src/nested/main.rs"));
        assert!(matches("**/*.rs", "src/nested/main.rs"));
        assert!(matches("**/*.rs", "main.rs"));
        assert!(matches("src/**/mod.rs", "src/mod.rs"));
        assert!(matches("src/**/mod.rs", "src/a/b/mod.rs"));
        assert!(matches("?.txt", "a.txt"));
        assert!(matches("[a-c].txt", "b.txt"));
        assert!(!matches("[!a-c].txt", "b.txt"));
        assert!(matches("*.{rs,py}", "main.py"));
        assert!(matches("{Makefile,*.mk}", "Makefile"));
        assert!(matches("a/**", "a/b/c"));
        assert!(!matches("*.rs", "main.py"));
    }

    #[test]
    fn accepts_valid_editorconfig() {
        let report = validate("root = true\n\n[*]\nindent_style = space\nindent_size = 4\n");
        assert_eq!(report.sections, 1);
        assert!(report.errors.is_empty());
        assert!(report.is_valid());
    }

    #[test]
    fn rejects_unknown_values() {
        let report = validate("root = true\n\n[*]\nindent_style = tabs\nend_of_line = mac\n");
        assert_eq!(report.errors.len(), 2);
        assert!(
            report
                .errors
                .iter()
                .any(|error| error.contains("indent_style must be tab or space"))
        );
        assert!(
            report
                .errors
                .iter()
                .any(|error| error.contains("end_of_line must be lf, crlf or cr"))
        );
    }

    #[test]
    fn validates_structure_and_root_declaration() {
        let report =
            validate("root = false\nindent_style = space\n[*]\nindent_size = nope\nbad line\n[*\n");
        assert!(
            report
                .errors
                .iter()
                .any(|error| error.contains("property outside a section"))
        );
        assert!(
            report
                .errors
                .iter()
                .any(|error| error.contains("root must be true"))
        );
        assert!(
            report
                .errors
                .iter()
                .any(|error| error.contains("indent_size must be a number or 'tab'"))
        );
        assert!(
            report
                .errors
                .iter()
                .any(|error| error.contains("expected 'key = value'"))
        );
        assert!(
            report
                .errors
                .iter()
                .any(|error| error.contains("malformed section header"))
        );
        assert!(
            report
                .errors
                .iter()
                .any(|error| error.contains("missing 'root = true'"))
        );
    }
}
