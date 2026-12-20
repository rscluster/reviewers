// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::*;

#[test]
fn extracts_static_export_require_and_dynamic_imports() {
    let source = r#"// import "./comment";
const text = "import './string'";
const pattern = /import .* from ".\/regex"/;
import defaultExport, { thing } from "./dep";
import type { Type } from "./types";
import "./side-effect";
export { thing } from "./reexport";
export * from "../all";
export type { T } from "./type-export";
const one = require("./require");
const two = import("./dynamic");
import.meta.url;
"#;
    let imports = extract(source);
    let entries = imports
        .iter()
        .map(|import| (import.line, import.kind, import.specifier.as_str()))
        .collect::<Vec<_>>();
    assert_eq!(
        entries,
        vec![
            (4, ImportKind::Static, "./dep"),
            (5, ImportKind::Static, "./types"),
            (6, ImportKind::Static, "./side-effect"),
            (7, ImportKind::Export, "./reexport"),
            (8, ImportKind::Export, "../all"),
            (9, ImportKind::Export, "./type-export"),
            (10, ImportKind::Require, "./require"),
            (11, ImportKind::Dynamic, "./dynamic"),
        ]
    );
}

#[test]
fn ignores_member_access_and_interpolated_templates() {
    let source = r#"
obj.require("./skip");
foo.import("./skip");
const first = import(`./${name}`);
const second = import(`./ok`);
export const from = "./not-an-import";
"#;
    let imports = extract(source);
    assert_eq!(
        imports,
        vec![Import {
            line: 5,
            specifier: "./ok".to_string(),
            kind: ImportKind::Dynamic,
        }]
    );
}

#[test]
fn classifies_specifiers() {
    assert!(is_relative("./dep"));
    assert!(is_relative("../dep"));
    assert!(is_relative("."));
    assert!(is_relative(".."));
    assert!(!is_relative("react"));
    assert!(is_external("react"));
    assert!(is_external("node:fs"));
    assert!(is_external("@scope/pkg"));
    assert!(is_external("https://example.com/mod.js"));
    assert!(!is_external("/absolute/mod.js"));
    assert!(!is_external("\\absolute\\mod.js"));
    assert!(!is_external("C:/absolute/mod.js"));
    assert!(!is_external("C:\\absolute\\mod.js"));
    assert!(!is_external("./dep"));
    assert_eq!(
        resolve(
            Path::new("/project/src/main.ts"),
            "/absolute/mod.js",
            |path| path == Path::new("/absolute/mod.js"),
        ),
        Some(PathBuf::from("/absolute/mod.js"))
    );
}

#[test]
fn trailing_separator_targets_only_directory_candidates() {
    let from = Path::new("/project/src/main.ts");
    let candidates = std::cell::RefCell::new(Vec::new());
    let resolved = resolve(from, "./dir/", |path| {
        candidates
            .borrow_mut()
            .push(path.to_string_lossy().into_owned());
        false
    });
    assert!(resolved.is_none());
    let candidates = candidates.into_inner();
    assert!(candidates.len() >= 10, "{candidates:?}");
    assert!(
        candidates.iter().all(|candidate| {
            !candidate.ends_with("dir/.ts") && !candidate.ends_with("dir\\.ts")
        }),
        "{candidates:?}"
    );
}

#[test]
fn resolves_extensions_indexes_queries_and_js_to_ts() {
    let from = Path::new("/project/src/main.ts");
    let files = HashSet::from([
        PathBuf::from("/project/src/util.ts"),
        PathBuf::from("/project/src/ui.tsx"),
        PathBuf::from("/project/src/dir/index.ts"),
        PathBuf::from("/project/src/data.json"),
        PathBuf::from("/project/src/widget.ts"),
        PathBuf::from("/project/src/types.d.ts"),
    ]);
    let exists = |path: &Path| files.contains(path);
    assert_eq!(
        resolve(from, "./util", exists),
        Some(PathBuf::from("/project/src/util.ts"))
    );
    assert_eq!(
        resolve(from, "./ui", exists),
        Some(PathBuf::from("/project/src/ui.tsx"))
    );
    assert_eq!(
        resolve(from, "./dir", exists),
        Some(PathBuf::from("/project/src/dir/index.ts"))
    );
    assert_eq!(
        resolve(from, "./data.json", exists),
        Some(PathBuf::from("/project/src/data.json"))
    );
    assert_eq!(
        resolve(from, "./data.json?raw", exists),
        Some(PathBuf::from("/project/src/data.json"))
    );
    assert_eq!(
        resolve(from, "./widget.js", exists),
        Some(PathBuf::from("/project/src/widget.ts"))
    );
    assert_eq!(
        resolve(from, "./types", exists),
        Some(PathBuf::from("/project/src/types.d.ts"))
    );
    assert_eq!(resolve(from, "./missing", exists), None);
    assert_eq!(resolve(from, "react", exists), None);
}

#[test]
fn supports_javascript_and_typescript_extensions() {
    for name in [
        "main.js",
        "main.jsx",
        "main.mjs",
        "main.cjs",
        "main.ts",
        "main.tsx",
        "main.mts",
        "main.cts",
        "types.d.ts",
    ] {
        assert!(is_supported(Path::new(name)), "{name}");
    }
    assert!(!is_supported(Path::new("main.rs")));
    assert!(!is_supported(Path::new("README.md")));
    assert!(!is_supported(Path::new("script")));
}
