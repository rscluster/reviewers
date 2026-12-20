// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

//! Document health checks specialized in detecting internal flaws in documents
//! and doc formats.
//!
//! The crate performs no IO: callers read the text and pass it to [`validate`].
#![forbid(unsafe_code)]

pub mod changelog;
pub mod counts;
pub mod editorconfig;
pub mod formats;
pub mod hygiene;
pub mod imports;
mod platform;
pub mod semver;

pub use counts::{CommentSyntax, Counts, count};
pub use formats::{
    Diagnostic, DocFormat, InstanceError, detect_format, parse_format, validate,
    validate_diagnostics, validate_instance,
};
pub use imports::{Import, ImportKind};
pub use semver::Version;
