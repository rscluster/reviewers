// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heading {
    pub level: usize,
    pub title: String,
    pub slug: String,
}

pub fn headings(text: &str) -> Vec<Heading> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let lines: Vec<&str> = text.lines().collect();
    let front_matter = super::front_matter_range(&lines);
    let mut headings = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut fence: Option<(char, usize)> = None;
    for (index, line) in lines.iter().enumerate() {
        if let Some((start, end)) = front_matter
            && index >= start
            && index <= end
        {
            continue;
        }
        let trimmed = line.trim_start();
        if let Some((character, count)) = super::fence_marker(trimmed) {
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
        if !trimmed.starts_with('#') {
            continue;
        }
        let level = trimmed.chars().take_while(|c| *c == '#').count();
        if level == 0 || level > 6 {
            continue;
        }
        let title = trimmed[level..].trim();
        if title.is_empty() {
            continue;
        }
        let base = slugify(title);
        let count = seen.entry(base.clone()).or_insert(0);
        let slug = if *count == 0 {
            base.clone()
        } else {
            format!("{base}-{count}")
        };
        *count += 1;
        headings.push(Heading {
            level,
            title: title.to_string(),
            slug,
        });
    }
    headings
}

pub fn heading_slugs(text: &str) -> HashSet<String> {
    headings(text)
        .into_iter()
        .map(|heading| heading.slug)
        .collect()
}

pub fn slugify(title: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = false;
    for character in title.chars() {
        if character.is_ascii_alphanumeric() {
            slug.push(character.to_ascii_lowercase());
            last_dash = false;
        } else if (character.is_whitespace() || character == '-' || character == '_')
            && !slug.is_empty()
            && !last_dash
        {
            slug.push('-');
            last_dash = true;
        }
    }
    slug.trim_matches('-').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_slugs() {
        assert_eq!(slugify("Hello, World!"), "hello-world");
        assert_eq!(slugify("  Multiple   spaces  "), "multiple-spaces");
    }

    #[test]
    fn collects_unique_heading_anchors() {
        let slugs = heading_slugs("# One\n## Two\n## Two\n```\n# Not\n```\n");
        assert!(slugs.contains("one"));
        assert!(slugs.contains("two"));
        assert!(slugs.contains("two-1"));
        assert!(!slugs.contains("not"));
    }

    #[test]
    fn builds_heading_outline_with_levels_and_unique_slugs() {
        let outline = headings("# Title\n\n## One\n### Details\n## One\n");
        let summary: Vec<(usize, &str, &str)> = outline
            .iter()
            .map(|heading| (heading.level, heading.title.as_str(), heading.slug.as_str()))
            .collect();
        assert_eq!(
            summary,
            vec![
                (1, "Title", "title"),
                (2, "One", "one"),
                (3, "Details", "details"),
                (2, "One", "one-1"),
            ]
        );
    }

    #[test]
    fn ignores_fences_and_front_matter_in_outline() {
        let outline = headings(
            "---\ntitle: doc\n# Not a heading\n---\n\n# Real\n\n~~~\n# Also not\n~~~\n\n## End\n",
        );
        let titles: Vec<&str> = outline
            .iter()
            .map(|heading| heading.title.as_str())
            .collect();
        assert_eq!(titles, vec!["Real", "End"]);
    }

    #[test]
    fn handles_longer_fences_in_outline() {
        let outline = headings("# One\n````\n```\n# Not\n````\n## Two\n");
        let titles: Vec<&str> = outline
            .iter()
            .map(|heading| heading.title.as_str())
            .collect();
        assert_eq!(titles, vec!["One", "Two"]);
    }
}
