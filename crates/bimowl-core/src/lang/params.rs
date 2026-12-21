// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Parameters: the `let` lines of a project, worked out before its statements are parsed, so
//! that a name or an expression can stand wherever the language takes a number (D-052).

use super::ast::Span;
use super::lexer::{Tok, Token, lex};
use super::parser::{Cursor, near};
use crate::diag::Diagnostic;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

struct Def {
    file: String,
    span: Span,
    value: Option<f64>,
}

/// Values by name. A name whose definition is wrong has no value: the error is reported at
/// its `let` line, not where the name is used.
#[derive(Default)]
pub struct Params {
    defs: BTreeMap<String, Def>,
    used: RefCell<BTreeSet<String>>,
}

/// A `let` line before evaluation.
struct Raw {
    file: String,
    span: Span,
    tokens: Vec<Token>,
}

impl Params {
    /// Reads the `let` lines of all files `(name, source)`; those of the chosen `option`
    /// replace them, and `sets` replace both.
    pub fn read(
        files: &[(String, String)],
        sets: &[(String, f64)],
        option: Option<&str>,
        entry: &str,
    ) -> (Params, Vec<Diagnostic>) {
        let mut diags = Vec::new();
        let mut raw: BTreeMap<String, Raw> = BTreeMap::new();
        // `let` lines of the chosen option
        let mut chosen: Vec<(String, Raw)> = Vec::new();
        for (file, src) in files {
            let mut inside: Option<String> = None;
            for line in lex(src).into_iter().flatten() {
                if line.indent == 0 {
                    inside = match line.tokens.as_slice() {
                        [
                            Token {
                                tok: Tok::Ident(o), ..
                            },
                            Token {
                                tok: Tok::Ident(n), ..
                            },
                            ..,
                        ] if o == "option" => Some(n.clone()),
                        _ => None,
                    };
                }
                let [
                    Token {
                        tok: Tok::Ident(kw),
                        ..
                    },
                    Token {
                        tok: Tok::Ident(name),
                        span,
                        ..
                    },
                    ..,
                ] = line.tokens.as_slice()
                else {
                    continue;
                };
                if kw != "let" {
                    continue;
                }
                if line.indent > 0 {
                    if inside.is_some() && inside.as_deref() == option {
                        let r = Raw {
                            file: file.clone(),
                            span: *span,
                            tokens: line.tokens.get(3..).unwrap_or_default().to_vec(),
                        };
                        chosen.push((name.clone(), r));
                    }
                    continue;
                }
                if let Some(first) = raw.get(name) {
                    let msg = format!(
                        "`{name}` is already defined at {}:{}",
                        first.file, first.span.line
                    );
                    diags.push(
                        Diagnostic::error(file, span.line, span.col, "E0023", msg)
                            .with_hint("give it another name, or change the first one"),
                    );
                    continue;
                }
                raw.insert(
                    name.clone(),
                    Raw {
                        file: file.clone(),
                        span: *span,
                        tokens: line.tokens.get(3..).unwrap_or_default().to_vec(),
                    },
                );
            }
        }
        let mut p = Params::default();
        for (name, r) in chosen {
            if let Some(own) = raw.get_mut(&name) {
                *own = r;
                continue;
            }
            let msg = format!("the option sets `{name}`, but the model has no `let {name}`");
            let d = Diagnostic::error(&r.file, r.span.line, r.span.col, "E0027", msg);
            diags.push(match near(&name, raw.keys().map(String::as_str)) {
                Some(n) => d.with_hint(format!("did you mean {n}?")),
                None => d.with_hint("define it at the start of a line, outside the option"),
            });
        }
        for (name, value) in sets {
            let Some(r) = raw.remove(name) else {
                let known: Vec<&str> = raw.keys().map(String::as_str).collect();
                let d = Diagnostic::error(
                    entry,
                    1,
                    1,
                    "E0027",
                    format!("--set {name}: the model has no `let {name}`"),
                );
                diags.push(match near(name, known.iter().copied()) {
                    Some(n) => d.with_hint(format!("did you mean {n}?")),
                    None if known.is_empty() => d.with_hint("add a line such as: let bay = 7500"),
                    None => d.with_hint(format!("it has: {}", known.join(", "))),
                });
                continue;
            };
            p.define(name, &r, Some(*value));
        }
        // definitions may come in any order: work out those whose names are all known
        loop {
            let ready = raw.iter().find(|(_, r)| {
                names(&r.tokens).all(|n| p.defs.contains_key(n) || !raw.contains_key(n))
            });
            let Some(name) = ready.map(|(n, _)| n.clone()) else {
                break;
            };
            if let Some(r) = raw.remove(&name) {
                // a wrong expression is reported when its line is parsed
                let value = Cursor::on(&r.tokens, r.span, &p).whole_expr().ok();
                p.define(
                    &name,
                    &r,
                    value.filter(|_| p.sound(&r.tokens) && allowed(&name)),
                );
            }
        }
        // what is left needs itself, or something that does
        for (name, r) in &raw {
            let others: Vec<&str> = names(&r.tokens).filter(|n| raw.contains_key(*n)).collect();
            let msg = format!("`{name}` depends on itself through {}", others.join(", "));
            diags.push(Diagnostic::error(
                &r.file,
                r.span.line,
                r.span.col,
                "E0025",
                msg,
            ));
        }
        for (name, r) in std::mem::take(&mut raw) {
            p.define(&name, &r, None);
        }
        (p, diags)
    }

    fn define(&mut self, name: &str, r: &Raw, value: Option<f64>) {
        self.defs.insert(
            name.to_string(),
            Def {
                file: r.file.clone(),
                span: r.span,
                value,
            },
        );
    }

    /// Whether every name in `tokens` that is defined has a value.
    fn sound(&self, tokens: &[Token]) -> bool {
        names(tokens).all(|n| self.defs.get(n).is_none_or(|d| d.value.is_some()))
    }

    /// The value of `name` (1 if its definition is wrong), or `None` if there is none.
    pub(super) fn get(&self, name: &str) -> Option<f64> {
        let d = self.defs.get(name)?;
        self.used.borrow_mut().insert(name.to_string());
        Some(d.value.unwrap_or(1.0))
    }

    pub(super) fn names(&self) -> impl Iterator<Item = &str> {
        self.defs.keys().map(String::as_str)
    }

    /// Whether every parameter has the same value in both.
    pub(crate) fn same(&self, other: &Params) -> bool {
        let of = |p: &Params| -> Vec<(String, Option<f64>)> {
            p.defs.iter().map(|(n, d)| (n.clone(), d.value)).collect()
        };
        of(self) == of(other)
    }

    /// Warnings for `let` lines nothing uses; call it when every file is parsed.
    pub fn unused(&self) -> Vec<Diagnostic> {
        let used = self.used.borrow();
        self.defs
            .iter()
            .filter(|(n, d)| d.value.is_some() && !used.contains(*n))
            .map(|(n, d)| {
                let msg = format!("`{n}` is not used");
                Diagnostic::warning(&d.file, d.span.line, d.span.col, "W0002", msg)
                    .with_hint("use it where a number goes, or remove the line")
            })
            .collect()
    }
}

/// Whether `name` can name a parameter: `-` would read as minus, `x` as the sign in sizes.
pub(super) fn allowed(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name != "x"
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn names(tokens: &[Token]) -> impl Iterator<Item = &str> {
    tokens.iter().filter_map(|t| match &t.tok {
        Tok::Ident(n) => Some(n.as_str()),
        _ => None,
    })
}
