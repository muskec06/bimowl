// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Which homes are free, held or sold: a small text file of the owner beside the model
//! (docs/LANGUAGE.md, Homes). `L01/flat-1 sold`, a home a line, `*` for any text; the last line
//! that fits counts, and a home without one is free.

use crate::Home;
use bimowl_core::diag::Diagnostic;

/// The name of the file beside the model.
pub const FILE: &str = "homes.state";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum State {
    #[default]
    Free,
    Held,
    Sold,
}

impl State {
    pub const ALL: [(State, &str); 3] = [
        (State::Free, "free"),
        (State::Held, "held"),
        (State::Sold, "sold"),
    ];

    pub fn name(self) -> &'static str {
        State::ALL[self as usize].1
    }
}

/// What a file says.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct States {
    /// In the order of the homes.
    pub all: Vec<State>,
    /// `as of 2026-12-25`, as it stands.
    pub date: Option<String>,
}

fn fits(pat: &str, s: &str) -> bool {
    let Some((head, rest)) = pat.split_once('*') else {
        return pat == s;
    };
    s.strip_prefix(head).is_some_and(|tail| {
        let mut ends = (0..=tail.len()).filter(|i| tail.is_char_boundary(*i));
        ends.any(|i| fits(rest, &tail[i..]))
    })
}

/// Reads the file; `name` is what messages call it.
pub fn states(name: &str, text: &str, homes: &[Home]) -> (States, Vec<Diagnostic>) {
    let mut out = States {
        all: vec![State::Free; homes.len()],
        date: None,
    };
    let mut diags = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let n = n as u32 + 1;
        let said = line.split('#').next().unwrap_or("").trim();
        if said.is_empty() {
            continue;
        }
        if let Some(date) = said.strip_prefix("as of ") {
            out.date = Some(date.trim().to_string());
            continue;
        }
        let words: Vec<&str> = said.split_whitespace().collect();
        let state = |w: &str| State::ALL.iter().find(|s| s.1 == w).map(|s| s.0);
        let (pat, state) = match words[..] {
            [pat, w] if state(w).is_some() => (pat, state(w).unwrap_or_default()),
            _ => {
                let msg = format!("cannot read \"{said}\"");
                let d = Diagnostic::error(name, n, 1, "E0210", msg);
                diags.push(d.with_hint("L01/flat-1 free|held|sold, or: as of 2026-12-25"));
                continue;
            }
        };
        let mut any = false;
        for (h, s) in homes.iter().zip(&mut out.all) {
            let on = |l: &String| fits(pat, &format!("{l}/{}", h.name));
            if fits(pat, &h.name) || fits(pat, &h.id()) || h.levels.iter().any(on) {
                *s = state;
                any = true;
            }
        }
        if !any {
            let msg = format!("no home {pat}");
            let d = Diagnostic::warning(name, n, 1, "W0206", msg);
            diags.push(d.with_hint("bimowl homes --json lists their ids"));
        }
    }
    (out, diags)
}
