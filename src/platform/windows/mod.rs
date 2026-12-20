// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

//! Windows path conventions.

/// Windows accepts both `/` and `\` as directory separators.
pub(super) fn ends_with_separator(path: &str) -> bool {
    path.ends_with(['/', '\\'])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_both_windows_separators() {
        assert!(ends_with_separator("dir/"));
        assert!(ends_with_separator("dir\\"));
        assert!(ends_with_separator("C:\\project\\src\\"));
        assert!(!ends_with_separator("dir"));
        assert!(!ends_with_separator("dir/file.ts"));
    }
}
