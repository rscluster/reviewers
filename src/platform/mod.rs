// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

//! Host path conventions used by import specifier resolution.

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
use windows as imp;

#[cfg(not(target_os = "windows"))]
mod unix;
#[cfg(not(target_os = "windows"))]
use unix as imp;

/// Whether `path` ends with a directory separator for the host platform.
pub(crate) fn ends_with_separator(path: &str) -> bool {
    imp::ends_with_separator(path)
}
