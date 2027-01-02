// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! One room, asked again and again: would these pieces do here? The same checks as `usable`, for
//! whoever looks for a place.

use super::{
    Hole, Level, SKIN, Stands, Tell, flat, fronts, heights, level, overlap, ring, slope, stands,
    swings, ways,
};
use bimowl_core::model::{
    Element, ElementData, Kind, Mm, Piece, PiecePlace, PieceType, Point2, Project, Spot, room_group,
};
use bimowl_geom::furniture::{self, Frame};
use bimowl_geom::poly::inside;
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
    /// On one side of it there is no room, or one under the sky.
    pub out: bool,
}

pub struct Trial {
    /// The level of the room, without any furniture but what stays.
    p: Project,
    g: Geometry,
    bare: usize,
    room: usize,
    floor: Vec<Point2>,
    on: Level,
    /// How many of the pieces were there before.
    stay: usize,
    /// What is wrong with the room as it is built; no furniture changes that.
    known: HashSet<(usize, &'static str)>,
}

impl Trial {
    /// `room` is the number of a space with a floor.
    pub fn new(p: &Project, g: &Geometry, room: usize) -> Trial {
        Trial::with(p, g, room, |_| false)
    }

    /// The same with the radiators that hang in the room: they stay whatever is put.
    pub fn heated(p: &Project, g: &Geometry, room: usize) -> Trial {
        let own = &p.elements[room].name;
        let heats = |x: &Piece| p.types.piece(&x.piece_type).is_some_and(|t| t.heater());
        Trial::with(p, g, room, |x| x.room == *own && heats(x))
    }

    fn with(p: &Project, g: &Geometry, room: usize, stays: impl Fn(&Piece) -> bool) -> Trial {
        let name = p.elements[room].level.clone();
        let mut small = p.clone();
        small.elements.clear();
        let mut items = Vec::new();
        let mut at = 0;
        // under the window of a dormer, which is on the level of the roof: where it is now
        let far = |e: &Element| match &e.data {
            ElementData::Piece(x) => match &x.place {
                PiecePlace::Under { window } => !p.numbered_on(&name).any(|w| w.1.name == *window),
                _ => false,
            },
            _ => false,
        };
        let far: HashSet<usize> = (p.numbered_on(&name))
            .filter(|x| far(x.1))
            .map(|x| x.0)
            .collect();
        let found = match far.is_empty() {
            true => Vec::new(),
            false => furniture::frames(p, &g.items),
        };
        let free = |i: usize| {
            let f = found.iter().find(|x| x.0 == i)?.1.as_ref().ok()?;
            Some(PiecePlace::Free(Spot {
                back: f.back,
                front: f.front,
                width: f.width,
                left: f.left,
                up: 0.0,
            }))
        };
        for (i, e) in p.elements.iter().enumerate() {
            let here = match &e.data {
                ElementData::Piece(x) => stays(x) && !g.items[i].solids.is_empty(),
                _ => true,
            };
            if e.level == name && here {
                if i == room {
                    at = items.len();
                }
                let mut e = e.clone();
                if far.contains(&i)
                    && let (ElementData::Piece(x), Some(place)) = (&mut e.data, free(i))
                {
                    x.place = place;
                }
                small.elements.push(e);
                items.push(g.items[i].clone());
            }
        }
        let g = Geometry {
            items,
            passes: Vec::new(),
            site: Vec::new(),
            land: Vec::new(),
            lids: Vec::new(),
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
            stay: 0,
            known: HashSet::new(),
        };
        // with a rug, so that it counts as furnished
        let rug = Piece {
            piece_type: "rug".into(),
            room: t.p.elements[at].name.clone(),
            place: PiecePlace::Centre {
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

    /// How high the room is over a place under a slope.
    pub fn over(&self, q: Point2) -> Option<Mm> {
        let top = self.g.items[self.room].over(q)?;
        Some(top - self.on.z)
    }

    /// Whether the piece with this frame, one of those put last, has its back to something built.
    pub fn backed(&self, f: &Frame) -> bool {
        let mut all = self.on.pieces.iter();
        all.find(|x| x.frame.back == f.back && x.frame.front == f.front)
            .is_none_or(|x| self.on.backed(x))
    }

    /// Whether nothing built stands so near before a piece that one could not walk by.
    pub fn passes(&self, f: &Frame) -> bool {
        self.on.open_before(f, super::CORRIDOR)
    }

    pub fn declare(&mut self, name: &str, t: PieceType) {
        self.p.types.pieces.insert(name.to_string(), t);
    }

    pub fn piece_type(&self, name: &str) -> Option<PieceType> {
        self.p.types.piece(name)
    }

    /// Everything one can see or walk through on the level.
    pub fn gaps(&self) -> Vec<Gap> {
        let level = &self.p.elements[self.room].level;
        let rooms: Vec<Vec<Point2>> = (self.p.numbered_on(level))
            .filter(|(_, e)| match &e.data {
                ElementData::Space(s) => !s.massing && room_group(&s.usage) != Some("out"),
                _ => false,
            })
            .filter_map(|(i, _)| self.g.items[i].solids.first().map(ring))
            .collect();
        let one = |h: &Hole| {
            let s = &self.g.items[h.of].solids[0];
            let beside = |way: Mm| {
                let d = way * (h.half + 300.0);
                let q = Point2::new(h.middle.x + h.across.x * d, h.middle.y + h.across.y * d);
                rooms.iter().any(|r| inside(q, r))
            };
            Gap {
                ring: h.ring.clone(),
                bottom: s.z0 - self.on.z,
                top: s.z1 - self.on.z,
                way: h.way,
                out: !(beside(1.0) && beside(-1.0)),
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
        self.stay = 0;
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
            if at < self.bare {
                self.stay += 1;
                continue;
            }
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

    /// Whether the slope over what was put last is too low for one of the pieces or for who uses it.
    pub fn low(&self) -> bool {
        let into = self.on.pieces[self.stay..].iter().any(|x| {
            let core = furniture::outline(x.shape, &x.frame, SKIN);
            let top = self.g.items[x.at].solids[0].z1 - 10.0;
            !flat(x.shape) && slope(&self.p, &self.g, x, &core).is_some_and(|z| z < top)
        });
        let mut used = false;
        let mut warn = |_: usize, _: &'static str, _: String, _: &str| used = true;
        heights(&self.p, &self.g, &self.on, &[], &mut warn);
        into || used
    }

    /// Puts these pieces and says how much is wrong with them, the worst counting most: standing in
    /// something, then no room to use them, then ways; 0 if nothing is. `None`: one has no place.
    pub(super) fn wrong(&mut self, pieces: &[(String, Piece)]) -> Option<usize> {
        self.put(pieces)?;
        let new = |v: Vec<(usize, &'static str)>| -> Vec<&'static str> {
            let v = v.into_iter().filter(|f| !self.known.contains(f));
            v.map(|f| f.1).collect()
        };
        let near = new(self.faults(false));
        Some(match near.len() {
            0 => new(self.faults(true)).len(),
            n if near.contains(&"W0541") => 1000 + n,
            n => 100 + n,
        })
    }

    /// Whether the tall piece `k` of those put last stands before a window.
    pub(super) fn dark(&self, k: usize) -> bool {
        let x = &self.on.pieces[self.stay + k];
        let tall = self.g.items[x.at].solids[0].z1 - self.on.z > 1200.0;
        let hit = |h: &Hole| overlap(&x.ring, &h.strip(700.0, (-h.wide(), h.wide())));
        tall && !flat(x.shape) && self.on.holes.iter().any(|h| !h.way && hit(h))
    }

    fn faults(&self, ways_too: bool) -> Vec<(usize, &'static str)> {
        let mut out = Vec::new();
        let mut warn = |i: usize, code: &'static str, _: String, _: &str| out.push((i, code));
        let wrong = stands(&self.p, &self.g, &self.on, &mut warn);
        if wrong.is_empty() {
            swings(&self.p, &self.g, &self.on, &mut warn);
            fronts(&self.p, &self.on, &wrong, &mut warn);
            heights(&self.p, &self.g, &self.on, &wrong, &mut warn);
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
