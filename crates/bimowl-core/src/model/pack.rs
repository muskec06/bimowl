// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Packs of limits: `rule` lines of a country, written in the language itself (assets/rules).

use crate::lang::ast::StmtKind;
use std::sync::OnceLock;

pub struct Pack {
    pub name: &'static str,
    /// The file as it is: its comments say what the lines are and what they are not.
    pub text: &'static str,
}

pub const PACKS: [Pack; 2] = [
    Pack {
        name: "tr",
        text: include_str!("../../../../assets/rules/tr.bimowl"),
    },
    Pack {
        name: "de",
        text: include_str!("../../../../assets/rules/de.bimowl"),
    },
];

impl Pack {
    /// Its `rule` lines, in the order of the file.
    pub fn rules(&self) -> &'static [StmtKind] {
        static ALL: OnceLock<Vec<Vec<StmtKind>>> = OnceLock::new();
        let all = ALL.get_or_init(|| {
            let read = |p: &Pack| crate::lang::parse(p.name, p.text).0.stmts;
            let kinds = |p: &Pack| read(p).into_iter().map(|s| s.kind).collect();
            PACKS.iter().map(kinds).collect()
        });
        let at = PACKS.iter().position(|p| p.name == self.name);
        at.map_or(&[], |i| &all[i])
    }
}
