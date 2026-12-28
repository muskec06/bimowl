// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `shaft lift within lift levels B1..L12 cars 2 P13 doors south`: the cars side by side at the
//! foot of the shaft, and a door before each on every level that has a wall on that side.

use super::Loc;
use super::elements::{B, Body, Count, Target};
use super::routes::anchor;
use crate::lang::ast::{Cars, ElemKind, Name};
use crate::math::Exact;
use crate::model::{Anchor, ElementData, Lift, Look, Mm, Point2, Project};

/// From the side of the shaft to the car: the doors, their sills and the wall of the car.
const FRONT: Mm = 200.0;
/// How far the middle of a wall may stand from the side of the shaft, over half its thickness.
const NEAR: Mm = 200.0;

impl B<'_, '_> {
    pub(super) fn lifts(
        &mut self,
        loc: Loc,
        shaft: &Name,
        cars: &Cars,
        boundary: &[Anchor],
        levels: &[usize],
    ) {
        let at = |span| Loc {
            file: loc.file,
            span,
        };
        let Some(t) = self.cx.types.lift.get(&cars.lift.text).cloned() else {
            let msg = format!("unknown lift type \"{}\"", cars.lift.text);
            let hint = self.type_hint(crate::model::Kind::Lift, &cars.lift.text);
            self.cx.error(at(cars.lift.span), "E0104", msg, Some(hint));
            return;
        };
        let Some(wide) = self.cx.types.door.get(&t.door).map(|d| d.width) else {
            let msg = format!("lift type {}: unknown door type \"{}\"", cars.lift, t.door);
            let hint = self.type_hint(crate::model::Kind::Door, &t.door);
            self.cx.error(at(cars.lift.span), "E0104", msg, Some(hint));
            return;
        };
        let mut stops = levels.to_vec();
        if !cars.stops.is_empty() {
            stops = self.level_items(loc.file, &cars.stops);
            if let Some(li) = stops.iter().find(|li| !levels.contains(li)) {
                let l = &self.cx.levels[*li].0.name;
                let msg = format!("shaft {} does not go to {l}", shaft.text);
                let hint = "`stops` names levels of the shaft";
                self.cx.error(loc, "E0132", msg, Some(hint.into()));
                return;
            }
        }
        let passes = levels.iter().copied().filter(|li| !stops.contains(li));
        let passes: Vec<String> = passes.map(|li| self.cx.levels[li].0.name.clone()).collect();
        let grid = Project {
            grid: self.cx.grid.clone(),
            ..Project::default()
        };
        let ring: Vec<Point2> = boundary
            .iter()
            .filter_map(|a| grid.grid.resolve(a))
            .collect();
        // the corners of a rectangle need not start south-west
        let turned = boundary.first().and_then(|a| grid.grid.part(&a.grid.x));
        let turn = turned.map_or(0.0, |t| t.degrees.to_radians());
        let out = match cars.doors {
            Look::South => (0.0, -1.0),
            Look::East => (1.0, 0.0),
            Look::North => (0.0, 1.0),
            Look::West => (-1.0, 0.0),
        };
        let (s, c) = turn.sine_cosine();
        let out = Point2::new(out.0 * c - out.1 * s, out.0 * s + out.1 * c);
        // to the right for one who looks in
        let way = Point2::new(-out.y, out.x);
        let along = |d: Point2, k: Mm, q: Point2| Point2::new(q.x + d.x * k, q.y + d.y * k);
        let dot = |a: Point2, b: Point2| a.x * b.x + a.y * b.y;
        let reach = |d: Point2| ring.iter().map(|q| dot(*q, d)).fold(Mm::MIN, Mm::max);
        let (front, right) = (reach(out), reach(way));
        let left = -reach(Point2::new(-way.x, -way.y));
        let bay = (right - left) / Mm::from(cars.count);
        for i in 0..cars.count {
            let name = match cars.count {
                1 => shaft.text.clone(),
                _ => format!("{}.{}", shaft.text, i + 1),
            };
            let zero = Point2::new(0.0, 0.0);
            let u = left + (Mm::from(i) + 0.5) * bay;
            let middle = along(way, u, along(out, front, zero));
            let corner = |a: Mm, b: Mm| along(way, a, along(out, -b, middle));
            let half = t.width / 2.0;
            let car = [
                corner(-half, FRONT),
                corner(half, FRONT),
                corner(half, FRONT + t.depth),
                corner(-half, FRONT + t.depth),
            ];
            let car: Vec<Anchor> = car.iter().filter_map(|q| anchor(&grid, *q)).collect();
            let data = ElementData::Lift(Lift {
                lift_type: String::new(),
                shaft: shaft.text.clone(),
                car,
                passes: passes.clone(),
            });
            self.push(
                levels[0],
                ElemKind::Lift,
                name.clone(),
                loc,
                Some(cars.lift.text.clone()),
                Vec::new(),
                Body::Ready(data),
            );
            for li in stops.iter().copied() {
                let Some((wall, mid)) = self.before(&grid, li, middle, way) else {
                    continue;
                };
                let body = Body::Hosted {
                    target: Target::Wall(Name {
                        text: wall,
                        span: loc.span,
                    }),
                    at: Some((mid - wide / 2.0, Count::Start)),
                    sill: None,
                    size: None,
                    slot: (1, 1),
                    into: None,
                    hinge: None,
                };
                let ty = Some(t.door.clone());
                self.push(li, ElemKind::Door, name.clone(), loc, ty, Vec::new(), body);
            }
        }
    }

    /// The wall of a level that runs along `way` past `q`, and how far along it that is.
    fn before(&self, grid: &Project, li: usize, q: Point2, way: Point2) -> Option<(String, Mm)> {
        let walls = self.drafts.iter().filter(|d| d.level == li && !d.removed);
        let near = walls.filter_map(|d| {
            let Body::Ready(ElementData::Wall(w)) = &d.body else {
                return None;
            };
            let line = grid.wall_track(&w.path)?;
            let (u, v) = line.local(q);
            let dir = line.at(u, 0.0).1;
            let thick = self.cx.types.wall.get(d.type_name.as_ref()?)?.thickness;
            let same = line.arc.is_none() && (dir.x * way.y - dir.y * way.x).abs() < 1e-3;
            let on = u > 0.0 && u < line.length() && v.abs() <= thick / 2.0 + NEAR;
            (same && on).then(|| (v.abs(), d.name.clone(), u))
        });
        near.min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, n, u)| (n, u))
    }
}
