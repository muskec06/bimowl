// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Persons on their way out: how many of each level go to which exit, whether its exits are wide enough
//! for them, how many there are and how far apart, and who goes where when one is lost.
//!
//! On a level with doors to the outside these are the exits; elsewhere the stairs towards the ground
//! are. People stand evenly in their rooms and take the nearest. Widths are those of door types and stairs as written. No smoke, no
//! speed of people, no word on whether a stair is protected: a count for an early plan (D-009).

use crate::access::{OUT, Raster, SHUT, paint};
use crate::ways::{Exit, foots, walk};
use bimowl_core::diag::Diagnostic;
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Mm, Point2, Project};
use bimowl_geom::Geometry;

/// People go in files of this width.
pub const FILE: Mm = 500.0;

/// One exit of a level.
#[derive(Debug, Clone, PartialEq)]
pub struct Out {
    /// The door or stair, as a place in `Project::elements`.
    pub element: usize,
    pub width: Mm,
    /// Persons for whom it is the nearest.
    pub takes: f64,
    /// Persons it can take by the rules, if one says so.
    pub carries: Option<f64>,
    pub at: Point2,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Floor {
    pub level: String,
    /// By the `people` lines.
    pub persons: f64,
    /// Uses of rooms no line counts.
    pub uncounted: Vec<String>,
    /// Persons that no way leads out from.
    pub lost: f64,
    pub outs: Vec<Out>,
    /// What each other exit takes when one is gone: for each of `outs` the most any takes without it.
    pub without: Vec<f64>,
    /// The two exits farthest from each other, straight, and the diagonal of the corridors (without any,
    /// of the rooms).
    pub apart: Option<(Mm, Mm)>,
    /// Whether its exits are doors to the outside.
    pub ground: bool,
}

/// Doors to the outside with a cell of the ground before them.
fn doors(p: &Project, level: &str, r: &Raster) -> Vec<(usize, Mm, Exit)> {
    let mut out = Vec::new();
    for (i, e) in p.numbered_on(level) {
        let ElementData::Door(d) = &e.data else {
            continue;
        };
        let host = p.numbered_on(level).find(|(_, w)| w.name == d.wall);
        let Some((ElementData::Wall(w), t)) = host
            .map(|(_, w)| &w.data)
            .zip(p.types.door.get(&d.door_type))
        else {
            continue;
        };
        let (Some(line), Some(wall)) = (p.wall_track(&w.path), p.types.wall.get(&w.wall_type))
        else {
            continue;
        };
        let off = wall.thickness / 2.0 + r.cell * 2.0;
        let side = |by: Mm| {
            let q = line.at(d.at + t.width / 2.0, by * off).0;
            r.at(q).filter(|c| r.v[*c] != SHUT)
        };
        let is_out = |c: Option<usize>| c.is_some_and(|c| r.v[c] == OUT);
        let (a, b) = (side(1.0), side(-1.0));
        let cell = match (is_out(a), is_out(b)) {
            (true, false) => a,
            (false, true) => b,
            _ => continue,
        };
        out.push((
            i,
            t.width,
            Exit {
                name: e.name.clone(),
                cells: cell.into_iter().collect(),
            },
        ));
    }
    out
}

/// A rule for exits by what it is of, for the uses of a level: the strictest of those that name one of
/// them, else that for all.
fn rule(p: &Project, of: &str, uses: &[&str], persons: f64) -> Option<(f64, String)> {
    let least = matches!(of, "count" | "apart");
    let pick = |own: bool| {
        let all = p.exits.iter().filter(|x| x.of == of && persons >= x.from);
        let all = all.filter(|x| match own {
            true => x.uses.iter().any(|u| uses.contains(&u.as_str())),
            false => x.uses.is_empty(),
        });
        all.reduce(|a, b| match (a.value < b.value) == least {
            true => b,
            false => a,
        })
    };
    let x = pick(true).or_else(|| pick(false))?;
    let usage = x.uses.iter().find(|u| uses.contains(&u.as_str()));
    Some((x.value, p.by(&x.measure(), usage.map_or("", |u| u))))
}

fn far(a: Point2, b: Point2) -> Mm {
    (a.x - b.x).hypotenuse(a.y - b.y)
}

type Seen = (Raster, Vec<Vec<usize>>, Vec<Vec<Mm>>);

pub fn floors(p: &Project, g: &Geometry) -> Vec<Floor> {
    let ground = p.ground().map_or(0.0, |l| l.elevation);
    let mut all = Vec::new();
    let mut last: Option<Seen> = None;
    for l in &p.levels {
        let rooms: Vec<(usize, &str)> = (p.numbered_on(&l.name))
            .filter_map(|(i, e)| match &e.data {
                ElementData::Space(s) if !s.massing && !g.items[i].solids.is_empty() => {
                    Some((i, s.usage.as_str()))
                }
                _ => None,
            })
            .collect();
        let ids: Vec<usize> = rooms.iter().map(|r| r.0).collect();
        let Some(r) = paint(p, g, &l.name, l.elevation, &ids, true).filter(|_| !ids.is_empty())
        else {
            continue;
        };
        let mut exits = doors(p, &l.name, &r);
        let outside = !exits.is_empty();
        if !outside {
            for (i, e) in p.elements.iter().enumerate() {
                let ElementData::Stair(s) = &e.data else {
                    continue;
                };
                let down = s.to_level == l.name && l.elevation > ground;
                let up = e.level == l.name && l.elevation < ground;
                if !down && !up {
                    continue;
                }
                let cells = foots(p, e, s, &l.name, &r);
                if !cells.is_empty() {
                    let name = e.name.clone();
                    exits.push((i, s.width, Exit { name, cells }));
                }
            }
        }
        // the way of every cell to each exit
        let lines: Vec<Vec<usize>> = exits.iter().map(|e| e.2.cells.clone()).collect();
        let ways = match last.take() {
            Some((a, b, ways)) if a.v == r.v && a.nx == r.nx && b == lines => ways,
            _ => (lines.iter())
                .map(|c| {
                    walk(&r, std::slice::from_ref(c))
                        .iter()
                        .map(|w| w.far)
                        .collect()
                })
                .collect(),
        };
        let mut floor = Floor {
            level: l.name.clone(),
            persons: 0.0,
            uncounted: Vec::new(),
            lost: 0.0,
            outs: Vec::new(),
            without: Vec::new(),
            apart: None,
            ground: outside,
        };
        // persons of each room, spread over it
        let mut people: Vec<(f64, Vec<usize>)> = Vec::new();
        for (i, usage) in &rooms {
            let Some(n) = crate::people::persons(p, g, *i, usage) else {
                let usage = (*usage).to_string();
                if !floor.uncounted.contains(&usage) {
                    floor.uncounted.push(usage);
                }
                continue;
            };
            floor.persons += n;
            let cells: Vec<usize> = (g.items[*i].solids.iter())
                .flat_map(|s| r.within(&crate::access::ring(s)))
                .filter(|c| !matches!(r.v[*c], SHUT | OUT))
                .collect();
            people.push((n, cells));
        }
        // from each place to the nearest; without one of them to the nearest of the others
        let split = |gone: Option<usize>| {
            let mut takes = vec![0.0; exits.len()];
            let mut lost = 0.0;
            for (n, cells) in &people {
                let mut to = vec![0usize; exits.len()];
                for c in cells {
                    let left = ways.iter().enumerate();
                    let left = left.filter(|(k, w)| Some(*k) != gone && w[*c] < Mm::MAX);
                    if let Some((k, _)) = left.min_by(|a, b| a.1[*c].total_cmp(&b.1[*c])) {
                        to[k] += 1;
                    }
                }
                // corners behind a piece of wall that nobody gets to are not people
                let reached: usize = to.iter().sum();
                if reached == 0 {
                    lost += n;
                    continue;
                }
                let one = n / reached as f64;
                for (k, m) in to.into_iter().enumerate() {
                    takes[k] += one * m as f64;
                }
            }
            (takes, lost)
        };
        let (takes, lost) = split(None);
        floor.lost = lost;
        let uses: Vec<&str> = rooms.iter().map(|r| r.1).collect();
        for (k, (i, width, e)) in exits.iter().enumerate() {
            let of = if outside { "door" } else { "stair" };
            let each = rule(p, of, &uses, floor.persons);
            let mid = e.cells.get(e.cells.len() / 2).map(|c| r.middle(*c));
            floor.outs.push(Out {
                element: *i,
                width: *width,
                takes: takes[k],
                carries: each.map(|(n, _)| n * width / FILE),
                at: mid.unwrap_or_default(),
            });
        }
        if exits.len() > 1 {
            floor.without = (0..exits.len())
                .map(|k| split(Some(k)).0.into_iter().fold(0.0, f64::max))
                .collect();
            let most = floor.outs.iter().enumerate().flat_map(|(k, a)| {
                let rest = floor.outs[k + 1..].iter();
                rest.map(|b| far(a.at, b.at)).collect::<Vec<_>>()
            });
            let most = most.fold(0.0, Mm::max);
            let halls = rooms.iter().filter(|r| r.1 == "corridor").count();
            let of = rooms.iter().filter(|r| halls == 0 || r.1 == "corridor");
            let points: Vec<Point2> = of
                .flat_map(|(i, _)| &g.items[*i].solids)
                .flat_map(crate::access::ring)
                .collect();
            let span = |f: fn(&Point2) -> Mm| {
                let v = points.iter().map(f);
                let (a, b) = v.fold((Mm::MAX, Mm::MIN), |m, x| (m.0.min(x), m.1.max(x)));
                b - a
            };
            let wide = span(|q| q.x).hypotenuse(span(|q| q.y));
            floor.apart = Some((most, wide));
        }
        all.push(floor);
        last = Some((r, lines, ways));
    }
    all
}

/// What a level lacks by the rules: exits, width, distance between them.
pub fn faults(p: &Project, f: &Floor) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let uses: Vec<&str> = (p.numbered_on(&f.level))
        .filter_map(|(_, e)| match &e.data {
            ElementData::Space(s) => Some(s.usage.as_str()),
            _ => None,
        })
        .collect();
    let n = f.persons;
    let what = if f.ground { "door" } else { "stair" };
    if let Some((min, by)) = rule(p, "count", &uses, n)
        && (f.outs.len() as f64) < min
    {
        out.push((
            format!("{} exits for {n:.0} persons (min {min}{by})", f.outs.len()),
            format!("another {what}, away from the first"),
        ));
    }
    if let Some((each, by)) = rule(p, what, &uses, n)
        && !f.outs.is_empty()
    {
        let wide: Mm = f.outs.iter().map(|o| o.width).sum();
        let carries = each * wide / FILE;
        if n > carries + 1e-6 {
            out.push((
                format!(
                    "{wide:.0} mm of exits for {n:.0} persons, {:.0} needed ({each} persons for 500 mm{by})",
                    n / each * FILE
                ),
                format!("a wider {what} or another"),
            ));
        }
    }
    if let (Some((min, by)), Some((far, wide))) = (rule(p, "apart", &uses, n), f.apart)
        && far < min * wide
    {
        out.push((
            format!(
                "exits at most {:.1} m from each other, {:.2} of the diagonal of {:.1} m (min {min}{by})",
                far / 1e3,
                far / wide,
                wide / 1e3
            ),
            "one fire would close both: move one to the other end".into(),
        ));
    }
    out
}

/// W0611: a level whose exits are too few, too narrow or too close; levels alike once.
pub fn warnings(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    if p.exits.is_empty() || p.people.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<(String, String, Vec<Floor>)> = Vec::new();
    for f in floors(p, g) {
        for (msg, hint) in faults(p, &f) {
            match out.iter_mut().find(|x| x.0 == msg) {
                Some(x) => x.2.push(f.clone()),
                None => out.push((msg, hint, vec![f.clone()])),
            }
        }
    }
    let one = |(msg, hint, on): (String, String, Vec<Floor>)| {
        let first = &on[0];
        let at = first.outs.first().map(|o| o.element);
        let room = || p.numbered_on(&first.level).next().map(|x| x.0);
        let (file, line, col) = origins.get(at.or_else(room)?)?;
        let more = match on.len() {
            1 => String::new(),
            n => format!(" (x{n})"),
        };
        let msg = format!("{}: {msg}{more}", first.level);
        Some(Diagnostic::warning(file, *line, *col, "W0611", msg).with_hint(&hint))
    };
    out.into_iter().filter_map(one).collect()
}
