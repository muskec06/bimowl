// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The `.bimowl` language v0 (docs/LANGUAGE.md): hand-written lexer and parser → [`ast`].
//! No parser generator (D-003). Names are not resolved here (phase-0/03).

pub mod ast;
mod lexer;
mod params;
mod parser;

pub use params::Params;
pub(crate) use parser::near;
pub use parser::{parse, parse_with};

/// A plain number with an optional unit, as in the language: `7500`, `7.5m`, `25cm`.
pub fn number(text: &str) -> Option<f64> {
    let line = lexer::lex(text).into_iter().next()?.ok()?;
    match line.tokens.as_slice() {
        [t] => match t.tok {
            lexer::Tok::Num(v, _) => Some(v),
            _ => None,
        },
        _ => None,
    }
}

/// Paths a source imports, as written.
pub fn imports(src: &str) -> Vec<String> {
    let path = |l: &lexer::Line| match l.tokens.as_slice() {
        [a, b] if a.tok == lexer::Tok::Ident("import".into()) => match &b.tok {
            lexer::Tok::Str(s) => Some(s.clone()),
            _ => None,
        },
        _ => None,
    };
    lexer::lex(src).iter().flatten().filter_map(path).collect()
}
