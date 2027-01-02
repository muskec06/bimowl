// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A ramp for cars down to a level that has none (`cars --lay`): straight, along a side of the floor and
//! towards an outer wall, with the hole and the guard over it, the drive and the gate on the storey above.

use crate::lay::near;
use crate::mend::{Rect, outline};
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project};
use bimowl_geom::{Geometry, Profile, poly::inside};

const WIDE: Mm = 3500.0;
/// Half as steep at both ends.
const EASE: Mm = 3000.0;
/// Of it and the guards beside it.
const STRIP: Mm = 4200.0;
/// Of the hole: no more than the ramp fills, so that nobody falls beside its head.
const HOLE: Mm = WIDE + 100.0;
/// Between its head and the gate, and before its foot where cars turn off.
const HEAD: Mm = 5000.0;
const FOOT: Mm = 8000.0;
/// So far from the side at most, in steps.
const IN: Mm = 9000.0;
const STEP: Mm = 50.0;
/// Free over the ramp where no `rule` says another, and what is kept over that.
const HEADROOM: Mm = 2100.0;
const MORE: Mm = 100.0;
const SLOPE: f64 = 15.0;

/// A way down: its lines at the start of a line, on its level, and on the one above.
pub struct Down {
    pub above: String,
    pub plan: Vec<String>,
    pub low: Vec<String>,
    pub high: Vec<String>,
    /// Beams taken out, and rooms the drive runs into.
    pub beams: Vec<String>,
    pub rooms: Vec<String>,
}

/// A direction one drives up in, and the line of its middle.
struct Run {
    x: bool,
    up: bool,
    foot: Mm,
    hole: Mm,
    head: Mm,
    edge: Mm,
    middle: Mm,
    /// How much it climbs in its steep part, from what height, and what is to be free over it.
    steep: f64,
    low: Mm,
    free: Mm,
}

impl Run {
    fn at(&self, u: Mm, v: Mm) -> Point2 {
        if self.x {
            Point2::new(u, v)
        } else {
            Point2::new(v, u)
        }
    }

    /// The strip from one place along it to another.
    fn strip(&self, a: Mm, b: Mm, wide: Mm) -> Rect {
        let (p, q) = (
            self.at(a.min(b), self.middle - wide / 2.0),
            self.at(a.max(b), self.middle + wide / 2.0),
        );
        Rect { lo: p, hi: q }
    }
}

fn place(p: &Project, q: Point2) -> Option<String> {
    let (a, b) = (near(&p.grid.x, q.x)?, near(&p.grid.y, q.y)?);
    let (dx, dy) = ((q.x - a.position).round(), (q.y - b.position).round());
    Some(match dx == 0.0 && dy == 0.0 {
        true => format!("{}/{}", a.name, b.name),
        false => format!("{}/{}+({dx:.0},{dy:.0})", a.name, b.name),
    })
}

fn rect(p: &Project, name: &str, r: &Rect) -> Option<String> {
    Some(format!(
        "region {name} within {} .. {}",
        place(p, r.lo)?,
        place(p, r.hi)?
    ))
}

fn corners(r: &Rect) -> [Point2; 4] {
    [
        r.lo,
        Point2::new(r.hi.x, r.lo.y),
        r.hi,
        Point2::new(r.lo.x, r.hi.y),
    ]
}

/// Whether cars come onto a level by a ramp already, or from the ground.
pub fn has_way(p: &Project, level: &str) -> bool {
    let ramp = p.elements.iter().any(|e| match &e.data {
        ElementData::Ramp(r) => r.people.is_none() && (e.level == level || r.to_level == level),
        _ => false,
    });
    ramp || p
        .level(level)
        .is_some_and(|l| l.elevation > p.earth_ends().0 - 300.0)
}

/// Every way down along a side that keeps clear of what stands there, the nearest to each side.
pub fn ways(p: &Project, g: &Geometry, level: &str) -> Vec<Down> {
    let Some((low, above)) = p.level(level).zip(p.level_above(level)) else {
        return vec![];
    };
    let rule = |m: &str| {
        let mut all = p.rules.iter();
        all.find(|r| r.kind == Kind::Ramp && r.measure == m && r.types.is_empty())
    };
    let slope = rule("slope").and_then(|r| r.max).unwrap_or(SLOPE) / 100.0;
    let free = rule("headroom").and_then(|r| r.min).unwrap_or(HEADROOM) + MORE;
    let rise = above.elevation - low.elevation;
    let long = ((rise / slope + EASE) / STEP).ceil() * STEP;
    let on = |l: &str, k: Kind| {
        let all = g.items.iter().filter(move |i| i.kind == k);
        let l = l.to_string();
        all.filter(move |i| i.id.level() == l)
    };
    let floors = |l: &str| -> Vec<Vec<Point2>> {
        let all = on(l, Kind::Slab).flat_map(|i| &i.solids);
        let ring = all.filter_map(|s| match &s.profile {
            Profile::Polygon { outer, .. } => Some(outer.clone()),
            Profile::Circle { .. } => None,
        });
        ring.collect()
    };
    let (under, over) = (floors(level), floors(&above.name));
    let corners_of: Vec<Point2> = under.iter().flatten().copied().collect();
    let Some(all) = Rect::of(&corners_of) else {
        return vec![];
    };
    let thick = on(&above.name, Kind::Slab)
        .flat_map(|i| &i.solids)
        .map(|s| s.z1 - s.z0)
        .fold(0.0, f64::max);
    // from here on a car would touch the floor above
    let steep = rise / (long - EASE);
    let opens = ((rise - thick - free) / steep + EASE / 2.0).clamp(0.0, long);
    let opens = (opens / STEP).floor() * STEP;
    let things = |l: &str| -> Vec<Rect> {
        let kinds = [
            Kind::Column,
            Kind::Wall,
            Kind::Stair,
            Kind::Ramp,
            Kind::Opening,
        ];
        let all = kinds.into_iter().flat_map(|k| on(l, k));
        all.filter_map(|i| Rect::of(&outline(i))).collect()
    };
    let (below, beside) = (things(level), things(&above.name));
    let holds = |rings: &[Vec<Point2>], r: &Rect| {
        let all = corners(r);
        all.iter().all(|q| rings.iter().any(|f| inside(*q, f)))
    };
    let rail = p.types.railing.iter().find(|r| r.1.height >= 1100.0);
    let mut out = vec![];
    for (x, up, far) in [true, false].into_iter().flat_map(|x| {
        [
            (x, true, false),
            (x, true, true),
            (x, false, false),
            (x, false, true),
        ]
    }) {
        let ((a, b), (lo, hi)) = all.along(x);
        let way = if up { 1.0 } else { -1.0 };
        let edge = if up { b } else { a };
        let head = edge - way * HEAD;
        let foot = head - way * long;
        let hole = foot + way * opens;
        if (b - a) < HEAD + long + FOOT {
            continue;
        }
        let steps = (0..=((IN - STRIP / 2.0) / STEP) as u32).map(|k| {
            let by = STRIP / 2.0 + f64::from(k) * STEP;
            if far { hi - by } else { lo + by }
        });
        let run = steps
            .map(|middle| Run {
                x,
                up,
                foot,
                hole,
                head,
                edge,
                middle,
                steep,
                low: low.elevation,
                free,
            })
            .find(|r| {
                let way_in = r.strip(foot - way * HEAD, head, STRIP);
                // up to the outer wall, which gets a gate
                let drive = r.strip(hole, edge - way * 400.0, STRIP);
                let meets = |all: &[Rect], s: &Rect| all.iter().any(|t| t.meets(s));
                !meets(&below, &way_in)
                    && !meets(&beside, &drive)
                    && holds(&under, &way_in)
                    && holds(&over, &drive)
            });
        let Some(run) = run else { continue };
        if let Some(d) = lines(p, g, &above.name, &run, rail.map(|r| r.0.as_str())) {
            out.push(d);
        }
    }
    out
}

fn lines(p: &Project, g: &Geometry, high: &str, r: &Run, rail: Option<&str>) -> Option<Down> {
    let mut plan = vec![];
    let rail = rail.map_or_else(
        || {
            plan.push("type railing R11 height 1100 infill bars material steel".to_string());
            "R11".to_string()
        },
        str::to_string,
    );
    let hole = r.strip(r.hole, r.head, HOLE);
    let drive = r.strip(r.hole, r.edge, STRIP);
    plan.push(rect(p, "cars-hole", &hole)?);
    let shape = |i: usize| g.items.get(i).and_then(|i| Rect::of(&outline(i)));
    let here = || {
        p.elements
            .iter()
            .enumerate()
            .filter(|(_, e)| e.level == high)
    };
    let of = |k: Kind, s: &Rect| -> Vec<String> {
        let all = here().filter(|(i, e)| e.kind() == k && shape(*i).is_some_and(|q| q.meets(s)));
        all.map(|(_, e)| e.name.clone()).collect()
    };
    let beams = here().filter(|(i, e)| {
        let (Some(q), Some(b)) = (shape(*i), g.items.get(*i)) else {
            return false;
        };
        let foot = b.solids.iter().map(|s| s.z0).fold(Mm::MAX, Mm::min);
        // where the ramp is highest under it
        let ((c, d), _) = q.along(r.x);
        let under = if r.up { d.min(r.head) } else { c.max(r.head) };
        let over = ((under - r.foot).abs() - EASE / 2.0).max(0.0) * r.steep;
        e.kind() == Kind::Beam
            && q.meets(&r.strip(r.foot, r.head, WIDE))
            && foot < r.low + over + r.free
    });
    let beams: Vec<String> = beams.map(|(_, e)| e.name.clone()).collect();
    let rooms = of(Kind::Space, &drive);
    let mut up = vec!["  void within cars-hole as cars-hole".to_string()];
    let way = match (r.x, r.up) {
        (true, true) => ["se", "sw", "nw", "ne"],
        (true, false) => ["sw", "se", "ne", "nw"],
        (false, true) => ["nw", "sw", "se", "ne"],
        (false, false) => ["sw", "nw", "ne", "se"],
    };
    let way = way.map(|c| format!("cars-hole.{c}")).join(" to ");
    up.push(format!("  railing {rail} from {way} as cars-guard"));
    if !beams.is_empty() {
        up.push(format!(
            "  remove beam {}   # they hang over the ramp",
            beams.join(", ")
        ));
    }
    // the gate, where an outer wall stands at the end
    let gate = r.at(r.edge, r.middle);
    let end = Rect { lo: gate, hi: gate }.wider(600.0);
    let wall = here().find_map(|(i, e)| {
        let ElementData::Wall(w) = &e.data else {
            return None;
        };
        let (long, wide) = shape(i).filter(|q| q.meets(&end))?.along(r.x);
        // across the way, not along it
        (long.1 - long.0 < wide.1 - wide.0).then_some((e, w))
    });
    if let Some((e, w)) = wall {
        let at = p.wall_track(&w.path)?.local(gate).0 - 1500.0;
        up.push(format!(
            "  opening size 3000x2400 in {} at {at:.0} as cars-gate",
            e.name
        ));
    }
    if rooms.is_empty() {
        plan.push(rect(p, "cars-drive", &drive)?);
        up.push("  space garage within cars-drive as cars-drive".into());
    }
    let (foot, head) = (
        place(p, r.at(r.foot, r.middle))?,
        place(p, r.at(r.head, r.middle))?,
    );
    Some(Down {
        above: high.to_string(),
        plan,
        low: vec![format!(
            "  ramp width {WIDE:.0} from {foot} to {head} ease {EASE:.0} railing {rail} both as cars"
        )],
        high: up,
        beams,
        rooms,
    })
}
