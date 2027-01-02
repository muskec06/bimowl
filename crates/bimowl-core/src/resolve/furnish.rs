// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `furnish living: sofa on south, armchair x2 beside coffee-table`: one element for every piece,
//! named after its room. Where it stands follows from the walls, so geometry works that out.

use super::Loc;
use super::elements::{B, Body};
use crate::lang::ast::{ElemKind, FurnishStmt, Name, PieceItem, PlacePat, Span};
use crate::lang::near;
use crate::model::{ElementData, PIECES, Piece, PiecePlace, part, usual};
use std::collections::HashMap;

impl PlacePat {
    /// The piece it goes by.
    fn of(&self) -> Option<&Name> {
        match self {
            PlacePat::Before(n)
            | PlacePat::Beside(n, _)
            | PlacePat::Around(n)
            | PlacePat::Across(n)
            | PlacePat::Over(n) => Some(n),
            PlacePat::On(..)
            | PlacePat::Along(_)
            | PlacePat::Centre(_)
            | PlacePat::Spread(..)
            | PlacePat::Under(_) => None,
        }
    }

    fn of_mut(&mut self) -> Option<&mut Name> {
        match self {
            PlacePat::Before(n)
            | PlacePat::Beside(n, _)
            | PlacePat::Around(n)
            | PlacePat::Across(n)
            | PlacePat::Over(n) => Some(n),
            _ => None,
        }
    }
}

/// Names of several written at once, `desk.1`, `desk.2`, in their order; none if one has the name itself.
fn several<'a>(name: &str, there: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut all: Vec<u32> = Vec::new();
    for x in there {
        if x == name {
            return Vec::new();
        }
        let end = x.strip_prefix(name).and_then(|s| s.strip_prefix('.'));
        all.extend(end.and_then(|s| s.parse::<u32>().ok()));
    }
    all.sort_unstable();
    all.iter().map(|k| format!("{name}.{k}")).collect()
}

impl PieceItem {
    /// The pieces that items written one after the other put into a room.
    pub fn all<'a>(room: &str, items: impl Iterator<Item = &'a PieceItem>) -> Vec<(String, Piece)> {
        let mut out: Vec<(String, Piece)> = Vec::new();
        let start = format!("{room}.");
        for x in items {
            let new = x.after(room, out.iter().filter_map(|o| o.0.strip_prefix(&start)));
            out.extend(new);
        }
        out
    }

    /// The same of one item, where the pieces `there` stand. What goes by several goes by each of them:
    /// `chair before desk` after `desk x8 spread`.
    fn after<'a>(&self, room: &str, there: impl Iterator<Item = &'a str>) -> Vec<(String, Piece)> {
        let each = (self.place.of()).map_or(Vec::new(), |n| several(&n.text, there));
        if each.is_empty() {
            return self.pieces(room);
        }
        let base = &self.name.as_ref().unwrap_or(&self.piece).text;
        let mut out = Vec::new();
        for of in each {
            let mut one = self.clone();
            if let Some(n) = one.place.of_mut() {
                n.text = of;
            }
            for (_, piece) in one.pieces(room) {
                out.push((format!("{room}.{base}.{}", out.len() + 1), piece));
            }
        }
        out
    }

    /// The pieces it puts into a room, with their names.
    fn pieces(&self, room: &str) -> Vec<(String, Piece)> {
        let base = &self.name.as_ref().unwrap_or(&self.piece).text;
        let count = self.count.unwrap_or(1);
        let one = |nth: u32| {
            let full = |n: &Name| format!("{room}.{}", n.text);
            let place = match &self.place {
                PlacePat::On(side, from) => PiecePlace::On {
                    side: *side,
                    from: *from,
                },
                PlacePat::Along(side) => PiecePlace::Along { side: *side },
                PlacePat::Centre(look) => PiecePlace::Centre { look: *look },
                PlacePat::Before(n) => PiecePlace::Before { of: full(n) },
                PlacePat::Over(n) => PiecePlace::Over { of: full(n) },
                PlacePat::Under(n) => PiecePlace::Under {
                    window: n.text.clone(),
                },
                PlacePat::Beside(n, side) => PiecePlace::Beside {
                    of: full(n),
                    side: *side,
                    nth,
                },
                PlacePat::Around(n) => PiecePlace::Around {
                    of: full(n),
                    nth,
                    count,
                },
                PlacePat::Across(n) => PiecePlace::Across {
                    of: full(n),
                    nth,
                    count,
                },
                PlacePat::Spread(by, look) => PiecePlace::Spread {
                    nth,
                    count,
                    by: *by,
                    look: *look,
                },
            };
            let name = match count {
                1 => format!("{room}.{base}"),
                _ => format!("{room}.{base}.{}", nth + 1),
            };
            let piece = Piece {
                piece_type: self.piece.text.clone(),
                room: room.to_string(),
                place,
                gap: self.gap,
            };
            (name, piece)
        };
        (0..count).map(one).collect()
    }
}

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
        let all = spaces.map(|d| d.name.as_str());
        if all.clone().rev().any(|x| x == n.text) {
            return Some(n.text.clone());
        }
        let all: Vec<&str> = all.collect();
        let end = format!(".{}", n.text);
        let hits: Vec<&str> = all.iter().copied().filter(|s| s.ends_with(&end)).collect();
        if let [one] = hits[..] {
            return Some(one.to_string());
        }
        // the only room of that use, which has a name of its own or that of its corners
        let hits = match hits.is_empty() {
            true => {
                let here = self.drafts.iter().filter(|d| d.level == li && !d.removed);
                let here = here.filter(|d| d.uses(&n.text)).map(|d| d.name.as_str());
                here.collect()
            }
            false => hits,
        };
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
        if let Some(n) = x.place.of()
            && !self.neighbour(li, file, room, n)
        {
            return;
        }
        let word = x.piece.text.as_str();
        let own = self.cx.types.pieces.contains_key(word);
        let word = if own { word } else { usual("piece", word) };
        let start = format!("{room}.");
        let here = self.drafts.iter();
        let here = here.filter(|d| d.level == li && d.ek == ElemKind::Piece && !d.removed);
        let all = x.after(room, here.filter_map(|d| d.name.strip_prefix(&start)));
        for (name, piece) in all {
            self.push(
                li,
                ElemKind::Piece,
                name,
                loc,
                Some(word.to_string()),
                Vec::new(),
                Body::Ready(ElementData::Piece(piece)),
            );
        }
    }

    /// Whether a piece of the same room has that name, written before.
    fn neighbour(&mut self, li: usize, file: usize, room: &str, n: &Name) -> bool {
        let start = format!("{room}.");
        let here = self.drafts.iter();
        let here = here.filter(|d| d.level == li && d.ek == ElemKind::Piece && !d.removed);
        let here = here.filter_map(|d| d.name.strip_prefix(&start));
        // mostly one of the last lines
        if here.clone().rev().any(|x| x == n.text) {
            return true;
        }
        if !several(&n.text, here.clone()).is_empty() {
            return true;
        }
        let all: Vec<&str> = here.collect();
        let hint = match all.is_empty() {
            true => "write it before the pieces that go by it".to_string(),
            false => format!("before it on this level: {}", all.join(", ")),
        };
        let msg = format!("no piece \"{}\" in {room}", n.text);
        self.cx.error(at(file, n.span), "E0142", msg, Some(hint));
        false
    }

    /// Pieces go with their room, and nothing may go by a piece that is gone.
    pub(super) fn settle_pieces(&mut self) {
        // what is still there: level, whether it is a piece, name
        let mut there: HashMap<(usize, bool, String), usize> = HashMap::new();
        for d in self.drafts.iter().filter(|d| !d.removed) {
            if matches!(d.ek, ElemKind::Space | ElemKind::Piece) {
                let key = (d.level, d.ek == ElemKind::Piece, d.name.clone());
                *there.entry(key).or_default() += 1;
            }
        }
        let mut windows: Vec<(usize, String)> = (self.drafts.iter())
            .filter(|d| !d.removed && d.ek == ElemKind::Window)
            .map(|d| (d.level, d.name.clone()))
            .collect();
        // those of a dormer light the storey under its roof
        for d in self.drafts.iter().filter(|d| !d.removed) {
            if let (Body::Dormer(_, w), Some(under)) = (&d.body, d.level.checked_sub(1)) {
                let names = w.axes.iter();
                windows.extend(names.map(|n| (under, format!("{}-{}.window", d.name, n.text))));
            }
        }
        for i in 0..self.drafts.len() {
            let Body::Ready(ElementData::Piece(x)) = &self.drafts[i].body else {
                continue;
            };
            if self.drafts[i].removed {
                continue;
            }
            let li = self.drafts[i].level;
            let gone = |piece: bool, name: &str| {
                there.get(&(li, piece, name.to_string())).copied() < Some(1)
            };
            if let PiecePlace::Under { window } = &x.place
                && !gone(false, &x.room)
                && !windows.iter().any(|w| w.0 == li && w.1 == *window)
                && !self.broken.contains(&li)
            {
                let here = windows.iter().filter(|w| w.0 == li);
                let here: Vec<&str> = here.map(|w| w.1.as_str()).collect();
                let level = &self.cx.levels[li].0.name;
                let hint = match here.is_empty() {
                    true => "it has no windows; by a wall: radiator on south".to_string(),
                    false => {
                        let more = if here.len() > 8 { ", …" } else { "" };
                        format!(
                            "windows there: {}{more}",
                            here[..here.len().min(8)].join(", ")
                        )
                    }
                };
                let msg = format!("no window \"{window}\" on {level}");
                self.cx.error(self.drafts[i].loc, "E0142", msg, Some(hint));
                continue;
            }
            let of = x.place.of().map(str::to_string);
            if gone(false, &x.room) {
                let level = &self.cx.levels[li].0.name;
                let id = format!("{level}/{}", self.drafts[i].name);
                self.cx.along.push(id);
                self.drafts[i].removed = true;
                let key = (li, true, self.drafts[i].name.clone());
                there.entry(key).and_modify(|n| *n -= 1);
            } else if let Some(of) = of.filter(|of| gone(true, of)) {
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

/// What to write in place of a word for a piece nobody knows, for a hint.
pub(super) fn known(word: &str, own: &[&String]) -> String {
    if let Some(p) = part(word) {
        return format!("{word} {p}");
    }
    let own = own.iter().map(|x| x.as_str());
    let built = PIECES.map(|x| x.0);
    if let Some(x) = near(word, own.clone().chain(built)) {
        return format!("did you mean {x}?");
    }
    // `kitchen-island`, `bunk-bed`: the word that is in it
    let parts: Vec<&str> = word.split('-').collect();
    let part = built.into_iter().rev().find(|b| parts.contains(b));
    if let Some(x) = part {
        return format!(
            "nearest is {x}; a size of your own: type piece {} shape {x} size 1200x600",
            word.to_uppercase()
        );
    }
    let words = built.join(", ");
    let own: Vec<&str> = own.collect();
    match own.is_empty() {
        true => format!("built in: {words}"),
        false => format!("own: {}; built in: {words}", own.join(", ")),
    }
}
