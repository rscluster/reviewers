// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

//! Semantic Versioning 2.0.0 parsing and precedence.
//!
//! The parser accepts an optional leading `v` for convenience, validates the
//! core version, pre-release identifiers and build metadata, and exposes a
//! precedence comparison that ignores build metadata. No IO is performed.

use std::cmp::Ordering;
use std::fmt;

/// A parsed semantic version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    /// Dot-separated pre-release identifiers without the leading `-`.
    pub pre: Option<String>,
    /// Dot-separated build identifiers without the leading `+`.
    pub build: Option<String>,
}

/// Parses a semantic version, accepting an optional leading `v`.
pub fn parse(input: &str) -> Option<Version> {
    let input = input.trim();
    let input = input.strip_prefix('v').unwrap_or(input);
    if input.is_empty() {
        return None;
    }

    let (rest, build) = match input.split_once('+') {
        Some((rest, build)) => {
            if !valid_identifiers(build, false) {
                return None;
            }
            (rest, Some(build.to_string()))
        }
        None => (input, None),
    };

    let (core, pre) = match rest.split_once('-') {
        Some((core, pre)) => {
            if !valid_identifiers(pre, true) {
                return None;
            }
            (core, Some(pre.to_string()))
        }
        None => (rest, None),
    };

    let mut parts = core.split('.');
    let (Some(major), Some(minor), Some(patch)) = (parts.next(), parts.next(), parts.next()) else {
        return None;
    };
    if parts.next().is_some() {
        return None;
    }

    Some(Version {
        major: parse_number(major)?,
        minor: parse_number(minor)?,
        patch: parse_number(patch)?,
        pre,
        build,
    })
}

/// Returns whether `input` is a valid semantic version.
pub fn is_valid(input: &str) -> bool {
    parse(input).is_some()
}

impl Version {
    /// Compares two versions by SemVer precedence, ignoring build metadata.
    pub fn compare(&self, other: &Self) -> Ordering {
        self.major
            .cmp(&other.major)
            .then_with(|| self.minor.cmp(&other.minor))
            .then_with(|| self.patch.cmp(&other.patch))
            .then_with(|| match (&self.pre, &other.pre) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(left), Some(right)) => compare_prerelease(left, right),
            })
    }
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if let Some(pre) = &self.pre {
            write!(formatter, "-{pre}")?;
        }
        if let Some(build) = &self.build {
            write!(formatter, "+{build}")?;
        }
        Ok(())
    }
}

fn parse_number(value: &str) -> Option<u64> {
    if value.is_empty() || (value.len() > 1 && value.starts_with('0')) {
        return None;
    }
    if !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

fn valid_identifiers(value: &str, prerelease: bool) -> bool {
    if value.is_empty() {
        return false;
    }
    value.split('.').all(|identifier| {
        if identifier.is_empty()
            || !identifier
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        {
            return false;
        }
        if prerelease
            && identifier.bytes().all(|byte| byte.is_ascii_digit())
            && identifier.len() > 1
            && identifier.starts_with('0')
        {
            return false;
        }
        true
    })
}

fn compare_prerelease(left: &str, right: &str) -> Ordering {
    let left: Vec<&str> = left.split('.').collect();
    let right: Vec<&str> = right.split('.').collect();
    for (left, right) in left.iter().zip(right.iter()) {
        let ordering = compare_identifier(left, right);
        if ordering != Ordering::Equal {
            return ordering;
        }
    }
    left.len().cmp(&right.len())
}

fn compare_identifier(left: &str, right: &str) -> Ordering {
    let left_numeric = left.bytes().all(|byte| byte.is_ascii_digit());
    let right_numeric = right.bytes().all(|byte| byte.is_ascii_digit());
    match (left_numeric, right_numeric) {
        (true, true) => left
            .parse::<u64>()
            .unwrap_or(u64::MAX)
            .cmp(&right.parse::<u64>().unwrap_or(u64::MAX)),
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (false, false) => left.cmp(right),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_core_prerelease_and_build() {
        let version = parse("v1.2.3-rc.1+build.7").expect("version");
        assert_eq!(version.major, 1);
        assert_eq!(version.minor, 2);
        assert_eq!(version.patch, 3);
        assert_eq!(version.pre.as_deref(), Some("rc.1"));
        assert_eq!(version.build.as_deref(), Some("build.7"));
        assert_eq!(version.to_string(), "1.2.3-rc.1+build.7");
    }

    #[test]
    fn rejects_invalid_versions() {
        for value in [
            "",
            "1",
            "1.2",
            "1.2.3.4",
            "01.2.3",
            "1.02.3",
            "1.2.03",
            "1.2.3-",
            "1.2.3+",
            "1.2.3-01",
            "1.2.3-a..b",
            "1.2.3-a_b",
        ] {
            assert!(!is_valid(value), "{value} should be invalid");
        }
    }

    #[test]
    fn compares_by_semver_precedence() {
        let ordered = [
            "1.0.0-alpha",
            "1.0.0-alpha.1",
            "1.0.0-alpha.beta",
            "1.0.0-beta",
            "1.0.0-beta.2",
            "1.0.0-beta.11",
            "1.0.0-rc.1",
            "1.0.0",
        ];
        for pair in ordered.windows(2) {
            let left = parse(pair[0]).expect("left");
            let right = parse(pair[1]).expect("right");
            assert_eq!(left.compare(&right), Ordering::Less, "{left} < {right}");
        }
        let with_build = parse("1.0.0+build").expect("build");
        let plain = parse("1.0.0").expect("plain");
        assert_eq!(with_build.compare(&plain), Ordering::Equal);
    }

    #[test]
    fn accepts_zero_and_numeric_prerelease() {
        assert!(is_valid("0.0.0"));
        assert!(is_valid("1.0.0-0.3.7"));
        assert!(!is_valid("1.0.0-00"));
    }
}
