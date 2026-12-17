// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

//! Keep a Changelog validation.
//!
//! The checker is pure text processing: it parses Markdown headings, looks for
//! required version dates and allowed change sections, and returns the versions
//! it found together with human-readable errors. No filesystem or network
//! access is performed.

use crate::formats::md::fence_marker;

const ALLOWED_SECTIONS: &[&str] = &[
    "added",
    "changed",
    "deprecated",
    "removed",
    "fixed",
    "security",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    pub version: String,
    pub date: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub versions: Vec<Version>,
    pub errors: Vec<String>,
}

impl Report {
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }
}

pub fn validate(text: &str) -> Report {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut versions = Vec::new();
    let mut errors = Vec::new();
    let mut has_h1 = false;
    let mut fence: Option<(char, usize)> = None;
    for (number, raw) in text.lines().enumerate() {
        let trimmed = raw.trim_start();
        if let Some((character, count)) = fence_marker(trimmed) {
            match fence {
                None => fence = Some((character, count)),
                Some((open_character, open_count))
                    if character == open_character && count >= open_count =>
                {
                    fence = None;
                }
                Some(_) => {}
            }
            continue;
        }
        if fence.is_some() {
            continue;
        }
        let line = raw.trim_end();
        if line.starts_with("# ") {
            has_h1 = true;
            continue;
        }
        if let Some(rest) = line.strip_prefix("## ") {
            let (version, date) = parse_version_heading(rest);
            if version.is_empty() {
                errors.push(format!(
                    "line {}: version heading has no version",
                    number + 1
                ));
                continue;
            }
            let unreleased = version.eq_ignore_ascii_case("unreleased");
            if !unreleased {
                match &date {
                    Some(date) if valid_date(date) => {}
                    Some(date) => errors.push(format!(
                        "line {}: invalid date '{date}' (expected YYYY-MM-DD)",
                        number + 1
                    )),
                    None => errors.push(format!(
                        "line {}: version {version} is missing a YYYY-MM-DD date",
                        number + 1
                    )),
                }
            }
            versions.push(Version { version, date });
            continue;
        }
        if let Some(rest) = line.strip_prefix("### ") {
            let section = rest
                .split(" - ")
                .next()
                .unwrap_or(rest)
                .trim()
                .to_ascii_lowercase();
            if !ALLOWED_SECTIONS.contains(&section.as_str()) {
                errors.push(format!(
                    "line {}: unknown section '{section}' (expected Added, Changed, Deprecated, Removed, Fixed or Security)",
                    number + 1
                ));
            }
        }
    }
    if !has_h1 {
        errors.push("missing '# Changelog' title".to_string());
    }
    Report { versions, errors }
}

fn parse_version_heading(rest: &str) -> (String, Option<String>) {
    let rest = rest.trim();
    let (version, tail) = if let Some(stripped) = rest.strip_prefix('[') {
        match stripped.split_once(']') {
            Some((version, tail)) => (version.trim().to_string(), tail.to_string()),
            None => (rest.to_string(), String::new()),
        }
    } else {
        let mut parts = rest.splitn(2, char::is_whitespace);
        (
            parts.next().unwrap_or("").to_string(),
            parts.next().unwrap_or("").to_string(),
        )
    };
    let date = tail
        .split(|c: char| c.is_whitespace() || c == '(' || c == ')')
        .find(|token| looks_like_date(token))
        .map(str::to_string);
    (version, date)
}

fn looks_like_date(token: &str) -> bool {
    let bytes = token.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| matches!(index, 4 | 7) || byte.is_ascii_digit())
}

fn valid_date(date: &str) -> bool {
    if !looks_like_date(date) {
        return false;
    }
    let parts: Vec<&str> = date.split('-').collect();
    let (Ok(year), Ok(month), Ok(day)) = (
        parts[0].parse::<u32>(),
        parts[1].parse::<u32>(),
        parts[2].parse::<u32>(),
    ) else {
        return false;
    };
    (1..=12).contains(&month) && (1..=31).contains(&day) && year >= 1970
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_changelog() {
        let report = validate("# Changelog\n\n## [1.0.0] - 2026-12-10\n\n### Added\n\n- thing\n");
        assert_eq!(report.versions.len(), 1);
        assert_eq!(report.versions[0].version, "1.0.0");
        assert_eq!(report.versions[0].date.as_deref(), Some("2026-12-10"));
        assert!(report.errors.is_empty());
        assert!(report.is_valid());
    }

    #[test]
    fn rejects_missing_date_and_bad_section() {
        let report = validate("# Changelog\n\n## [1.0.0]\n\n### Nope\n");
        assert!(
            report
                .errors
                .iter()
                .any(|error| error.contains("missing a YYYY-MM-DD"))
        );
        assert!(
            report
                .errors
                .iter()
                .any(|error| error.contains("unknown section"))
        );
    }

    #[test]
    fn allows_unreleased() {
        let report = validate("# Changelog\n\n## [Unreleased]\n\n### Fixed\n\n- bug\n");
        assert!(report.errors.is_empty());
        assert_eq!(report.versions[0].version, "Unreleased");
        assert_eq!(report.versions[0].date, None);
    }

    #[test]
    fn rejects_invalid_dates_and_missing_title() {
        let report = validate("## [1.0.0] - 2026-13-40\n");
        assert!(
            report
                .errors
                .iter()
                .any(|error| error.contains("invalid date"))
        );
        assert!(
            report
                .errors
                .iter()
                .any(|error| error.contains("missing '# Changelog' title"))
        );
    }

    #[test]
    fn ignores_fenced_code_blocks() {
        let report = validate(
            "# Changelog\n\n```markdown\n## [9.9.9] - bad\n### Nope\n```\n\n## [1.0.0] - 2026-12-10\n",
        );
        assert!(report.errors.is_empty());
        assert_eq!(report.versions.len(), 1);
        assert_eq!(report.versions[0].version, "1.0.0");
    }
}
