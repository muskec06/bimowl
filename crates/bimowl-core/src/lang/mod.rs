// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The `.bimowl` language v0 (docs/LANGUAGE.md): hand-written lexer and parser → [`ast`].
//! No parser generator (D-003). Names are not resolved here (phase-0/03).

pub mod ast;
mod lexer;
mod parser;

pub use parser::parse;
