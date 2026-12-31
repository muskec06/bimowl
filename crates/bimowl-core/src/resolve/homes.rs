// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `home flat-1, flat-3 type A joins L04..L05`: which rooms are one home, and what it is called.

use super::elements::B;
use super::{Ctx, FileStmt, Loc};
use crate::lang::ast::{Name, StmtKind};
use crate::model::project::{HomeLine, ShareBy, UnitLine};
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

    /// `unit` lines with their level ranges written out.
    pub(super) fn units(&mut self, stmts: &[FileStmt]) -> Vec<UnitLine> {
        let mut out = Vec::new();
        for s in stmts {
            let StmtKind::Unit {
                names,
                levels,
                with,
            } = &s.kind
            else {
                continue;
            };
            let levels = self.level_items(s.file, levels).into_iter();
            let text = |v: &[Name]| v.iter().map(|n| n.text.clone()).collect();
            out.push(UnitLine {
                names: text(names),
                levels: levels.map(|i| self.cx.levels[i].0.name.clone()).collect(),
                with: text(with),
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

    /// `shares 1000 by gross`, once.
    pub(super) fn shares(&mut self, stmts: &[FileStmt]) -> Option<(u32, ShareBy)> {
        let mut out = None;
        for s in stmts {
            if let StmtKind::Shares { of, by } = &s.kind {
                if out.is_some() {
                    let loc = Loc {
                        file: s.file,
                        span: s.span,
                    };
                    let hint = Some("write one line".to_string());
                    self.error(loc, "E0102", "second `shares` line", hint);
                }
                out = out.or(Some((*of, *by)));
            }
        }
        out
    }

    /// Every name of a `unit` line has a room; what goes with a unit goes with one, and once.
    pub(super) fn check_units(
        &mut self,
        stmts: &[FileStmt],
        elements: &[Element],
        (units, homes): (&[UnitLine], &[HomeLine]),
    ) {
        let lines = stmts.iter().filter_map(|s| match &s.kind {
            StmtKind::Unit { names, with, .. } => Some((s, names, with)),
            _ => None,
        });
        let mut said: Vec<&str> = Vec::new();
        for ((s, names, with), u) in lines.zip(units) {
            let at = |n: &Name| Loc {
                file: s.file,
                span: n.span,
            };
            let mut levels: Vec<&str> = Vec::new();
            for n in names {
                let one = HomeLine {
                    names: vec![n.text.clone()],
                    ..HomeLine::default()
                };
                let here = |e: &&Element| {
                    e.kind() == Kind::Space
                        && one.names(&e.name)
                        && (u.levels.is_empty() || u.levels.contains(&e.level))
                };
                let mut rooms = elements.iter().filter(here).peekable();
                if rooms.peek().is_none() {
                    let msg = format!("no room is called {n} or {n}.<something> there");
                    let hint = "a unit is named by its rooms: space shop within … as shop-1";
                    self.error(at(n), "E0111", msg, Some(hint.into()));
                }
                levels.extend(rooms.map(|e| e.level.as_str()));
            }
            levels.sort_unstable();
            levels.dedup();
            for n in with {
                let room = |e: &&Element| e.kind() == Kind::Space && e.name == n.text;
                match elements.iter().filter(room).count() {
                    0 => {
                        let msg = format!("no room is called {n}");
                        let hint = "space store within … as store-1";
                        self.error(at(n), "E0111", msg, Some(hint.into()));
                    }
                    1 => {}
                    k => {
                        let msg = format!("{k} rooms are called {n}");
                        let hint = "give what goes with a unit a name of its own";
                        self.error(at(n), "E0102", msg, Some(hint.into()));
                    }
                }
                if said.contains(&n.text.as_str()) {
                    let msg = format!("{n} goes with two units");
                    self.error(at(n), "E0102", msg, Some("write it once".into()));
                }
                said.push(&n.text);
            }
            // a home on two levels is one
            let joined = |h: &HomeLine| {
                let over = |l: &&str| h.joins.iter().any(|j| j == l);
                names.first().is_some_and(|n| h.names(&n.text)) && levels.iter().all(over)
            };
            let many = names.len() > 1 || levels.len() > 1 && !homes.iter().any(joined);
            if let (true, Some(n)) = (many, with.first()) {
                let msg = format!("{n} goes with one unit, this line has more");
                let hint = "one name, on one level: unit flat-1 on L01 with store-1";
                self.error(at(n), "E0102", msg, Some(hint.into()));
            }
        }
    }
}
