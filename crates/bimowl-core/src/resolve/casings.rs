// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `shaft soil within … levels L00..L01 for drain cased IW access 600x600`: thin walls beside a shaft
//! where no wall closes it yet, joined to those that do, and a panel into it on every level.

use super::Loc;
use super::elements::{B, Body, Count, Target};
use crate::lang::ast::{Cased, ElemKind, Name};
use crate::model::{Anchor, ElementData, Look, Mm, Point2, Project, Shaft, Track, Wall, WallPath};

/// The lower edge of a panel over the floor.
const SILL: Mm = 900.0;

impl B<'_, '_> {
    pub(super) fn cased(
        &mut self,
        loc: Loc,
        shaft: &Name,
        cased: &Cased,
        boundary: &[Anchor],
        levels: &[usize],
    ) {
        let ty = &cased.wall;
        let Some(thick) = self.cx.types.wall.get(&ty.text).map(|t| t.thickness) else {
            let at = Loc {
                file: loc.file,
                span: ty.span,
            };
            let hint = self.type_hint(crate::model::Kind::Wall, &ty.text);
            let msg = format!("unknown wall type \"{ty}\"");
            self.cx.error(at, "E0104", msg, Some(hint));
            return;
        };
        let grid = Project {
            grid: self.cx.grid.clone(),
            ..Project::default()
        };
        // along the axes of its grid, and in the plan
        let own: Vec<Point2> = boundary.iter().filter_map(|a| grid.grid.local(a)).collect();
        let ring: Vec<Point2> = boundary
            .iter()
            .filter_map(|a| grid.grid.resolve(a))
            .collect();
        if own.len() != 4 || ring.len() != 4 {
            return;
        }
        let half = |a: Point2, b: Point2| Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
        let (mid, heart) = (half(own[0], own[2]), half(ring[0], ring[2]));
        let sides: Vec<(Look, Mm)> = (0..4)
            .map(|k| {
                let (a, b) = (own[k], own[(k + 1) % 4]);
                match k % 2 == 0 {
                    true if a.y < mid.y => (Look::South, (a.x - b.x).abs()),
                    true => (Look::North, (a.x - b.x).abs()),
                    false if a.x < mid.x => (Look::West, (a.y - b.y).abs()),
                    false => (Look::East, (a.y - b.y).abs()),
                }
            })
            .collect();
        if let Some(((wide, _), on)) = &cased.access {
            let of = |s: &&(Look, Mm)| on.is_none_or(|x| x == s.0);
            let long = sides.iter().filter(of).map(|s| s.1).fold(0.0, Mm::max);
            if *wide > long {
                let msg = format!("shaft {shaft}: access {wide} wide in a side of {long:.0}");
                let hint = "a smaller panel, `on` a longer side, or none: a casing up to 500 wide is opened where a piece joins it";
                self.cx.error(loc, "E0132", msg, Some(hint.into()));
                return;
            }
        }
        let mut reached = false;
        for &li in levels {
            // none on the last level, there is nothing over it
            if self.over(li).is_none() {
                continue;
            }
            let walls = self.whole_walls(&grid, li);
            let shut: Vec<Option<Mm>> = (0..4)
                .map(|k| {
                    let ends = (ring[k], ring[(k + 1) % 4]);
                    let by = walls
                        .iter()
                        .filter_map(|(line, t)| Shaft::closed(ends, heart, line, *t));
                    by.min_by(|a, b| a.abs().total_cmp(&b.abs()))
                })
                .collect();
            let out = |k: usize| shut[k].unwrap_or(thick / 2.0);
            // the corner before side k, moved out by the walls on both its sides
            let corner = |k: usize| {
                let mut a = boundary[k].clone();
                for j in [k, (k + 3) % 4] {
                    match sides[j].0 {
                        Look::South => a.dy -= out(j),
                        Look::North => a.dy += out(j),
                        Look::West => a.dx -= out(j),
                        Look::East => a.dx += out(j),
                    }
                }
                a
            };
            for k in (0..4).filter(|k| shut[*k].is_none()) {
                let data = ElementData::Wall(Wall {
                    wall_type: String::new(),
                    path: WallPath::Between {
                        start: corner(k),
                        end: corner((k + 1) % 4),
                    },
                    height: None,
                    under: false,
                    lean: 0.0,
                    dormer: None,
                });
                let (name, body) = (format!("{shaft}.{}", sides[k].0.name()), Body::Ready(data));
                let ty = Some(ty.text.clone());
                self.push(li, ElemKind::Wall, name, loc, ty, Vec::new(), body);
            }
            let Some(((wide, high), on)) = cased.access else {
                continue;
            };
            let open = (0..4).filter(|k| shut[*k].is_none() && sides[*k].1 >= wide);
            let open = open.filter(|k| on.is_none_or(|x| x == sides[*k].0));
            // the longest, the first of equal ones
            let Some(k) = open.reduce(|a, b| if sides[b].1 > sides[a].1 { b } else { a }) else {
                continue;
            };
            reached = true;
            let body = Body::Hosted {
                target: Target::Wall(Name {
                    text: format!("{shaft}.{}", sides[k].0.name()),
                    span: loc.span,
                }),
                at: Some((out((k + 3) % 4) + (sides[k].1 - wide) / 2.0, Count::Start)),
                sill: Some(SILL),
                size: Some((wide, high)),
                slot: (1, 1),
                into: None,
                hinge: None,
            };
            let name = format!("{shaft}.panel");
            self.push(li, ElemKind::Opening, name, loc, None, Vec::new(), body);
        }
        if let (false, Some((_, Some(on)))) = (reached, &cased.access) {
            let msg = format!(
                "shaft {shaft}: a wall stands on its {} side on every level",
                on.name()
            );
            let hint =
                "`access … on` names a side the casing closes; without `on` it takes the longest";
            self.cx.error(loc, "E0132", msg, Some(hint.into()));
        }
    }

    /// The walls of a level that go up to the slab, with their thickness.
    fn whole_walls(&self, grid: &Project, li: usize) -> Vec<(Track, Mm)> {
        let on = self.drafts.iter().filter(|d| d.level == li && !d.removed);
        on.filter_map(|d| match &d.body {
            Body::Ready(ElementData::Wall(w)) if w.height.is_none() => {
                let t = self.cx.types.wall.get(d.type_name.as_ref()?)?;
                Some((grid.wall_track(&w.path)?, t.thickness))
            }
            _ => None,
        })
        .collect()
    }
}
