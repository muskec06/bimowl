// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Stacks: in each `shaft … for drain` one pipe for the waste of all levels, from the lowest one the
//! shaft has up to its vent over the roof, in one size all the way.

use crate::water::{Tap, middle};
use crate::{Medium, Net, OnLevel, Riser, Source};
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project};
use bimowl_geom::{Geometry, Item, Profile, poly::inside};

/// Pipes of plastic: outside and wall.
pub const STACK: [(f64, f64); 4] = [(75.0, 1.9), (110.0, 2.7), (160.0, 3.9), (200.0, 4.9)];
/// The units each of [`STACK`] is enough for: (flow / 0.5)², with 1.5, 4.0, 9.5 and 16 l/s for a stack
/// that is its own vent, as handbooks have them from EN 12056-2 for homes.
pub const STACKS: [f64; 4] = [9.0, 64.0, 361.0, 1024.0];
/// So far over the roof.
pub const OUT: Mm = 500.0;

pub(crate) fn size(load: f64) -> usize {
    let enough = STACKS.iter().position(|t| load <= t + 1e-9);
    enough.unwrap_or(STACK.len())
}

/// The highest top of a slab or roof over a place.
fn top(it: &Item, q: Point2) -> Option<Mm> {
    if let Some(r) = &it.pitched {
        let on = r.whole().iter().filter(|f| inside(q, &f.ring));
        return on.map(|f| f.top(q)).reduce(Mm::max);
    }
    let on = it.solids.iter().filter(|s| match &s.profile {
        Profile::Polygon { outer, .. } => inside(q, outer),
        _ => false,
    });
    on.map(|s| s.z1).reduce(Mm::max)
}

/// The highest slab or roof over a place of a level and how high that is; `None`: nothing over it.
pub fn cover_at(p: &Project, g: &Geometry, level: usize, at: Point2) -> Option<Mm> {
    let floor = p.levels[level].elevation;
    let height = |name: &str| p.level(name).map_or(Mm::MIN, |l| l.elevation);
    let all = p.elements.iter().zip(&g.items);
    let all = all.filter(|(e, _)| e.kind() == Kind::Slab && height(&e.level) > floor);
    all.filter_map(|(_, it)| top(it, at)).reduce(Mm::max)
}

/// The stack of shaft `k` for all `taps` that go there; `lowest` is how deep the pipes on a level hang.
pub(crate) fn stack(
    p: &Project,
    g: &Geometry,
    k: usize,
    taps: &[&Tap],
    depth: impl Fn(&str) -> Mm,
) -> Option<Net> {
    let shaft = &p.shafts[k];
    let at = middle(&shaft.outline(p));
    let own = |l: usize| shaft.levels.contains(&p.levels[l].name);
    let first = (0..p.levels.len()).find(|l| own(*l))?;
    let units: f64 = taps.iter().map(|t| t.load).sum();
    // a toilet needs 110 however few there are
    let toilet = taps.iter().any(|t| t.load >= 2.0);
    let load = if toilet {
        units.max(STACKS[0] + 0.1)
    } else {
        units
    };
    let z = |l: usize| p.levels[l].elevation;
    // slabs over the foot of the shaft, whichever part of the building they are of
    let mut roof = z(first);
    let mut through: Vec<usize> = (first..p.levels.len()).filter(|l| own(*l)).collect();
    for (i, e) in p.elements.iter().enumerate() {
        let Some(l) = p.levels.iter().position(|l| l.name == e.level) else {
            continue;
        };
        if e.kind() == Kind::Slab
            && z(l) > z(first)
            && let Some(t) = top(&g.items[i], at)
        {
            roof = roof.max(t);
            through.push(l);
        }
    }
    // nothing over the last points yet: as high as the next level
    let last = taps.iter().map(|t| t.level).max().unwrap_or(first);
    if roof < z(last) + 1.0
        && let Some(l) = p.levels.get(last + 1)
    {
        roof = l.elevation;
    }
    through.sort_by(|a, b| z(*a).total_cmp(&z(*b)).then(a.cmp(b)));
    through.dedup_by(|b, a| (z(*a) - z(*b)).abs() < 1.0);
    let name = |l: usize| p.levels[l].name.clone();
    // where pipes hang under the lowest slab it goes down to them
    let low = match taps.iter().any(|t| t.level == first) {
        true => depth(&p.levels[first].name) + STACK[size(load).min(STACK.len() - 1)].0 / 2.0,
        false => 0.0,
    };
    let mut n = Net {
        medium: Medium::Stack,
        source: Source::Shaft(k, None),
        levels: Vec::new(),
        risers: Vec::new(),
        fed: Vec::new(),
        lost: Vec::new(),
        onto: aside(p, g, k).map(|x| x.0),
        watts: units,
    };
    for (i, l) in through.iter().enumerate() {
        let low = if i == 0 { low } else { 0.0 };
        let (to, up) = match through.get(i + 1) {
            Some(u) => (name(*u), z(*u) - z(*l)),
            // a vent over the roof
            None => (name(*l), (roof - z(*l)).max(0.0) + OUT),
        };
        n.risers.push(Riser {
            at,
            from: name(*l),
            to,
            low,
            height: up + low,
            watts: load,
            has: None,
        });
    }
    Some(n)
}

/// The room at a place of a level.
pub(crate) fn room(p: &Project, g: &Geometry, level: usize, at: Point2) -> Option<usize> {
    let mut all = p.numbered_on(&p.levels[level].name);
    let holds = |i: usize| top(&g.items[i], at).is_some();
    all.find(|(i, e)| matches!(e.data, ElementData::Space(_)) && holds(*i))
        .map(|x| x.0)
}

/// The lowest level of a shaft.
fn foot(p: &Project, k: usize) -> Option<usize> {
    let own = |l: &usize| p.shafts[k].levels.contains(&p.levels[*l].name);
    (0..p.levels.len()).find(own)
}

/// The first room under the foot of a shaft, and the level of the foot.
fn over(p: &Project, g: &Geometry, k: usize) -> Option<(usize, usize)> {
    let on = foot(p, k)?;
    let at = middle(&p.shafts[k].outline(p));
    let below = (0..on).rev().find_map(|l| room(p, g, l, at));
    below.map(|i| (on, i))
}

/// The shaft a stack goes on in, that would end over a room: the next one for waste that opens the same
/// level and goes lower. And that level.
pub(crate) fn aside(p: &Project, g: &Geometry, k: usize) -> Option<(usize, usize)> {
    let (on, _) = over(p, g, k)?;
    let at = middle(&p.shafts[k].outline(p));
    let far = |o: &usize| {
        let c = middle(&p.shafts[*o].outline(p));
        (c.x - at.x).abs() + (c.y - at.y).abs()
    };
    let takes = |o: &usize| {
        let s = &p.shafts[*o];
        s.media.iter().any(|m| m == "drain" || m == "waste")
            && s.levels.contains(&p.levels[on].name)
            && foot(p, *o).is_some_and(|f| f < on)
    };
    let all = (0..p.shafts.len()).filter(takes);
    all.min_by(|a, b| far(a).total_cmp(&far(b)))
        .map(|o| (o, on))
}

/// The level a stack ends on though there is a room below it, and that room.
pub(crate) fn ends(p: &Project, g: &Geometry, n: &Net) -> Option<(String, usize)> {
    let Source::Shaft(k, _) = n.source else {
        return None;
    };
    if n.medium != Medium::Stack || aside(p, g, k).is_some() {
        return None;
    }
    let (on, room) = over(p, g, k)?;
    Some((p.levels[on].name.clone(), room))
}

impl OnLevel {
    /// How far each leg end of each branch is from where the pipes begin, and the farthest of all that
    /// come in there with it.
    pub(crate) fn far(&self) -> Vec<(Vec<Mm>, Mm)> {
        let mut seen: Vec<(Point2, Mm, bool)> = Vec::new();
        let mut most = [self.stood, 0.0f64];
        let mut out = Vec::new();
        for b in &self.branches {
            let near = |q: &Point2, a: &Point2| (q.x - a.x).abs() + (q.y - a.y).abs() < 1.0;
            let from = b.legs.first().map(|l| l.a);
            let from = from.and_then(|a| seen.iter().find(|s| s.2 == b.apart && near(&s.0, &a)));
            let mut way = from.map_or(0.0, |s| s.1);
            let mut all = vec![way];
            for l in &b.legs {
                seen.push((l.a, way, b.apart));
                way += l.length();
                seen.push((l.b, way, b.apart));
                all.push(way);
            }
            let k = usize::from(b.apart);
            most[k] = most[k].max(way);
            out.push((all, k));
        }
        out.into_iter().map(|(all, k)| (all, most[k])).collect()
    }
}
