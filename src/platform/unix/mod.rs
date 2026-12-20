// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

//! Unix path conventions shared by Linux, macOS and other Unix targets.

/// Unix uses `/` as the directory separator.
pub(super) fn ends_with_separator(path: &str) -> bool {
    path.ends_with('/')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_the_unix_separator() {
        assert!(ends_with_separator("dir/"));
        assert!(ends_with_separator("/project/src/"));
        assert!(!ends_with_separator("dir"));
        assert!(!ends_with_separator("dir/file.ts"));
    }
}
