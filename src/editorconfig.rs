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

#[cfg(test)]
mod tests {
    use super::*;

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
