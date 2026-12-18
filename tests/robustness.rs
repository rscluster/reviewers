// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use reviewers::formats::env::{entries, keys};
use reviewers::formats::links::{anchors, extract, is_external, split_anchor, supports_anchors};
use reviewers::formats::md::{heading_slugs, headings, slugify};
use reviewers::{
    CommentSyntax, DocFormat, changelog, count, editorconfig, hygiene, validate,
    validate_diagnostics, validate_instance,
};

const ALPHABET: &[char] = &[
    '\n', '\r', '\t', ' ', '#', '*', '-', '_', '`', '~', '>', '|', ':', ';', ',', '.', '(', ')',
    '[', ']', '{', '}', '<', '>', '"', '\'', '\\', '/', '?', '&', '=', '%', '!', '@', '$', '+',
    '0', '1', 'a', 'é', '中', '\u{feff}', '\u{0}', '\u{1b}',
];

fn random_text(state: &mut u64, length: usize) -> String {
    let mut text = String::with_capacity(length * 2);
    for _ in 0..length {
        *state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let index = ((*state >> 33) as usize) % ALPHABET.len();
        text.push(ALPHABET[index]);
    }
    text
}

fn exercise(text: &str) {
    for &format in DocFormat::ALL {
        let errors = validate(format, text);
        let diagnostics = validate_diagnostics(format, text);
        assert_eq!(errors.len(), diagnostics.len(), "{}", format.as_str());
        for (error, diagnostic) in errors.iter().zip(&diagnostics) {
            assert_eq!(&diagnostic.message, error);
        }
        let _ = extract(format, text);
        let _ = anchors(format, text);
        let _ = supports_anchors(format);
    }
    let _ = validate_instance(text, text);
    let _ = changelog::validate(text);
    let _ = editorconfig::validate(text);
    let _ = entries(text);
    let _ = keys(text);
    let options = hygiene::Options {
        max_line_length: Some(80),
        allow_crlf: false,
    };
    let _ = hygiene::check(text, options);
    let _ = hygiene::check_file("doc", text, options);
    let _ = hygiene::check_files([("a", text), ("b", text)], options);
    let _ = heading_slugs(text);
    let _ = headings(text);
    let _ = slugify(text);
    let _ = split_anchor(text);
    let _ = is_external(text);
    let syntaxes = [
        CommentSyntax::NONE,
        CommentSyntax::lines(&["//"]),
        CommentSyntax::lines(&["#"]),
        CommentSyntax::new(&["//"], Some(("/*", "*/"))),
        CommentSyntax::new(&["--"], Some(("--[[", "]]"))),
        CommentSyntax::block("<!--", "-->"),
        CommentSyntax::new(&["//"], Some(("/*", "*/"))).nested(),
    ];
    for syntax in syntaxes {
        let counts = count(text, syntax);
        assert_eq!(counts.total(), text.lines().count() as u64);
    }
}

#[test]
fn validators_do_not_panic_on_adversarial_input() {
    let seeds = [
        "",
        "\u{feff}",
        "# Title\n\n```\n",
        "---\na: &x [*x]\n---\n",
        "root = true\n\n[*]\nindent_style = tabs\n",
        "# Changelog\n\n## [Unreleased]\n\n### Nope\n",
        "{\"a\": []}",
        "openapi: 3.1.0\npaths:\n  /a{b}: get:\n    responses: {}\n",
        "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nEND:VCALENDAR\r\n",
        "msgid \"\"\nmsgstr \"unterminated\n",
        "[x](#) ![y](<>) `[z](a.md)\n",
        "$ref: #/$defs/missing~\n",
    ];
    for seed in seeds {
        exercise(seed);
    }

    let adversarial = [
        "[".repeat(1024),
        "{".repeat(1024),
        "\"".repeat(1024),
        "`".repeat(1024),
        "\\".repeat(1024),
        "#".repeat(1024),
        "## ".repeat(256),
        "$ref: #".repeat(128),
        "\u{0}".repeat(1024),
    ];
    for text in &adversarial {
        exercise(text);
    }

    let schema = r##"{
        "type": "object",
        "required": ["a"],
        "properties": {
            "a": { "type": "array", "items": { "type": "string", "minLength": 1 } },
            "b": { "$ref": "#/$defs/x" }
        },
        "$defs": { "x": { "enum": [1, 2] } },
        "additionalProperties": false
    }"##;
    for document in ["{}", "[]", "null", "{\"a\":[1,2,3]}", "{\"b\":9}"] {
        let _ = validate_instance(schema, document);
    }

    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    for length in [0usize, 1, 2, 5, 13, 64, 256, 1024] {
        for _ in 0..32 {
            let text = random_text(&mut state, length);
            exercise(&text);
        }
    }
}
