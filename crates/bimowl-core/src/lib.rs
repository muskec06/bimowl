// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! bimowl-core: the semantic building model and its language.
//!
//! This crate has no external dependencies (docs/DECISIONS.md, D-003).

pub mod diag;
pub mod json;
pub mod lang;
pub use bimowl_math as math;
pub mod model;
pub mod resolve;

/// Version of the bimowl workspace, shared by the CLI.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
