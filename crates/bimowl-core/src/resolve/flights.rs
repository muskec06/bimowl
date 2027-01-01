// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `stair within well from south turn right railing R11 as st`: guards that climb with a stair
//! or ramp. Without a side it is the one along the well of a stair that turns, else both.

use super::elements::{B, Body, Draft};
use crate::lang::ast::{Clause, ElemKind, ElemStmt, Guarded};
use crate::math::Exact;
use crate::model::{Anchor, ElementData, Mm, Point2, Railing, Ramp, Stair, Track, WallPath};

/// Distance of the hand rail from the side of the flight.
const INSET: Mm = 30.0;

/// A stretch of a guard: both ends in plan, how far an arc bows to the right, its foot there.
struct Leg {
    a: Point2,
    b: Point2,
    rise: Mm,
    foot: [Mm; 2],
}

/// The guard on one side of a stair, `side` 1 on the right and -1 on the left as one climbs,
/// from the nose of the first step to that of the last.
fn of_stair(s: &Stair, (a, b): (Point2, Point2), up: Mm, side: f64) -> Vec<Leg> {
    let far = (b.x - a.x).hypotenuse(b.y - a.y).max(1e-9);
    let u = Point2::new((b.x - a.x) / far, (b.y - a.y) / far);
    let at = |ahead: Mm, right: Mm| {
        let y = a.y + u.y * ahead - u.x * right;
        Point2::new(a.x + u.x * ahead + u.y * right, y)
    };
    let risers = Stair::risers(up, s.riser);
    let h = up / risers as Mm;
    let leg = |from: (Mm, Mm, Mm), to: (Mm, Mm, Mm)| Leg {
        a: at(from.0, from.1),
        b: at(to.0, to.1),
        rise: 0.0,
        foot: [from.2, to.2],
    };
    let v = side * (s.width / 2.0 - INSET);
    let Some(back) = &s.back else {
        let tread = far / risers as Mm;
        return vec![leg((0.0, v, h), (far - tread, v, up))];
    };
    let first = Stair::first(risers).max(2);
    let tread = far / (first - 1) as Mm;
    let mid = first as Mm * h;
    let w = back.beside - v;
    let end = far - (risers - first).saturating_sub(1) as Mm * tread;
    let mut all = vec![leg((0.0, v, h), (far, v, mid))];
    // round the landing, but not along the well
    if side * back.beside < 0.0 {
        let deep = far + back.landing - INSET;
        all.push(leg((far, v, mid), (deep, v, mid)));
        all.push(leg((deep, v, mid), (deep, w, mid)));
        all.push(leg((deep, w, mid), (far, w, mid)));
    }
    all.push(leg((far, w, mid + h), (end, w, up)));
    all
}

fn of_ramp(r: &Ramp, (a, b): (Point2, Point2), up: Mm, side: f64) -> Vec<Leg> {
    let line = Track::bow(a, b, r.rise);
    let (l, v) = (line.length(), -side * (r.width / 2.0 - INSET));
    let piece = |from: Mm, to: Mm| {
        let [a, m, b] = [from, f64::midpoint(from, to), to].map(|x| line.at(x, v).0);
        let rise = match r.rise == 0.0 {
            true => 0.0,
            false => {
                let way = (b.x - a.x).hypotenuse(b.y - a.y).max(1e-9);
                ((m.x - a.x) * (b.y - a.y) - (m.y - a.y) * (b.x - a.x)) / way
            }
        };
        Leg {
            a,
            b,
            rise,
            foot: [from, to].map(|u| Ramp::climb((l, up, r.ease), u)),
        }
    };
    match r.ease > 0.0 {
        true => vec![
            piece(0.0, r.ease),
            piece(r.ease, l - r.ease),
            piece(l - r.ease, l),
        ],
        false => vec![piece(0.0, l)],
    }
}

impl B<'_, '_> {
    /// The guards of the stair or ramp pushed last.
    pub(super) fn guards(&mut self, li: usize, e: &ElemStmt) {
        let asked = e.clauses.iter().find_map(|c| match c {
            Clause::Guard(n, on) => Some((n, *on)),
            _ => None,
        });
        let (Some((ty, on)), Some(d)) = (asked, self.drafts.last()) else {
            return;
        };
        let (name, loc, refs) = (d.name.clone(), d.loc, d.refs.clone());
        let Body::Ready(data) = &d.body else {
            return;
        };
        let data = data.clone();
        let (start, end, to) = match &data {
            ElementData::Stair(s) => (&s.start, &s.end, &s.to_level),
            ElementData::Ramp(r) => (&r.start, &r.end, &r.to_level),
            _ => return,
        };
        let grid = &self.cx.grid;
        let (Some(a), Some(b), Some(from)) =
            (grid.resolve(start), grid.resolve(end), grid.local(start))
        else {
            return;
        };
        let levels = &self.cx.levels;
        let Some(top) = levels.iter().find(|l| l.0.name == *to) else {
            return;
        };
        let up = top.0.elevation - levels[li].0.elevation;
        let turned = grid.part(&start.grid.x);
        let anchor = |q: Point2| {
            let q = turned.map_or(q, |t| t.local(q));
            Anchor {
                grid: start.grid.clone(),
                dx: start.dx + q.x - from.x,
                dy: start.dy + q.y - from.y,
            }
        };
        let on = on.unwrap_or(match &data {
            ElementData::Stair(s) => match &s.back {
                Some(x) if x.beside > 0.0 => Guarded::Right,
                Some(_) => Guarded::Left,
                None => Guarded::Both,
            },
            _ => Guarded::Both,
        });
        let mut parts = Vec::new();
        for (side, word, not) in [
            (-1.0, "left", Guarded::Right),
            (1.0, "right", Guarded::Left),
        ] {
            if on == not {
                continue;
            }
            let legs = match &data {
                ElementData::Stair(s) => of_stair(s, (a, b), up, side),
                ElementData::Ramp(r) => of_ramp(r, (a, b), up, side),
                _ => Vec::new(),
            };
            let many = legs.len() > 1;
            for (i, l) in legs.into_iter().enumerate() {
                let (start, end) = (anchor(l.a), anchor(l.b));
                if (l.a.x - l.b.x).hypotenuse(l.a.y - l.b.y) < 1.0 {
                    continue;
                }
                let path = match l.rise == 0.0 {
                    true => WallPath::Between { start, end },
                    false => WallPath::Arc {
                        start,
                        end,
                        rise: l.rise,
                    },
                };
                let name = match many {
                    true => format!("{name}.{word}.{}", i + 1),
                    false => format!("{name}.{word}"),
                };
                let railing = Railing {
                    railing_type: String::new(),
                    path,
                    foot: Some(l.foot),
                };
                parts.push((name, ElementData::Railing(railing)));
            }
        }
        for (part, data) in parts {
            let ty = Some(ty.text.clone());
            let refs = refs.clone();
            self.push(
                li,
                ElemKind::Railing,
                part,
                loc,
                ty,
                refs,
                Body::Ready(data),
            );
            if let Some(d) = self.drafts.last_mut() {
                d.flight = Some(name.clone());
            }
        }
    }
}

/// Guards go with the line of their stair: gone with it, or written anew.
pub(super) fn settle(drafts: &mut Vec<Draft>) {
    let flights: Vec<(usize, String, super::Loc)> = drafts
        .iter()
        .filter(|d| matches!(d.ek, ElemKind::Stair | ElemKind::Ramp))
        .map(|d| (d.level, d.name.clone(), d.loc))
        .collect();
    drafts.retain(|d| {
        let of = |n: &String| {
            let mut all = flights.iter();
            all.any(|f| f.0 == d.level && f.1 == *n && f.2 == d.loc)
        };
        d.flight.as_ref().is_none_or(of)
    });
}
