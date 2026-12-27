// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! One room, asked again and again: would these pieces do here? The same checks as `usable`, for
//! whoever looks for a place.

use super::{Hole, Level, Stands, Tell, fronts, level, ring, stands, swings, ways};
use bimowl_core::model::{Element, ElementData, Kind, Mm, Piece, PieceType, Point2, Project};
use bimowl_geom::furniture::{self, Frame};
use bimowl_geom::{Geometry, Item};
use std::collections::HashSet;

/// A door, a window or a way through a wall of the room.
#[derive(Debug, Clone)]
pub struct Gap {
    /// Its outline, as deep as the wall.
    pub ring: Vec<Point2>,
    /// Over the floor of the level.
    pub bottom: Mm,
    pub top: Mm,
    /// One walks through it.
    pub way: bool,
}

pub struct Trial {
    /// The level of the room, without any furniture.
    p: Project,
    g: Geometry,
    bare: usize,
    room: usize,
    floor: Vec<Point2>,
    on: Level,
    /// What is wrong with the room as it is built; no furniture changes that.
    known: HashSet<(usize, &'static str)>,
}

impl Trial {
    /// `room` is the number of a space with a floor.
    pub fn new(p: &Project, g: &Geometry, room: usize) -> Trial {
        let name = p.elements[room].level.clone();
        let mut small = p.clone();
        small.elements.clear();
        let mut items = Vec::new();
        let mut at = 0;
        for (i, e) in p.elements.iter().enumerate() {
            if e.level == name && e.kind() != Kind::Piece {
                if i == room {
                    at = items.len();
                }
                small.elements.push(e.clone());
                items.push(g.items[i].clone());
            }
        }
        let g = Geometry {
            items,
            passes: Vec::new(),
            site: Vec::new(),
        };
        let z = small.level(&name).map_or(0.0, |l| l.elevation);
        let on = level(&small, &g, &name, z, Vec::new());
        let mut t = Trial {
            bare: small.elements.len(),
            room: at,
            floor: ring(&g.items[at].solids[0]),
            p: small,
            g,
            on,
            known: HashSet::new(),
        };
        // with a rug, so that it counts as furnished
        let rug = Piece {
            piece_type: "rug".into(),
            room: t.p.elements[at].name.clone(),
            place: bimowl_core::model::PiecePlace::Centre {
                look: bimowl_core::model::Look::South,
            },
            gap: None,
        };
        let _ = t.put(&[("a rug".to_string(), rug)]);
        t.known = t.faults(false).into_iter().collect();
        t.known.extend(t.faults(true));
        // doors that meet each other, also where the rug itself is too large for the room
        let known = &mut t.known;
        let mut warn = |i: usize, code: &'static str, _: String, _: &str| {
            known.insert((i, code));
        };
        swings(&t.p, &t.g, &t.on, &mut warn);
        // the rug's own faults are not the room's
        t.known.retain(|f| f.0 < t.bare);
        t
    }

    /// The room between its walls.
    pub fn clear(&self) -> Vec<Point2> {
        furniture::clear(
            &self.p,
            &self.g.items[..self.bare],
            &self.g.items[self.room],
        )
    }

    pub fn declare(&mut self, name: &str, t: PieceType) {
        self.p.types.pieces.insert(name.to_string(), t);
    }

    pub fn piece_type(&self, name: &str) -> Option<PieceType> {
        self.p.types.piece(name)
    }

    /// Everything one can see or walk through on the level.
    pub fn gaps(&self) -> Vec<Gap> {
        let one = |h: &Hole| {
            let s = &self.g.items[h.of].solids[0];
            Gap {
                ring: h.ring.clone(),
                bottom: s.z0 - self.on.z,
                top: s.z1 - self.on.z,
                way: h.way,
            }
        };
        self.on.holes.iter().map(one).collect()
    }

    /// Puts pieces, and only these, into the room and says where they stand; `None` if one of
    /// them has no place.
    pub fn put(&mut self, pieces: &[(String, Piece)]) -> Option<Vec<(Frame, PieceType)>> {
        self.p.elements.truncate(self.bare);
        self.g.items.truncate(self.bare);
        self.on.pieces.clear();
        let level = self.p.elements[self.room].level.clone();
        for (name, x) in pieces {
            self.p.elements.push(Element {
                level: level.clone(),
                name: name.clone(),
                data: ElementData::Piece(x.clone()),
                arcs: Vec::new(),
            });
        }
        let mut out = Vec::new();
        for (at, f) in furniture::frames(&self.p, &self.g.items) {
            let (Ok(frame), ElementData::Piece(x)) = (f, &self.p.elements[at].data) else {
                continue;
            };
            let Some(t) = self.p.types.piece(&x.piece_type) else {
                continue;
            };
            self.on.pieces.push(Stands {
                at,
                shape: t.shape,
                ring: furniture::outline(t.shape, &frame, 0.0),
                frame,
            });
            let id = self.p.elements[at].id();
            let mut item = Item::empty(id, Kind::Piece);
            item.solids = vec![furniture::body(&t, &frame, self.on.z, Mm::MAX)];
            self.g.items.push(item);
            out.push((frame, t));
        }
        (out.len() == pieces.len()).then_some(out)
    }

    /// Whether what was put last does: nothing stands in something, no door hits it, and it can
    /// be used; `ways`: one also gets everywhere.
    pub fn sound(&self, ways: bool) -> bool {
        self.faults(ways).iter().all(|f| self.known.contains(f))
    }

    fn faults(&self, ways_too: bool) -> Vec<(usize, &'static str)> {
        let mut out = Vec::new();
        let mut warn = |i: usize, code: &'static str, _: String, _: &str| out.push((i, code));
        let wrong = stands(&self.p, &self.g, &self.on, &mut warn);
        if wrong.is_empty() {
            swings(&self.p, &self.g, &self.on, &mut warn);
            fronts(&self.p, &self.on, &wrong, &mut warn);
        }
        if ways_too && out.iter().all(|f| self.known.contains(f)) {
            let mut lost = Vec::new();
            let tell = Tell::Lost(&mut lost);
            ways(
                &self.p,
                &self.on,
                self.room,
                &self.floor,
                true,
                tell,
                &mut super::Good::new(),
            );
            out.extend(lost.into_iter().map(|i| (i, "W0543")));
        }
        out
    }
}
