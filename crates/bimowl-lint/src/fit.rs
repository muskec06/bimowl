// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! How columns, beams, walls and the ground meet (D-107). One warning per cause, on its first
//! element:
//!
//! - W0536 columns or walls end above the ground with no floor, beam or wall under them
//! - W0565 a door or window of an outer wall that opens into the ground beside it
//! - W0537 columns stand proud of the outside of a wall by less than anybody would build
//! - W0538 beams wider than their column and their own depth together: a little wider is built
//! - W0584 a door, window or opening that is higher than its wall there
//! - W0585 a wall that goes up through a roof that falls
//! - W0586 the window of a dormer that begins under the roof it looks over
//! - W0587 a window with the landing of a stair across its glass
//! - W0574 a window that begins lower than what is fitted before it: a worktop, a desk, a wardrobe

use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Mm, OpeningHost, Point2, Project, Track};
use bimowl_geom::poly::inside;
use bimowl_geom::{Geometry, Item, Prism, Profile, outward};
use std::collections::BTreeMap;

const TOUCH: Mm = 5.0;
/// Higher over the ground than this a foot is not meant to stand on it.
const NEAR: Mm = 1000.0;
/// A column further out than this is meant to be seen.
const PROUD: Mm = 50.0;

type Warn<'a> = dyn FnMut(usize, &'static str, String, &str) + 'a;

/// Corners in plan; of a circle eight points.
fn ring(s: &Prism) -> Vec<Point2> {
    match &s.profile {
        Profile::Polygon { outer, .. } => outer.clone(),
        Profile::Circle { center, radius } => (0..8)
            .map(|i| f64::from(i) * std::f64::consts::FRAC_PI_4)
            .map(|t| Point2::new(center.x + radius * t.cosine(), center.y + radius * t.sine()))
            .collect(),
    }
}

fn middle(v: &[Point2]) -> Point2 {
    let n = v.len().max(1) as f64;
    let sum = |f: fn(&Point2) -> f64| v.iter().map(f).sum::<f64>() / n;
    Point2::new(sum(|q| q.x), sum(|q| q.y))
}

/// Whether a part of `foot` is over the body, half a wall on the edge of a slab for example, or
/// the body's middle is under it.
fn over(foot: &[Point2], s: &Prism) -> bool {
    let plan = ring(s);
    let hit = |q: &Point2| inside(*q, &plan);
    let m = middle(foot);
    // some way in from each corner: the corners may lie on the edge
    let near = |q: &Point2| {
        hit(&Point2::new(
            q.x + (m.x - q.x) * 0.3,
            q.y + (m.y - q.y) * 0.3,
        ))
    };
    hit(&m) || foot.iter().any(near) || inside(middle(&plan), foot)
}

/// Extent of a body along (0) and across (1) a line.
fn extent(s: &Prism, line: &Track) -> [(Mm, Mm); 2] {
    let v: Vec<(Mm, Mm)> = ring(s).iter().map(|q| line.local(*q)).collect();
    let of = |f: fn(&(Mm, Mm)) -> Mm| {
        let all = v.iter().map(f);
        all.fold((Mm::MAX, Mm::MIN), |a, x| (a.0.min(x), a.1.max(x)))
    };
    [of(|x| x.0), of(|x| x.1)]
}

fn named(p: &Project, all: &[usize]) -> String {
    let some = all.iter().take(4).map(|&i| p.elements[i].name.as_str());
    let some: Vec<&str> = some.collect();
    match all.len() - some.len() {
        0 => some.join(", "),
        n => format!("{} and {n} more", some.join(", ")),
    }
}

fn many(n: usize, kind: Kind) -> String {
    match n {
        1 => format!("1 {kind}"),
        _ => format!("{n} {kind}s"),
    }
}

pub(crate) fn fit(p: &Project, g: &Geometry, warn: &mut Warn) {
    ground(p, g, warn);
    buried(p, g, warn);
    proud(p, g, warn);
    beams(p, g, warn);
    sills(p, g, warn);
    heads(p, g, warn);
    through(p, g, warn);
    sunk(p, g, warn);
    landings(p, g, warn);
}

/// What stands high before a window and stays there.
const HIGH: [&str; 9] = [
    "kitchen",
    "corner-kitchen",
    "wardrobe",
    "open-wardrobe",
    "shelf",
    "washer",
    "desk",
    "lowboard",
    "cooler",
];
/// One sits at a desk before a wall of glass; before a window with a sill this high it is in the way.
const LOW: Mm = 300.0;
/// Further than this from the wall it does not stand before the window.
const OFF: Mm = 150.0;
/// So much of the window, and so much of its height, does not count.
const BIT: Mm = 100.0;

/// What a wall may rise over a roof that falls, as one between two houses does.
const PARTY: Mm = 500.0;

/// The top of a wall over a place in it; `None` beside it.
fn top_at(it: &Item, q: Point2) -> Option<Mm> {
    match &it.pitched {
        Some(r) => {
            let on = r.whole().iter().filter(|f| inside(q, &f.ring));
            on.map(|f| f.top(q)).reduce(Mm::max)
        }
        None => it.solids.iter().map(|s| s.z1).reduce(Mm::max),
    }
}

/// W0584
fn heads(p: &Project, g: &Geometry, warn: &mut Warn) {
    for (i, e) in p.elements.iter().enumerate() {
        let host = match &e.data {
            ElementData::Door(d) => &d.wall,
            ElementData::Window(w) if w.lies.is_none() => &w.wall,
            ElementData::Opening(o) => match &o.host {
                OpeningHost::Wall { wall, .. } => wall,
                OpeningHost::Slab { .. } => continue,
            },
            _ => continue,
        };
        let mut on = p.numbered_on(&e.level);
        let host = on.find(|(_, x)| x.name == *host && x.kind() == Kind::Wall);
        let (Some((h, wall)), Some(s)) = (host, g.items[i].solids.first()) else {
            continue;
        };
        let ElementData::Wall(w) = &wall.data else {
            continue;
        };
        let Some(line) = p.wall_track(&w.path).filter(|_| w.lean == 0.0) else {
            continue;
        };
        let [(a, b), _] = extent(s, &line);
        let tops = [a + BIT / 4.0, b - BIT / 4.0].map(|u| top_at(&g.items[h], line.at(u, 0.0).0));
        let Some(top) = tops.into_iter().flatten().reduce(Mm::min) else {
            continue;
        };
        if s.z1 > top + TOUCH {
            let foot = p.level(&e.level).map_or(0.0, |l| l.elevation);
            let msg = format!(
                "{} {} goes up to {:.0} over its floor and wall {} there to {:.0}",
                e.kind(),
                e.name,
                s.z1 - foot,
                wall.name,
                top - foot
            );
            let hint = match g.items[h].pitched {
                Some(_) => "nearer to where the roof is high, or a lower one",
                None => {
                    "a higher wall, up to a roof with `under roof` (a `wall` line, not `rooms`), or a lower one"
                }
            };
            warn(i, "W0584", msg, hint);
        }
    }
}

/// W0586
fn sunk(p: &Project, g: &Geometry, warn: &mut Warn) {
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Window(w) = &e.data else {
            continue;
        };
        let on = |name: &str| p.numbered_on(&e.level).find(|(_, x)| x.name == name);
        let Some((_, front)) = on(&w.wall) else {
            continue;
        };
        let ElementData::Wall(wall) = &front.data else {
            continue;
        };
        let lid = wall.dormer.as_ref().and_then(|n| on(n));
        let Some(ElementData::Slab(lid)) = lid.map(|x| &x.1.data) else {
            continue;
        };
        let Some(dormer) = &lid.dormer else {
            continue;
        };
        let (Some((roof, _)), Some(s)) = (on(&dormer.roof), g.items[i].solids.first()) else {
            continue;
        };
        // the roof just before the glass
        let m = middle(&ring(s));
        let d = dormer.side.dir();
        let out = Point2::new(m.x + d.x * dormer.wall / 2.0, m.y + d.y * dormer.wall / 2.0);
        let Some(top) = top_at(&g.items[roof], out).or_else(|| top_at(&g.items[roof], m)) else {
            continue;
        };
        let lack = top - s.z0;
        if lack > TOUCH {
            let high = ((dormer.height + lack) / 50.0).ceil() * 50.0;
            let msg = format!(
                "window {} begins {lack:.0} under the top of the roof before it",
                e.name
            );
            let hint = format!("`height {high:.0}` or more for the dormer, or a lower window");
            warn(i, "W0586", msg, &hint);
        }
    }
}

/// A plate of a stair this wide and deep is a landing, no step.
const LANDING: Mm = 600.0;

/// W0587
fn landings(p: &Project, g: &Geometry, warn: &mut Warn) {
    let stairs = p.elements.iter().enumerate();
    let stairs = stairs.filter(|(_, e)| e.kind() == Kind::Stair);
    let plates: Vec<(usize, &Prism)> = stairs
        .flat_map(|(i, _)| g.items[i].solids.iter().map(move |s| (i, s)))
        .filter(|(_, s)| {
            let r = ring(s);
            let wide = |f: fn(&Point2) -> Mm| {
                let v = r.iter().map(f);
                let (a, b) = v.fold((Mm::MAX, Mm::MIN), |(a, b), x| (a.min(x), b.max(x)));
                b - a
            };
            s.z1 - s.z0 < LANDING && wide(|q| q.x) >= LANDING && wide(|q| q.y) >= LANDING
        })
        .collect();
    if plates.is_empty() {
        return;
    }
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Window(w) = &e.data else {
            continue;
        };
        let mut on = p.numbered_on(&e.level);
        let host = on.find(|(_, x)| x.name == w.wall && x.kind() == Kind::Wall);
        let Some((host, wall)) = host.filter(|_| w.lies.is_none()) else {
            continue;
        };
        let ElementData::Wall(wall) = &wall.data else {
            continue;
        };
        let (Some(line), Some(s)) = (p.wall_track(&wall.path), g.items[i].solids.first()) else {
            continue;
        };
        let half = crate::width(p, host) / 2.0;
        let glass = extent(s, &line)[0];
        let across = plates.iter().find(|(_, b)| {
            // through the glass, not at its sill or its head
            let level = b.z1 > s.z0 + BIT && b.z0 < s.z1 - BIT;
            level && {
                let [along, off] = extent(b, &line);
                let wide = along.1.min(glass.1) - along.0.max(glass.0);
                wide > BIT && off.0.max(-off.1) - half < BIT
            }
        });
        let Some((k, b)) = across else {
            continue;
        };
        let floor = p.level(&e.level).map_or(s.z0, |l| l.elevation);
        let msg = format!(
            "the landing of {} runs across the glass of {}, {:.0} over its floor",
            p.elements[*k].id(),
            e.id(),
            b.z1 - floor
        );
        let hint = "a `sill` over the landing, a lower window under it, or another place (`at`)";
        warn(i, "W0587", msg, hint);
    }
}

/// W0585
fn through(p: &Project, g: &Geometry, warn: &mut Warn) {
    let falls = |i: &usize| g.items[*i].kind == Kind::Slab && g.items[*i].pitched.is_some();
    let roofs: Vec<usize> = (0..g.items.len()).filter(falls).collect();
    if roofs.is_empty() {
        return;
    }
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Wall(w) = &e.data else {
            continue;
        };
        let Some(line) = p
            .wall_track(&w.path)
            .filter(|_| g.items[i].pitched.is_none())
        else {
            continue;
        };
        let above = p.level_above(&e.level).map(|l| l.name.as_str());
        let near = |r: &&usize| {
            let level = p.elements[**r].level.as_str();
            level == e.level || Some(level) == above
        };
        let Some(top) = g.items[i].solids.iter().map(|s| s.z1).reduce(Mm::max) else {
            continue;
        };
        for r in roofs.iter().filter(near) {
            let Some(roof) = &g.items[*r].pitched else {
                continue;
            };
            let over = |k: i32| {
                let q = line.at(line.length() * f64::from(k) / 20.0, 0.0).0;
                let mut on = roof.whole().iter().filter(|f| inside(q, &f.ring));
                // what stands on the roof or beside it does not go through
                let foot = g.items[i].solids.first().map_or(0.0, |s| s.z0);
                on.find(|f| foot < f.bottom(q)).map(|f| top - f.top(q))
            };
            let most = (0..=20).filter_map(over).fold(0.0, Mm::max);
            if most > PARTY {
                let msg = format!(
                    "wall {} goes through roof {} and stands {most:.0} over it",
                    e.name, p.elements[*r].name
                );
                warn(
                    i,
                    "W0585",
                    msg,
                    "`under roof` in place of its height ends it there",
                );
                break;
            }
        }
    }
}

/// W0574
fn sills(p: &Project, g: &Geometry, warn: &mut Warn) {
    let shape = |i: usize| match &p.elements[i].data {
        ElementData::Piece(x) => p.types.piece(&x.piece_type).map(|t| t.shape),
        _ => None,
    };
    let high = (0..p.elements.len()).filter_map(|i| Some((i, shape(i)?)));
    let high: Vec<(usize, &str)> = high.filter(|x| HIGH.contains(&x.1)).collect();
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Window(w) = &e.data else {
            continue;
        };
        let mut on = p.numbered_on(&e.level);
        let host = on.find(|(_, x)| x.name == w.wall && matches!(x.data, ElementData::Wall(_)));
        let Some((host, wall)) = host.filter(|_| w.lies.is_none()) else {
            continue;
        };
        let ElementData::Wall(wall) = &wall.data else {
            continue;
        };
        let (Some(line), Some(s)) = (p.wall_track(&wall.path), g.items[i].solids.first()) else {
            continue;
        };
        let floor = p.level(&e.level).map_or(s.z0, |l| l.elevation);
        let sill = s.z0 - floor;
        let glass = extent(s, &line)[0];
        let half = crate::width(p, host) / 2.0;
        let before = high.iter().filter(|x| p.elements[x.0].level == e.level);
        let before = before.filter(|x| x.1 != "desk" || sill > LOW);
        let tops = before.filter_map(|x| {
            let bodies = g.items[x.0].parts.iter().flat_map(|q| &q.solids);
            let there = bodies.filter(|b| {
                let [along, across] = extent(b, &line);
                let off = across.0.max(-across.1) - half;
                let wide = along.1.min(glass.1) - along.0.max(glass.0);
                off < OFF && off > -BIT && wide > BIT && b.z0 < s.z1 && b.z1 - b.z0 > 10.0
            });
            let top = there.map(|b| b.z1 - floor).fold(Mm::MIN, Mm::max);
            (top > sill + BIT / 2.0).then_some((x.0, top))
        });
        let Some((k, top)) = tops.max_by(|a, b| a.1.total_cmp(&b.1)) else {
            continue;
        };
        let msg = format!(
            "{} begins {sill:.0} mm over the floor, lower than {} before it: {top:.0}",
            e.id(),
            p.elements[k].id(),
        );
        let hint = match top > 1200.0 {
            true => "put it at another wall, or beside the window".to_string(),
            false => format!("`sill` {top:.0} or more, or the one beside the other"),
        };
        warn(i, "W0574", msg, &hint);
    }
}

fn ground(p: &Project, g: &Geometry, warn: &mut Warn) {
    if p.site.ground.is_none() {
        return;
    }
    let mut loose: BTreeMap<(usize, Kind, i64), Vec<usize>> = BTreeMap::new();
    let holds = |x: &Item| matches!(x.kind, Kind::Slab | Kind::Beam | Kind::Column | Kind::Wall);
    for (i, it) in g.items.iter().enumerate() {
        if !matches!(it.kind, Kind::Column | Kind::Wall) {
            continue;
        }
        let Some(foot) = it.solids.iter().min_by(|a, b| a.z0.total_cmp(&b.z0)) else {
            continue;
        };
        let plan = ring(foot);
        let ground = plan.iter().map(|q| p.earth_at(*q)).fold(Mm::MAX, Mm::min);
        let above = foot.z0 - ground;
        if above <= TOUCH || above > NEAR {
            continue;
        }
        let under = |x: &Item| {
            let mut all = x.solids.iter();
            all.any(|s| s.z0 < foot.z0 - TOUCH && s.z1 > foot.z0 - TOUCH && over(&plan, s))
        };
        let mut rest = g.items.iter().enumerate();
        if rest.any(|(k, x)| k != i && holds(x) && under(x)) {
            continue;
        }
        let level = p.levels.iter().position(|l| l.name == p.elements[i].level);
        let key = (level.unwrap_or(0), it.kind, above.round() as i64);
        loose.entry(key).or_default().push(i);
    }
    for ((level, kind, above), all) in loose {
        let msg = format!(
            "{} on {} end {above} mm above the ground with no floor under them: {}",
            many(all.len(), kind),
            p.levels[level].name,
            named(p, &all)
        );
        let hint = "put a slab under them, a terrace for example, or `site ground … at` their foot";
        warn(all[0], "W0536", msg, hint);
    }
}

/// A door whose sill is this far under the ground outside opens into it.
const SILL: Mm = 300.0;
/// So far outside the face of the wall the ground is looked at.
const BESIDE: Mm = 100.0;

/// W0565, on ground that falls: on level ground a window of a cellar has a well in front of it.
fn buried(p: &Project, g: &Geometry, warn: &mut Warn) {
    if p.lie().is_none() {
        return;
    }
    let faces = outward(p, g);
    for (i, (e, it)) in p.elements.iter().zip(&g.items).enumerate() {
        let name = match &e.data {
            ElementData::Door(d) => &d.wall,
            ElementData::Window(w) if w.lies.is_none() => &w.wall,
            _ => continue,
        };
        let mut on = p.numbered_on(&e.level);
        let host = on.find(|(_, x)| x.name == *name && matches!(x.data, ElementData::Wall(_)));
        let host = host.map(|x| x.0);
        let Some((w, left)) = host.and_then(|w| Some((w, faces[w]?))) else {
            continue;
        };
        let ElementData::Wall(wall) = &p.elements[w].data else {
            continue;
        };
        let (Some(line), Some(s)) = (p.wall_track(&wall.path), it.solids.first()) else {
            continue;
        };
        let off = crate::width(p, w) / 2.0 + BESIDE;
        let u = line.local(middle(&ring(s))).0;
        let at = line.at(u, if left { off } else { -off }).0;
        // a court or a ramp down to it
        let floor = p.level(&e.level).map_or(s.z0, |l| l.elevation);
        let dug = g.items.iter().any(|x| match (&x.slope, x.kind) {
            (Some(r), Kind::Ramp) => inside(at, &r.outline()),
            (_, Kind::Slab) => {
                let near = |s: &&Prism| (s.z1 - floor).abs() < NEAR;
                x.solids.iter().filter(near).any(|s| inside(at, &ring(s)))
            }
            _ => false,
        });
        let deep = p.earth_at(at) - s.z0;
        let most = match e.kind() {
            Kind::Door => SILL,
            _ => 0.0,
        };
        if dug || deep <= most + TOUCH {
            continue;
        }
        let msg = format!(
            "{} opens into the ground: its sill is {:.0} mm under it",
            p.elements[i].id(),
            deep
        );
        let hint = "put it where the ground is lower, or a floor in front of it for a court";
        warn(i, "W0565", msg, hint);
    }
}

fn proud(p: &Project, g: &Geometry, warn: &mut Warn) {
    let faces = outward(p, g);
    let mut found: BTreeMap<(&str, &str, i64), Vec<usize>> = BTreeMap::new();
    let columns: Vec<usize> = (0..g.items.len())
        .filter(|&i| g.items[i].kind == Kind::Column && g.items[i].rake.is_none())
        .collect();
    for (i, e) in p.elements.iter().enumerate() {
        let (ElementData::Wall(w), Some(left)) = (&e.data, faces[i]) else {
            continue;
        };
        let (Some(t), Some(line)) = (p.types.wall.get(&w.wall_type), p.wall_track(&w.path)) else {
            continue;
        };
        if t.curtain.is_some() || p.types.glass(&t.material) {
            continue;
        }
        let half = t.thickness / 2.0;
        let Some(body) = g.items[i].solids.first() else {
            continue;
        };
        for &c in columns.iter().filter(|&&c| p.elements[c].level == e.level) {
            let Some(s) = g.items[c].solids.first() else {
                continue;
            };
            let [along, across] = extent(s, &line);
            let (out, in_) = match left {
                true => (across.1, across.0),
                false => (-across.0, -across.1),
            };
            // in the wall, not beside it, and somewhere on its way
            let there = in_ < half && along.1 > TOUCH && along.0 < line.length() - TOUCH;
            let both = s.z1.min(body.z1) - s.z0.max(body.z0) > NEAR / 2.0;
            let by = out - half;
            if there && both && by > 1.0 && by < PROUD {
                let ty = p.elements[c].type_name().unwrap_or_default();
                let all = found
                    .entry((ty, w.wall_type.as_str(), by.round() as i64))
                    .or_default();
                if !all.contains(&c) {
                    all.push(c);
                }
            }
        }
    }
    for ((column, wall, by), all) in found {
        let msg = format!(
            "{} of type {column} stand {by} mm proud of the outside of wall {wall}: {}",
            many(all.len(), Kind::Column),
            named(p, &all)
        );
        let now = p.types.wall.get(wall).map_or(0.0, |t| t.thickness);
        let hint = format!(
            "wall {:.0} thick or a column as much slimmer is flush; {PROUD:.0} mm and more is taken as meant",
            now + 2.0 * by as f64
        );
        warn(all[0], "W0537", msg, &hint);
    }
}

fn beams(p: &Project, g: &Geometry, warn: &mut Warn) {
    // columns under the beams of a level: those whose head is in the beam
    let mut found: BTreeMap<(&str, &str), Vec<usize>> = BTreeMap::new();
    let columns: Vec<(usize, &Prism)> = (g.items.iter().enumerate())
        .filter(|(_, it)| it.kind == Kind::Column && it.rake.is_none())
        .filter_map(|(i, it)| Some((i, it.solids.first()?)))
        .collect();
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Beam(b) = &e.data else {
            continue;
        };
        let (Some(line), Some(s)) = (p.beam_track(b), g.items[i].solids.first()) else {
            continue;
        };
        if line.arc.is_some() {
            continue;
        }
        let half = crate::width(p, i) / 2.0;
        for (c, post) in &columns {
            if post.z1 < s.z0 - TOUCH || post.z0 > s.z0 - TOUCH {
                continue;
            }
            let [along, across] = extent(post, &line);
            let mid = (along.0 + along.1) / 2.0;
            let on = across.0 < 0.0 && across.1 > 0.0;
            if on && mid > -TOUCH && mid < line.length() + TOUCH {
                let wide = across.1 - across.0;
                if 2.0 * half > wide + (s.z1 - s.z0) + TOUCH {
                    let of = |i: usize| p.elements[i].type_name().unwrap_or_default();
                    let all = found.entry((of(i), of(*c))).or_default();
                    if !all.contains(&i) {
                        all.push(i);
                    }
                }
            }
        }
    }
    for ((beam, column), all) in found {
        let msg = format!(
            "{} of type {beam} are far wider than column {column} under them: {}",
            many(all.len(), Kind::Beam),
            named(p, &all)
        );
        let hint = "make the beam narrower or the column wider: most of the beam misses it";
        warn(all[0], "W0538", msg, hint);
    }
}
