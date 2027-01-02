// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A small house over a stair that comes out on a flat roof: walls as those of the storey below, a door to
//! the roof where one arrives, and its own roof on a level that is no storey (`stairhead`).

use crate::hints::{self, Lines};
use crate::lay::near;
use crate::mend::{self, Rect, SIDES};
use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project};
use bimowl_geom::Geometry;

/// From the flat roof to the top of the roof of the house.
const HIGH: Mm = 2700.0;
/// Before its door one stands.
const STEP: Mm = 600.0;
/// Of its roof over its walls.
const MARGIN: Mm = 200.0;
/// Walls lower than this are a parapet.
const DOOR: Mm = 2000.0;
/// Floor before the first step that a door can stand at.
const FLOOR: Mm = 900.0;

/// The model with the house in its best place, and what `check` says then.
pub struct House {
    pub lines: Lines,
    pub warnings: Vec<Diagnostic>,
    /// The stair and the level it comes out on.
    pub told: String,
}

/// The line of a grid point a little off it: `C/2+(-125,300)`.
fn point(p: &Project, x: Mm, y: Mm) -> Option<String> {
    let (a, b) = (near(&p.grid.x, x)?, near(&p.grid.y, y)?);
    let (dx, dy) = ((x - a.position).round(), (y - b.position).round());
    Some(match dx == 0.0 && dy == 0.0 {
        true => format!("{}/{}", a.name, b.name),
        false => format!("{}/{}+({dx:.0},{dy:.0})", a.name, b.name),
    })
}

/// A house over every stair that comes out on the flat roof in the rain; why there is none where there is none.
/// `None`: no stair does.
pub fn over(
    path: &str,
    p: &Project,
    g: &Geometry,
    lines: &Lines,
    entry: &str,
) -> Option<Result<House, String>> {
    let mut done: Option<House> = None;
    let (mut seen, mut why): (Vec<String>, Vec<String>) = (vec![], vec![]);
    let mut at = (one(path, (p, g), lines, entry, &seen), lines.clone());
    while let Some((id, built)) = at.0.take() {
        match built {
            Ok(mut h) => {
                h.told = match done {
                    Some(d) => format!("{}; {}", d.told, h.told),
                    None => h.told,
                };
                at.1 = h.lines.clone();
                done = Some(h);
            }
            Err(w) => why.push(w),
        }
        seen.push(id);
        let mut m = hints::model(path, &at.1);
        let Some(p) = m.project.take() else { break };
        let g = m.geometry(&p);
        at.0 = one(path, (&p, &g), &at.1, entry, &seen);
    }
    match done {
        Some(mut h) => {
            why.iter().for_each(|w| h.told = format!("{}; {w}", h.told));
            Some(Ok(h))
        }
        None if why.is_empty() => None,
        None => Some(Err(why.join("; "))),
    }
}

/// The next stair in the rain but for those seen already: its house, or why it has none.
fn one(
    path: &str,
    (p, g): (&Project, &Geometry),
    lines: &Lines,
    entry: &str,
    seen: &[String],
) -> Option<(String, Result<House, String>)> {
    let said = |i: &usize| seen.contains(&p.elements[*i].id().to_string());
    let stair = bimowl_lint::in_rain(p, g).into_iter().find(|i| !said(i))?;
    let id = p.elements[stair].id().to_string();
    let built = build(path, (p, g), lines, entry, stair);
    let none = || Err(format!("{id}: no house over it: not understood"));
    Some((id.clone(), built.unwrap_or_else(none)))
}

fn build(
    path: &str,
    (p, g): (&Project, &Geometry),
    lines: &Lines,
    entry: &str,
    stair: usize,
) -> Option<Result<House, String>> {
    let e = &p.elements[stair];
    let roof = p.own_levels().next_back()?;
    // the roof of a house that is there already
    let head_level = p.levels.iter().find(|l| l.stairhead);
    let id = e.id();
    let none = |why: &str| Some(Err(format!("{id}: no house over it: {why}")));
    let middle = Rect::of(&mend::outline(g.items.get(stair)?))?.middle();
    let Some(well) = mend::well(p, g, &e.level, middle) else {
        return none("no walls stand round it on the storey below");
    };
    let ElementData::Wall(w) = &p.elements[well.walls[0]].data else {
        return None;
    };
    let wall = &w.wall_type;
    let thick = p.types.wall.get(wall)?.thickness;
    // the roof round it, for its slab
    let slab = p.elements_on(&roof.name).find_map(|e| match &e.data {
        ElementData::Slab(s) if !s.balcony && s.pitch.is_none() => Some(s.slab_type.clone()),
        _ => None,
    });
    let Some(slab) = slab else {
        return none("the roof is not flat");
    };
    // the hole it comes out of
    let holes = (p.elements.iter().zip(&g.items))
        .filter(|(e, _)| e.level == roof.name && e.kind() == Kind::Opening);
    let hole = holes
        .filter_map(|(_, i)| Rect::of(&mend::outline(i)))
        .find(|r| {
            r.holds(&Rect {
                lo: middle,
                hi: middle,
            })
        });
    let Some(hole) = hole else {
        return none("there is no hole in the roof");
    };
    // walls that stand there already, as high as a door: only their roof is missing
    let stands = mend::well(p, g, &roof.name, middle).filter(|w| {
        let high = |i: &usize| {
            g.items[*i]
                .solids
                .iter()
                .map(|s| s.z1)
                .fold(Mm::MIN, Mm::max)
        };
        w.walls.iter().all(|i| high(i) >= roof.elevation + DOOR)
    });
    let ready = stands.is_some();
    let well = stands.unwrap_or(well);
    let own_height = well.walls.iter().find_map(|i| match &p.elements[*i].data {
        ElementData::Wall(w) if ready => w.height,
        _ => None,
    });
    let head = match own_height {
        Some(h) => h + p.types.slab.get(&slab).map_or(200.0, |t| t.thickness),
        None => HIGH,
    };
    // between the walls, and the lines they stand on
    let (clear, on) = (well.clear, well.clear.wider(thick / 2.0));
    let (Some(a), Some(b)) = (point(p, on.lo.x, on.lo.y), point(p, on.hi.x, on.hi.y)) else {
        return none("there are no axes");
    };
    // a house right beside it shares its roof
    let shared = head_level.and_then(|l| {
        let roofs = (p.elements.iter().zip(&g.items))
            .filter(|(e, _)| e.level == l.name && e.kind() == Kind::Slab);
        roofs
            .filter_map(|(e, i)| {
                let r = Rect::of(&mend::outline(i))?.wider(-MARGIN);
                let both = Rect {
                    lo: Point2::new(r.lo.x.min(on.lo.x), r.lo.y.min(on.lo.y)),
                    hi: Point2::new(r.hi.x.max(on.hi.x), r.hi.y.max(on.hi.y)),
                };
                let apart = [
                    on.lo.x - r.hi.x,
                    r.lo.x - on.hi.x,
                    on.lo.y - r.hi.y,
                    r.lo.y - on.hi.y,
                ];
                let near = apart.iter().all(|d| *d < 2.0 * MARGIN);
                let a = point(p, both.lo.x, both.lo.y)?;
                let b = point(p, both.hi.x, both.hi.y)?;
                let new = format!(
                    "  slab {slab} within {a} .. {b} margin {MARGIN} as {}",
                    e.name
                );
                near.then(|| {
                    (
                        format!("  slab {slab} within {} margin {MARGIN}", e.name),
                        new,
                    )
                })
            })
            .next()
    });
    let texts = lines.texts();
    let begins = |h: &str| {
        texts
            .values()
            .flat_map(|t| t.lines())
            .any(|l| l.starts_with(h))
    };
    let free = |want: &str, head: &str| {
        let mut all = (1..).map(|n| {
            if n == 1 {
                want.to_string()
            } else {
                format!("{want}{n}")
            }
        });
        all.find(|n| !begins(&format!("{head} {n} ")))
            .unwrap_or_default()
    };
    let room = free("stairhouse", "region");
    let top = head_level.map_or_else(|| free("HT", "level"), |l| l.name.clone());
    let doors = p
        .types
        .door
        .iter()
        .filter(|(_, d)| (900.0..=1200.0).contains(&d.width) && d.height >= 2000.0);
    let door = doors.min_by(|a, b| {
        (a.1.width, a.1.height)
            .partial_cmp(&(b.1.width, b.1.height))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let (door, wide, own) = match door {
        Some((n, d)) => (n.clone(), d.width, None),
        None => (
            "D100".to_string(),
            1000.0,
            Some("type door D100 size 1000x2100".to_string()),
        ),
    };
    // houses that stand on the roof, and those of the other stairs
    let mut busy: Vec<Rect> = (p.elements.iter().zip(&g.items))
        .filter(|(e, _)| head_level.is_some_and(|l| l.name == e.level) && e.kind() == Kind::Slab)
        .filter_map(|(_, i)| Rect::of(&mend::outline(i)))
        .collect();
    for i in bimowl_lint::in_rain(p, g)
        .into_iter()
        .filter(|i| *i != stair)
    {
        let at = Rect::of(&mend::outline(&g.items[i])).map(|r| r.middle());
        let well = at.and_then(|q| mend::well(p, g, &p.elements[i].level, q));
        busy.extend(well.map(|w| w.clear.wider(thick)));
    }
    let mut ways = vec![];
    for (k, (_, x, up)) in SIDES.into_iter().enumerate() {
        let ((lo, hi), (c, d)) = clear.along(x);
        let ((h0, h1), (q0, q1)) = hole.along(x);
        // floor between this wall and the hole, or beside the hole along the wall
        let before = if up { hi - h1 } else { h0 - lo };
        let mut at = vec![];
        if before >= FLOOR {
            at.push(f64::midpoint(c, d));
        }
        for (from, to) in [(c, q0), (q1, d)] {
            if to - from >= FLOOR.max(wide) {
                at.push(f64::midpoint(from, to));
            }
        }
        // a loop goes round from the south-west corner against the clock: south, east, north, west
        let (((_, _), (e0, e1)), n) = (on.along(x), LOOP[k]);
        let back = n > 2;
        for m in at {
            // one steps out onto the roof there, not into the next house
            let out = if up {
                hi + thick + STEP
            } else {
                lo - thick - STEP
            };
            let q = if x {
                Point2::new(out, m)
            } else {
                Point2::new(m, out)
            };
            if busy.iter().any(|r| r.holds(&Rect { lo: q, hi: q })) {
                continue;
            }
            let from = if back { e1 - m } else { m - e0 } - wide / 2.0;
            ways.push(format!(
                "  door {door} in {room}.{n} at {:.0} into outside",
                from.round()
            ));
        }
    }
    if ready {
        ways = vec![String::new()];
    }
    let end = lines.len(entry)?;
    let put = |way: &String| {
        let mut block = vec![String::new(), format!("# a house over {id}")];
        block.push(format!(
            "region {room} within {a} .. {b}   # the walls of the stair"
        ));
        if head_level.is_none() {
            let z = roof.elevation + head;
            block.push(format!("level {top} at {z:.0} stairhead"));
        }
        block.extend(own.clone().filter(|_| !ready));
        if !ready {
            block.extend([
                format!("override {}", roof.name),
                format!("  wall {wall} loop {room} as {room}"),
                way.clone(),
            ]);
        }
        let mut new = lines.clone();
        let one = shared
            .as_ref()
            .is_some_and(|(old, one)| new.swap(|l| l.trim_end() == old, |_| Some(one.clone())));
        if !one {
            block.extend([
                format!("override {top}"),
                format!("  slab {slab} within {room} margin {MARGIN}"),
            ]);
        }
        new.add(entry, end, &block);
        new
    };
    let all: Vec<Lines> = ways.iter().map(put).collect();
    let warned = hints::all_warnings(path, &all);
    let wrong = all.iter().find_map(|l| hints::error(path, l));
    let good = all
        .into_iter()
        .zip(warned)
        .filter_map(|(l, w)| Some((l, w?)));
    let Some((lines, warnings)) = good.min_by_key(|(_, w)| w.len()) else {
        return none(&wrong.unwrap_or_else(|| "no floor beside its hole for a door".to_string()));
    };
    Some(Ok(House {
        lines,
        warnings,
        told: match ready {
            true => format!(
                "{id} comes out between walls on {}: a roof over them on {top}, a level no brief counts",
                roof.name
            ),
            false => format!(
                "{id} comes out on {} in a house of its own, its roof on {top}, a level no brief counts",
                roof.name
            ),
        },
    }))
}

/// The wall of a loop on each side of `SIDES`: north, south, east, west.
const LOOP: [u8; 4] = [3, 1, 2, 4];
