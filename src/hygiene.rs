// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

//! File-oriented plain text hygiene checks.
//!
//! The checker is pure text processing: it reports a UTF-8 BOM, CRLF line
//! endings, trailing spaces or tabs, a missing final newline and lines longer
//! than a caller-provided limit. Callers read the text and pass it as [`check`]
//! for one document, [`check_file`] for a named document, or [`check_files`]
//! for a batch. No filesystem or network access is performed.

/// Default character limit used by file-oriented callers.
pub const DEFAULT_MAX_LINE_LENGTH: usize = 120;

/// Kind of hygiene issue found in a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssueKind {
    Bom,
    Crlf,
    TrailingWhitespace,
    MissingFinalNewline,
    LongLine,
}

impl IssueKind {
    /// Stable lowercase identifier for the issue kind.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Bom => "bom",
            Self::Crlf => "crlf",
            Self::TrailingWhitespace => "trailing-whitespace",
            Self::MissingFinalNewline => "missing-final-newline",
            Self::LongLine => "long-line",
        }
    }
}

/// One hygiene issue associated with a 1-based line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub line: usize,
    pub kind: IssueKind,
    pub message: String,
}

/// Options controlling [`check`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Options {
    /// Maximum allowed line length in characters; `None` disables the check.
    pub max_line_length: Option<usize>,
    /// Whether CRLF line endings are accepted instead of reported.
    pub allow_crlf: bool,
}

/// Result of checking a text for hygiene issues.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub issues: Vec<Issue>,
}

impl Report {
    /// Returns `true` when no issue was found.
    pub fn is_valid(&self) -> bool {
        self.issues.is_empty()
    }
}

/// Hygiene result for one named document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileReport {
    pub path: String,
    pub issues: Vec<Issue>,
}

impl FileReport {
    /// Returns `true` when the document has no hygiene issues.
    pub fn is_valid(&self) -> bool {
        self.issues.is_empty()
    }
}

/// Aggregated hygiene results for a batch of named documents.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Summary {
    /// Number of documents checked.
    pub files: usize,
    /// One report per checked document, in input order.
    pub results: Vec<FileReport>,
}

impl Summary {
    /// Returns `true` when every checked document is valid.
    pub fn is_valid(&self) -> bool {
        self.results.iter().all(FileReport::is_valid)
    }

    /// Number of checked documents that have at least one issue.
    pub fn invalid_files(&self) -> usize {
        self.results
            .iter()
            .filter(|report| !report.is_valid())
            .count()
    }

    /// Total number of issues across all documents.
    pub fn issue_count(&self) -> usize {
        self.results.iter().map(|report| report.issues.len()).sum()
    }

    /// Iterates over documents that have at least one issue.
    pub fn invalid(&self) -> impl Iterator<Item = &FileReport> {
        self.results.iter().filter(|report| !report.is_valid())
    }
}

/// Checks `text` for hygiene issues according to `options`.
///
/// A leading UTF-8 BOM is reported on line 1 and ignored for the remaining
/// checks. Lines are split on LF; a trailing CR before the LF is reported as a
/// CRLF line ending unless `options.allow_crlf` is set. Trailing spaces and
/// tabs are reported per line, and a non-empty text without a final LF is
/// reported once on its last line.
pub fn check(text: &str, options: Options) -> Report {
    let mut issues = Vec::new();
    let (text, has_bom) = match text.strip_prefix('\u{feff}') {
        Some(rest) => (rest, true),
        None => (text, false),
    };
    if has_bom {
        issues.push(Issue {
            line: 1,
            kind: IssueKind::Bom,
            message: "line 1: UTF-8 BOM".to_string(),
        });
    }

    let mut lines: Vec<&str> = text.split('\n').collect();
    if text.is_empty() || text.ends_with('\n') {
        lines.pop();
    }
    let line_count = lines.len();
    for (index, raw) in lines.iter().enumerate() {
        let line_number = index + 1;
        let (line, crlf) = match raw.strip_suffix('\r') {
            Some(line) => (line, true),
            None => (*raw, false),
        };
        if crlf && !options.allow_crlf {
            issues.push(Issue {
                line: line_number,
                kind: IssueKind::Crlf,
                message: format!("line {line_number}: CRLF line ending"),
            });
        }
        if line.trim_end_matches([' ', '\t']).len() != line.len() {
            issues.push(Issue {
                line: line_number,
                kind: IssueKind::TrailingWhitespace,
                message: format!("line {line_number}: trailing whitespace"),
            });
        }
        if let Some(maximum) = options.max_line_length {
            let length = line.chars().count();
            if length > maximum {
                issues.push(Issue {
                    line: line_number,
                    kind: IssueKind::LongLine,
                    message: format!(
                        "line {line_number}: line length {length} exceeds maximum of {maximum}"
                    ),
                });
            }
        }
    }
    if !text.is_empty() && !text.ends_with('\n') {
        issues.push(Issue {
            line: line_count.max(1),
            kind: IssueKind::MissingFinalNewline,
            message: format!("line {}: missing final newline", line_count.max(1)),
        });
    }
    Report { issues }
}

/// Checks a named document and returns its file report.
///
/// The `path` is stored verbatim for callers that display or aggregate
/// per-file results; it is never opened or resolved.
pub fn check_file(path: &str, text: &str, options: Options) -> FileReport {
    let report = check(text, options);
    FileReport {
        path: path.to_string(),
        issues: report.issues,
    }
}

/// Checks a batch of named documents and aggregates them into a [`Summary`].
///
/// Items are consumed lazily in input order; the path of each item is stored
/// verbatim and the text is checked with [`check`] using the same `options`
/// for every document. No filesystem access is performed.
pub fn check_files<I, P, T>(files: I, options: Options) -> Summary
where
    I: IntoIterator<Item = (P, T)>,
    P: AsRef<str>,
    T: AsRef<str>,
{
    let mut summary = Summary::default();
    for (path, text) in files {
        summary.files += 1;
        summary
            .results
            .push(check_file(path.as_ref(), text.as_ref(), options));
    }
    summary
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(report: &Report) -> Vec<IssueKind> {
        report.issues.iter().map(|issue| issue.kind).collect()
    }

    #[test]
    fn accepts_a_clean_text() {
        let report = check(
            "# Title\n\ntext\n",
            Options {
                max_line_length: Some(80),
                allow_crlf: false,
            },
        );
        assert!(report.is_valid(), "{:?}", report.issues);
    }

    #[test]
    fn reports_bom_crlf_and_trailing_whitespace() {
        let report = check("\u{feff}a \r\nb\t\r\n", Options::default());
        assert_eq!(
            kinds(&report),
            vec![
                IssueKind::Bom,
                IssueKind::Crlf,
                IssueKind::TrailingWhitespace,
                IssueKind::Crlf,
                IssueKind::TrailingWhitespace,
            ]
        );
        assert_eq!(report.issues[0].line, 1);
        assert_eq!(report.issues[1].line, 1);
        assert_eq!(report.issues[2].line, 1);
        assert_eq!(report.issues[3].line, 2);
        assert_eq!(report.issues[4].line, 2);
    }

    #[test]
    fn allows_crlf_when_requested() {
        let report = check(
            "a\r\nb\r\n",
            Options {
                allow_crlf: true,
                ..Options::default()
            },
        );
        assert!(report.is_valid(), "{:?}", report.issues);
    }

    #[test]
    fn reports_missing_final_newline_and_long_lines() {
        let report = check(
            "short\nlonger",
            Options {
                max_line_length: Some(5),
                allow_crlf: false,
            },
        );
        assert_eq!(
            kinds(&report),
            vec![IssueKind::LongLine, IssueKind::MissingFinalNewline]
        );
        assert_eq!(report.issues[0].line, 2);
        assert!(report.issues[0].message.contains("6 exceeds maximum of 5"));
        assert_eq!(report.issues[1].line, 2);
    }

    #[test]
    fn counts_characters_for_long_lines() {
        let report = check(
            "ééé\n",
            Options {
                max_line_length: Some(3),
                ..Options::default()
            },
        );
        assert!(report.is_valid());
    }

    #[test]
    fn handles_empty_text_and_bom_only() {
        assert!(check("", Options::default()).is_valid());
        let report = check("\u{feff}", Options::default());
        assert_eq!(kinds(&report), vec![IssueKind::Bom]);
    }

    #[test]
    fn checks_named_files_and_aggregates() {
        let options = Options {
            max_line_length: Some(DEFAULT_MAX_LINE_LENGTH),
            ..Options::default()
        };
        let single = check_file("a.txt", "trailing \n", options);
        assert_eq!(single.path, "a.txt");
        assert!(!single.is_valid());
        assert_eq!(single.issues.len(), 1);

        let summary = check_files([("a.txt", "trailing \n"), ("b.txt", "clean\n")], options);
        assert_eq!(summary.files, 2);
        assert_eq!(summary.results.len(), 2);
        assert_eq!(summary.invalid_files(), 1);
        assert_eq!(summary.issue_count(), 1);
        assert!(!summary.is_valid());
        assert_eq!(
            summary
                .invalid()
                .map(|report| report.path.as_str())
                .collect::<Vec<_>>(),
            vec!["a.txt"]
        );

        let empty = check_files(std::iter::empty::<(&str, &str)>(), options);
        assert!(empty.is_valid());
        assert_eq!(empty.files, 0);
        assert_eq!(empty.issue_count(), 0);
    }
}
