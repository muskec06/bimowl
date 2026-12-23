// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `furnish living: sofa on south, armchair x2 beside coffee-table`: one element for every piece,
//! named after its room. Where it stands follows from the walls, so geometry works that out.

use super::Loc;
use super::elements::{B, Body};
use crate::lang::ast::{ElemKind, FurnishStmt, Name, PieceItem, PlacePat, Span};
use crate::lang::near;
use crate::model::{ElementData, Piece, PiecePlace};

impl B<'_, '_> {
    pub(super) fn furnish(&mut self, li: usize, file: usize, f: &FurnishStmt) {
        for room in &f.rooms {
            let Some(room) = self.room_name(li, file, room) else {
                continue;
            };
            for x in &f.pieces {
                self.piece(li, file, &room, x);
            }
        }
    }

    /// Full name of the space `n` means on a level; `living` also finds `flat-1.living`.
    fn room_name(&mut self, li: usize, file: usize, n: &Name) -> Option<String> {
        let spaces = self.drafts.iter();
        let spaces = spaces.filter(|d| d.level == li && d.ek == ElemKind::Space && !d.removed);
        let all: Vec<&str> = spaces.map(|d| d.name.as_str()).collect();
        if all.contains(&n.text.as_str()) {
            return Some(n.text.clone());
        }
        let end = format!(".{}", n.text);
        let hits: Vec<&str> = all.iter().copied().filter(|s| s.ends_with(&end)).collect();
        if let [one] = hits[..] {
            return Some(one.to_string());
        }
        if self.broken.contains(&li) {
            return None;
        }
        let level = &self.cx.levels[li].0.name;
        let (msg, hint) = if hits.is_empty() {
            let hint = match near(&n.text, all.iter().copied()) {
                Some(x) => format!("did you mean {x}?"),
                None if all.is_empty() => "a room is a `space` or one of `rooms`".into(),
                None => format!(
                    "rooms there include: {}",
                    all[..all.len().min(8)].join(", ")
                ),
            };
            (format!("no room \"{}\" on {level}", n.text), hint)
        } else {
            let msg = format!("\"{}\" names {} rooms on {level}", n.text, hits.len());
            (msg, format!("give the full name: {}", hits.join(", ")))
        };
        self.cx.error(at(file, n.span), "E0111", msg, Some(hint));
        None
    }

    fn piece(&mut self, li: usize, file: usize, room: &str, x: &PieceItem) {
        let loc = at(file, x.piece.span);
        let base = x.name.as_ref().unwrap_or(&x.piece).text.clone();
        let of = match &x.place {
            PlacePat::Before(n) | PlacePat::Beside(n, _) | PlacePat::Around(n) => {
                let Some(name) = self.neighbour(li, file, room, n) else {
                    return;
                };
                name
            }
            _ => String::new(),
        };
        let count = x.count.unwrap_or(1);
        for nth in 0..count {
            let of = of.clone();
            let place = match &x.place {
                PlacePat::On(side, from) => PiecePlace::On {
                    side: *side,
                    from: *from,
                },
                PlacePat::Along(side) => PiecePlace::Along { side: *side },
                PlacePat::Centre(look) => PiecePlace::Centre { look: *look },
                PlacePat::Before(_) => PiecePlace::Before { of },
                PlacePat::Beside(_, side) => PiecePlace::Beside {
                    of,
                    side: *side,
                    nth,
                },
                PlacePat::Around(_) => PiecePlace::Around { of, nth, count },
            };
            let name = match count {
                1 => format!("{room}.{base}"),
                _ => format!("{room}.{base}.{}", nth + 1),
            };
            let data = ElementData::Piece(Piece {
                piece_type: String::new(),
                room: room.to_string(),
                place,
                gap: x.gap,
            });
            self.push(
                li,
                ElemKind::Piece,
                name,
                loc,
                Some(x.piece.text.clone()),
                Vec::new(),
                Body::Ready(data),
            );
        }
    }

    /// Full name of a piece of the same room, written before.
    fn neighbour(&mut self, li: usize, file: usize, room: &str, n: &Name) -> Option<String> {
        let start = format!("{room}.");
        let here = self.drafts.iter();
        let here = here.filter(|d| d.level == li && d.ek == ElemKind::Piece && !d.removed);
        let all: Vec<&str> = here.filter_map(|d| d.name.strip_prefix(&start)).collect();
        if all.contains(&n.text.as_str()) {
            return Some(format!("{start}{}", n.text));
        }
        let hint = match all.is_empty() {
            true => "write it before the pieces that go by it".to_string(),
            false => format!("before it on this level: {}", all.join(", ")),
        };
        let msg = format!("no piece \"{}\" in {room}", n.text);
        self.cx.error(at(file, n.span), "E0142", msg, Some(hint));
        None
    }

    /// Pieces go with their room, and nothing may go by a piece that is gone.
    pub(super) fn settle_pieces(&mut self) {
        let gone = |b: &Self, i: usize, ek: ElemKind, name: &str| {
            let same = |d: &&super::elements::Draft| {
                d.level == b.drafts[i].level && d.ek == ek && d.name == name && !d.removed
            };
            b.drafts.iter().find(same).is_none()
        };
        for i in 0..self.drafts.len() {
            let Body::Ready(ElementData::Piece(x)) = &self.drafts[i].body else {
                continue;
            };
            if self.drafts[i].removed {
                continue;
            }
            let of = x.place.of().map(str::to_string);
            if gone(self, i, ElemKind::Space, &x.room.clone()) {
                self.drafts[i].removed = true;
            } else if let Some(of) = of.filter(|of| gone(self, i, ElemKind::Piece, of)) {
                let (loc, name) = (self.drafts[i].loc, self.drafts[i].name.clone());
                let level = &self.cx.levels[self.drafts[i].level].0.name;
                let msg = format!("{name} on {level} goes by {of}, which was removed");
                let hint = format!("remove {name} too, or both: remove piece {of}, {name}");
                self.cx.error(loc, "E0142", msg, Some(hint));
            }
        }
    }
}

fn at(file: usize, span: Span) -> Loc {
    Loc { file, span }
}

/// What a piece can be, for a hint.
pub(super) fn known(own: Vec<&String>) -> String {
    let words = crate::model::PIECES.map(|x| x.0).join(", ");
    match own.is_empty() {
        true => format!("built in: {words}"),
        false => {
            let own: Vec<&str> = own.into_iter().map(String::as_str).collect();
            format!("own: {}; built in: {words}", own.join(", "))
        }
    }
}
