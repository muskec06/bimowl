// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `dormer W20 on house to south at B width 2400 height 1700 window F12`: a slab with a fall of
//! its own, a front with a window, two cheeks and the hole in the roof, all from that line.

use super::Loc;
use super::elements::{B, Body, Draft, EPS, contains};
use super::routes::anchor;
use crate::lang::ast::Name;
use crate::math::Exact;
use crate::model::dormer::{Dormer, Shape};
use crate::model::{
    Element, ElementData, Look, Mm, Opening, OpeningHost, Pitch, Point2, Project, Slab, Wall,
    WallPath, Window,
};
use std::collections::HashMap;

/// Between the head of the window and the underside of the dormer's roof.
const HEAD: Mm = 100.0;
/// A front is wider than its window by so much on each side, past the cheeks.
const JAMB: Mm = 50.0;

/// What a `dormer` line says.
#[derive(Debug, Clone)]
pub(super) struct Wish {
    pub(super) side: Look,
    pub(super) axes: Vec<Name>,
    pub(super) offset: Mm,
    pub(super) inset: Mm,
    pub(super) width: Mm,
    pub(super) height: Mm,
    pub(super) fall: f64,
    pub(super) gable: bool,
    pub(super) eaves: Mm,
    pub(super) window: Name,
}

impl B<'_, '_> {
    /// `out` with the parts of every dormer.
    pub(super) fn dormers(
        &mut self,
        grid: &Project,
        drafts: &[Draft],
        out: Vec<Element>,
    ) -> Vec<Element> {
        let mut made: Vec<(usize, Loc, Element)> = Vec::new();
        // those of one face, whatever line they come from
        let mut faces: HashMap<(usize, String, Look), Vec<Vec<Point2>>> = HashMap::new();
        for d in drafts {
            let Body::Dormer(roof, wish) = &d.body else {
                continue;
            };
            let face = (d.level, roof.text.clone(), wish.side);
            let holes = faces.entry(face).or_default();
            for n in &wish.axes {
                let Some(parts) = self.dormer(grid, d, (roof, wish), n, &out, holes) else {
                    break;
                };
                let old = |e: &Element| {
                    let made = made.iter().map(|x| &x.2);
                    out.iter().chain(made).any(|x| x.id() == e.id())
                };
                if let Some(e) = parts.iter().find(|e| old(e)) {
                    let msg = format!("duplicate element {}", e.id());
                    let hint = "give one of the lines another name with `as <name>`";
                    self.cx.error(d.loc, "E0105", msg, Some(hint.into()));
                    break;
                }
                made.extend(parts.into_iter().map(|e| (d.level, d.loc, e)));
            }
        }
        self.among(out, made)
    }

    /// The parts of the one at axis `n`; `None` after an error.
    fn dormer(
        &mut self,
        grid: &Project,
        d: &Draft,
        (roof, wish): (&Name, &Wish),
        n: &Name,
        all: &[Element],
        holes: &mut Vec<Vec<Point2>>,
    ) -> Option<Vec<Element>> {
        let level = self.cx.levels[d.level].0.name.clone();
        let wall_type = d.type_name.clone()?;
        let types = &self.cx.types;
        let wall = types.wall.get(&wall_type)?.clone();
        let window = types.window.get(&wish.window.text).cloned();
        let slab = all.iter().find_map(|e| match &e.data {
            ElementData::Slab(s) if e.level == level && e.name == roof.text => Some(s),
            _ => None,
        });
        let deep = slab.and_then(|s| Some(types.slab.get(&s.slab_type)?.thickness));
        let mut wrong = |span, code, msg: String, hint: String| {
            let file = d.loc.file;
            self.cx.error(Loc { file, span }, code, msg, Some(hint));
            None
        };
        let Some(window) = window else {
            let msg = format!("unknown window type \"{}\"", wish.window);
            let hint = "e.g. type window F12 size 1200x1200 sill 900".to_string();
            return wrong(wish.window.span, "E0104", msg, hint);
        };
        if wall.curtain.is_some() {
            let msg = "a dormer has no curtain wall".to_string();
            let hint = "name another wall type for its front and its cheeks".to_string();
            return wrong(d.loc.span, "E0110", msg, hint);
        }
        let (Some(slab), Some(deep)) = (slab, deep) else {
            let msg = format!("no slab \"{}\" on {level}", roof.text);
            let hint = "`on` names the slab of the roof".to_string();
            return wrong(roof.span, "E0111", msg, hint);
        };
        let pitch = slab.pitch.as_ref();
        let Some(pitch) = pitch.filter(|p| p.to.contains(&wish.side)) else {
            let msg = format!("{} does not fall to the {}", roof.text, wish.side.name());
            let hint = match pitch {
                Some(p) if !p.to.is_empty() => {
                    let to: Vec<&str> = p.to.iter().map(|l| l.name()).collect();
                    format!("it falls to: {}", to.join(", "))
                }
                _ => "a dormer needs a slab with `fall`".to_string(),
            };
            return wrong(roof.span, "E0110", msg, hint);
        };
        let slope = pitch.percent / 100.0;
        if !wish.gable && wish.fall >= pitch.percent - 5.0 {
            let msg = format!(
                "a dormer that falls {} % never meets a roof of {} %",
                wish.fall, pitch.percent
            );
            let hint = "a smaller `fall`, or `gable 60` for one that falls to its sides";
            return wrong(d.loc.span, "E0110", msg, hint.to_string());
        }
        let (across, set) = match wish.side {
            Look::North | Look::South => (true, &grid.grid.x),
            Look::East | Look::West => (false, &grid.grid.y),
        };
        let Some(axis) = set.iter().find(|a| a.name == n.text) else {
            let names: Vec<&str> = set.iter().map(|a| a.name.as_str()).collect();
            let msg = format!("{n} does not run across the {} side", wish.side.name());
            return wrong(n.span, "E0110", msg, format!("axes: {}", names.join(", ")));
        };
        let corners = slab.boundary.iter();
        let ring: Vec<Point2> = corners.filter_map(|a| grid.grid.resolve(a)).collect();
        let on = |q: Point2, l: Look| q.x * l.dir().x + q.y * l.dir().y;
        let far = |l: Look| ring.iter().map(|q| on(*q, l)).fold(Mm::MIN, Mm::max);
        // the line of its front, so far in from the low side
        let line = far(wish.side) - wish.inset;
        let pos = axis.position + wish.offset;
        let dir = wish.side.dir();
        let at = match across {
            true => Point2::new(pos, line * dir.y),
            false => Point2::new(line * dir.x, pos),
        };
        let own = Pitch {
            percent: wish.fall,
            to: match (wish.gable, across) {
                (false, _) => vec![wish.side],
                (true, true) => vec![Look::East, Look::West],
                (true, false) => vec![Look::North, Look::South],
            },
            eaves: wish.eaves,
            curve: None,
        };
        let dormer = Dormer {
            roof: roof.text.clone(),
            side: wish.side,
            at: anchor(grid, at)?,
            width: wish.width,
            height: wish.height,
            gable: wish.gable,
            wall: wall.thickness,
        };
        let steep = |p: f64| deep * (p / 100.0).hypotenuse(1.0);
        let thick = [steep(pitch.percent), steep(own.percent)];
        let shape = Shape::new(&dormer, &own, slope, thick, at);
        // its window
        let (wide, high) = (window.width, window.height);
        let low = wish.height - HEAD - high;
        let least = high + HEAD + JAMB;
        if low < JAMB - EPS || shape.rim(shape.half + shape.eaves) < shape.wall {
            let more = least.max(thick[0] + shape.wall * slope + own.eaves * slope + JAMB);
            let msg = format!(
                "the front is {} high, too low for {}",
                wish.height, wish.window
            );
            let hint = format!(
                "height {:.0} or more, or a lower window",
                (more / 50.0).ceil() * 50.0
            );
            return wrong(wish.window.span, "E0110", msg, hint);
        }
        let clear = wish.width - 2.0 * (wall.thickness + JAMB);
        if wide > clear + EPS {
            let msg = format!(
                "{} is {wide} wide, {clear} is free between the cheeks",
                wish.window
            );
            let hint = format!("width {} or more", wide + wish.width - clear);
            return wrong(wish.window.span, "E0110", msg, hint);
        }
        // it stays in its face: no ridge, hip or edge is nearer
        let hole = shape.hole();
        let up = |q: Point2, l: Look| far(l) - on(q, l);
        let stays = |q: &Point2| {
            let own = up(*q, wish.side);
            let least = pitch.to.iter().all(|l| up(*q, *l) > own - 1.0);
            let sides = Look::ALL.iter().filter(|l| **l != wish.side);
            let inside = contains(&ring, *q);
            least && (inside || own < 0.0 && sides.clone().all(|l| up(*q, *l) > 0.0))
        };
        if !hole.iter().all(stays) {
            let back = shape.top(if wish.gable { 0.0 } else { shape.half });
            let msg = format!(
                "the dormer at {n} goes {back:.0} back, past its face of {}",
                roof.text
            );
            let hint = "a lower `height`, less `fall` or `inset`, or another place".to_string();
            return wrong(n.span, "E0110", msg, hint);
        }
        let apart = |o: &Vec<Point2>| {
            // along the face with the eaves between them, or one higher up than the other
            [(across, 2.0 * wish.eaves), (!across, 0.0)]
                .iter()
                .any(|(x, gap)| {
                    let ends = |v: &[Point2]| {
                        let us = v.iter().map(|q| if *x { q.x } else { q.y });
                        us.fold((Mm::MAX, Mm::MIN), |(a, b), u| (a.min(u), b.max(u)))
                    };
                    let (a, b) = (ends(o), ends(&hole));
                    a.1 + gap < b.0 + EPS || b.1 + gap < a.0 + EPS
                })
        };
        if !holes.iter().all(apart) {
            let msg = format!("the dormer at {n} runs into the one before it");
            let hint = "narrower ones, or axes farther apart".to_string();
            return wrong(n.span, "E0110", msg, hint);
        }

        let base = format!("{}-{}", d.name, n.text);
        let named = |part: &str| format!("{base}.{part}");
        let (lid, front) = (named("roof"), named("front"));
        let boundary: Option<Vec<_>> = hole.iter().map(|q| anchor(grid, *q)).collect();
        let boundary = boundary?;
        let mut parts = vec![
            (
                lid.clone(),
                ElementData::Slab(Slab {
                    slab_type: slab.slab_type.clone(),
                    boundary: boundary.clone(),
                    balcony: false,
                    pitch: Some(own),
                    dormer: Some(dormer),
                }),
            ),
            (
                named("hole"),
                ElementData::Opening(Opening {
                    host: OpeningHost::Slab {
                        slab: roof.text.clone(),
                        boundary,
                    },
                }),
            ),
        ];
        let half = shape.half;
        let (t, side) = (shape.wall / 2.0, half - shape.wall / 2.0);
        let end = shape.cheek();
        // each with its outside to the right, seen along its way
        let ways = [
            (front.clone(), [(-half, 0.0), (half, 0.0)]),
            (named(right(wish.side).name()), [(side, t), (side, end)]),
            (named(left(wish.side).name()), [(-side, end), (-side, t)]),
        ];
        for (name, ends) in ways {
            let [start, end] = ends.map(|(u, v)| anchor(grid, shape.point(u, v)));
            parts.push((
                name,
                ElementData::Wall(Wall {
                    wall_type: wall_type.clone(),
                    path: WallPath::Between {
                        start: start?,
                        end: end?,
                    },
                    height: None,
                    under: true,
                    lean: 0.0,
                    dormer: Some(lid.clone()),
                }),
            ));
        }
        parts.push((
            named("window"),
            ElementData::Window(Window {
                window_type: wish.window.text.clone(),
                wall: front,
                at: half - wide / 2.0,
                sill: Some((slope * wish.inset + low).round()),
                corner: [None; 2],
                lies: None,
            }),
        ));
        holes.push(hole);
        let part = |(name, data)| Element {
            level: level.clone(),
            name,
            data,
            arcs: Vec::new(),
        };
        Some(parts.into_iter().map(part).collect())
    }
}

/// The side a dormer's `u` grows to.
fn right(side: Look) -> Look {
    match side {
        Look::South => Look::East,
        Look::East => Look::North,
        Look::North => Look::West,
        Look::West => Look::South,
    }
}

fn left(side: Look) -> Look {
    right(right(right(side)))
}
