// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

//! Generic line classification for code and comments.
//!
//! The caller supplies the comment tokens (line comments, an optional block
//! comment pair and whether block comments nest). The library only inspects
//! the text; reading files remains the caller's responsibility.

/// Number of code, comment and blank lines in a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Counts {
    /// Lines that contain at least one non-whitespace character outside comments.
    pub code: u64,
    /// Lines that only contain comment text (including blank lines inside a block comment).
    pub comments: u64,
    /// Lines without code or comment content.
    pub blank: u64,
}

impl Counts {
    /// Total number of lines counted.
    pub const fn total(self) -> u64 {
        self.code + self.comments + self.blank
    }

    /// Accumulates another line count into this one.
    pub fn add(&mut self, other: Self) {
        self.code += other.code;
        self.comments += other.comments;
        self.blank += other.blank;
    }
}

/// Comment tokens understood by [`count`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CommentSyntax<'a> {
    /// Tokens that start a comment until the end of the line.
    pub line: &'a [&'a str],
    /// Block comment open and close tokens.
    pub block: Option<(&'a str, &'a str)>,
    /// Whether block comments can contain nested block comments.
    pub nested: bool,
}

impl<'a> CommentSyntax<'a> {
    /// Syntax without comments.
    pub const NONE: Self = Self {
        line: &[],
        block: None,
        nested: false,
    };

    /// `//` line comments and `/* ... */` blocks, as used by C-like languages.
    pub const C_STYLE: Self = Self::new(&["//"], Some(("/*", "*/")));

    /// Like [`Self::C_STYLE`] but with nestable block comments, as in Rust.
    pub const C_NESTED: Self = Self::C_STYLE.nested();

    /// `//` line comments only, as used by Zig.
    pub const SLASH: Self = Self::lines(&["//"]);

    /// `#` line comments, as used by shell, Python, YAML and TOML.
    pub const HASH: Self = Self::lines(&["#"]);

    /// `--` line comments, as used by SQL and Lua.
    pub const DASH: Self = Self::lines(&["--"]);

    /// `<!-- ... -->` block comments, as used by HTML, XML and Markdown.
    pub const HTML: Self = Self::block("<!--", "-->");

    /// `//` and `#` line comments plus `/* ... */` blocks, as used by PHP.
    pub const PHP: Self = Self::new(&["//", "#"], Some(("/*", "*/")));

    /// `--` line comments and `--[[ ... ]]` blocks, as used by Lua.
    pub const LUA: Self = Self::new(&["--"], Some(("--[[", "]]")));

    /// `--` line comments and nested `{- ... -}` blocks, as used by Haskell.
    pub const HASKELL: Self = Self::new(&["--"], Some(("{-", "-}"))).nested();

    /// `#` line comments and `#[[ ... ]]` blocks, as used by CMake.
    pub const CMAKE: Self = Self::new(&["#"], Some(("#[[", "]]")));

    /// Builds a syntax from line and optional block comment tokens.
    pub const fn new(line: &'a [&'a str], block: Option<(&'a str, &'a str)>) -> Self {
        Self {
            line,
            block,
            nested: false,
        }
    }

    /// Builds a syntax with only line comment tokens.
    pub const fn lines(line: &'a [&'a str]) -> Self {
        Self::new(line, None)
    }

    /// Builds a syntax with only a block comment pair.
    pub const fn block(open: &'a str, close: &'a str) -> Self {
        Self::new(&[], Some((open, close)))
    }

    /// Marks block comments as nestable.
    pub const fn nested(mut self) -> Self {
        self.nested = true;
        self
    }
}

/// Classifies every line of `text` using `syntax`.
///
/// Line comments and block comments are recognized outside string literals
/// delimited by `'`, `"` or `` ` ``. A line with code before or after a comment
/// counts as code; blank lines inside a block comment count as comments.
pub fn count(text: &str, syntax: CommentSyntax<'_>) -> Counts {
    let mut counts = Counts::default();
    let mut depth: usize = 0;
    for line in text.lines() {
        let (kind, next_depth) = classify_line(line, syntax, depth);
        depth = next_depth;
        match kind {
            LineKind::Code => counts.code += 1,
            LineKind::Comment => counts.comments += 1,
            LineKind::Blank => counts.blank += 1,
        }
    }
    counts
}

enum LineKind {
    Code,
    Comment,
    Blank,
}

fn classify_line(line: &str, syntax: CommentSyntax<'_>, depth: usize) -> (LineKind, usize) {
    let bytes = line.as_bytes();
    let mut depth = depth;
    let mut index = 0;
    let mut code = false;
    let mut comment = depth > 0;
    while index < bytes.len() {
        if depth > 0 {
            comment = true;
            if let Some((open, close)) = syntax.block {
                if bytes[index..].starts_with(close.as_bytes()) {
                    depth -= 1;
                    index += close.len();
                    continue;
                }
                if syntax.nested && bytes[index..].starts_with(open.as_bytes()) {
                    depth += 1;
                    index += open.len();
                    continue;
                }
            }
            index += 1;
            continue;
        }
        if let Some((open, _)) = syntax.block
            && bytes[index..].starts_with(open.as_bytes())
        {
            comment = true;
            depth = 1;
            index += open.len();
            continue;
        }
        if syntax
            .line
            .iter()
            .any(|token| bytes[index..].starts_with(token.as_bytes()))
        {
            comment = true;
            break;
        }
        let byte = bytes[index];
        if matches!(byte, b'"' | b'\'' | b'`') {
            code = true;
            index = skip_string(bytes, index, byte);
            continue;
        }
        if byte.is_ascii_whitespace() {
            index += 1;
            continue;
        }
        code = true;
        index += 1;
    }
    let kind = if code {
        LineKind::Code
    } else if comment {
        LineKind::Comment
    } else {
        LineKind::Blank
    };
    (kind, depth)
}

fn skip_string(bytes: &[u8], mut index: usize, quote: u8) -> usize {
    index += 1;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'\\' {
            index += 2;
            continue;
        }
        if byte == quote {
            return index + 1;
        }
        index += 1;
    }
    index
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLASH: &[&str] = &["//"];

    #[test]
    fn counts_a_rust_like_file() {
        let text = "// line\n/// doc\nlet x = 1; // trailing\n\n/* block\n   still */\nlet s = \"// not\";\n/* inline */ let y = 2;\n";
        let counts = count(text, CommentSyntax::new(SLASH, Some(("/*", "*/"))));
        assert_eq!(
            counts,
            Counts {
                code: 3,
                comments: 4,
                blank: 1,
            }
        );
        assert_eq!(counts.total(), 8);
    }

    #[test]
    fn handles_nested_block_comments() {
        let syntax = CommentSyntax::new(SLASH, Some(("/*", "*/"))).nested();
        let counts = count("/* a /* b */ c */\ncode\n", syntax);
        assert_eq!(counts.comments, 1);
        assert_eq!(counts.code, 1);
    }

    #[test]
    fn counts_hash_comments_and_strings() {
        let syntax = CommentSyntax::lines(&["#"]);
        let counts = count("# c\nx = \"# not\"\ny = 1  # trailing\n\n", syntax);
        assert_eq!(counts.code, 2);
        assert_eq!(counts.comments, 1);
        assert_eq!(counts.blank, 1);
    }

    #[test]
    fn counts_html_comments() {
        let syntax = CommentSyntax::block("<!--", "-->");
        let counts = count("<!-- c -->\n<div>\n", syntax);
        assert_eq!(counts.comments, 1);
        assert_eq!(counts.code, 1);
    }

    #[test]
    fn handles_empty_text_and_no_comments() {
        assert_eq!(count("", CommentSyntax::NONE), Counts::default());
        let counts = count("a\n\nb\n", CommentSyntax::NONE);
        assert_eq!(counts.code, 2);
        assert_eq!(counts.blank, 1);
    }

    #[test]
    fn exposes_common_syntax_presets() {
        assert_eq!(count("// c\ncode\n", CommentSyntax::C_STYLE).comments, 1);
        assert_eq!(count("# c\ncode\n", CommentSyntax::HASH).comments, 1);
        assert_eq!(count("-- c\ncode\n", CommentSyntax::DASH).comments, 1);
        assert_eq!(count("<!-- c -->\ncode\n", CommentSyntax::HTML).comments, 1);
        assert_eq!(count("--[[ c ]]\ncode\n", CommentSyntax::LUA).comments, 1);
        assert_eq!(count("{- c -}\ncode\n", CommentSyntax::HASKELL).comments, 1);
        assert_eq!(count("#[[ c ]]\ncode\n", CommentSyntax::CMAKE).comments, 1);
        assert_eq!(
            count("/* a /* b */ c */\ncode\n", CommentSyntax::C_NESTED).comments,
            1
        );
    }

    #[test]
    fn adds_counts() {
        let mut total = Counts {
            code: 1,
            comments: 2,
            blank: 3,
        };
        total.add(Counts {
            code: 4,
            comments: 5,
            blank: 6,
        });
        assert_eq!(total.total(), 21);
    }
}
