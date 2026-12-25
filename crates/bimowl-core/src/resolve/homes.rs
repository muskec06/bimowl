// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `home flat-1, flat-3 type A joins L04..L05`: which rooms are one home, and what it is called.

use super::elements::B;
use super::{Ctx, FileStmt, Loc};
use crate::lang::ast::StmtKind;
use crate::model::project::HomeLine;
use crate::model::{Element, Kind};

impl B<'_, '_> {
    /// `home` lines with their level ranges written out.
    pub(super) fn homes(&mut self, stmts: &[FileStmt]) -> Vec<HomeLine> {
        let mut out = Vec::new();
        for s in stmts {
            let StmtKind::Home {
                names, kind, joins, ..
            } = &s.kind
            else {
                continue;
            };
            let joins = self.level_items(s.file, joins).into_iter();
            out.push(HomeLine {
                names: names.iter().map(|n| n.text.clone()).collect(),
                kind: kind.as_ref().map(|k| k.text.clone()),
                joins: joins.map(|i| self.cx.levels[i].0.name.clone()).collect(),
            });
        }
        out
    }
}

impl Ctx<'_> {
    /// Every name of a `home` line has a room and stands in one line only.
    pub(super) fn check_homes(&mut self, stmts: &[FileStmt], elements: &[Element]) {
        let mut said: Vec<&str> = Vec::new();
        for s in stmts {
            let StmtKind::Home { names, .. } = &s.kind else {
                continue;
            };
            for n in names {
                let loc = Loc {
                    file: s.file,
                    span: n.span,
                };
                let one = HomeLine {
                    names: vec![n.text.clone()],
                    ..HomeLine::default()
                };
                let room = |e: &Element| e.kind() == Kind::Space && one.names(&e.name);
                if !elements.iter().any(room) {
                    let msg = format!("no room is called {n} or {n}.<something>");
                    let hint =
                        "a home is named by its rooms: space living within … as flat-1.living";
                    self.error(loc, "E0111", msg, Some(hint.into()));
                }
                if said.contains(&n.text.as_str()) {
                    let msg = format!("home {n} given twice");
                    self.error(loc, "E0102", msg, Some("write one line".into()));
                }
                said.push(&n.text);
            }
        }
    }
}
