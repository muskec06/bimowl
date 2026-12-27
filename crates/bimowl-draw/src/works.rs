// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The plan of the works on a building that stands (D-184): what stands in black and grey, what
//! comes down in yellow with a dashed edge, what is new in red.

use crate::{CUT, Drawing, Paper, Shape, area, bends, centroid, drawn, labels, len, sub};
use crate::{TEXT, foot, merged_outline, say, svg};
use bimowl_changes::works;
use bimowl_core::model::{self, Arc, Kind, Point2, Project};
use bimowl_geom::Geometry;
use bimowl_geom::poly::{both, without};
use std::collections::{BTreeMap, HashMap};

/// Layers of what comes down and of what is new; drawings without works have none of them.
pub const LAYERS: [&str; 4] = ["A-DEMO-HATCH", "A-NEWW-HATCH", "A-DEMO", "A-NEWW"];
const DOWN: (&str, &str) = (LAYERS[0], LAYERS[2]);
const NEW: (&str, &str) = (LAYERS[1], LAYERS[3]);

/// The works of a model, and the geometry of its other state.
#[derive(Debug)]
pub struct Worked {
    w: works::Works,
    other: Geometry,
}

impl Worked {
    /// `None` if the model has no works.
    pub fn of(p: &Project, g: &Geometry) -> Option<Worked> {
        let (model::Works::Before(x) | model::Works::After(x)) = p.works.as_deref()?;
        Some(Worked {
            w: works::of(p, g)?,
            other: bimowl_geom::build(x),
        })
    }

    /// The state before and the one after.
    fn states<'a>(
        &'a self,
        p: &'a Project,
        g: &'a Geometry,
    ) -> Option<[(&'a Project, &'a Geometry); 2]> {
        Some(match p.works.as_deref()? {
            model::Works::Before(x) => [(x, &self.other), (p, g)],
            model::Works::After(x) => [(p, g), (x, &self.other)],
        })
    }

    /// Levels of the state after on which something comes down or is new.
    pub fn levels(&self, p: &Project, g: &Geometry) -> Vec<String> {
        let Some([(b, _), (a, _)]) = self.states(p, g) else {
            return Vec::new();
        };
        let touched = |p: &Project, share: &[f64]| -> Vec<String> {
            let some = p.elements.iter().zip(share);
            let some = some.filter(|(e, v)| **v > 0.0 && e.kind() != Kind::Space);
            some.map(|(e, _)| e.level.clone()).collect()
        };
        let (down, new) = (touched(b, &self.w.down), touched(a, &self.w.new));
        let has = |l: &&model::Level| {
            new.contains(&l.name) || level_of(b, l).is_some_and(|x| down.contains(&x.name))
        };
        a.levels
            .iter()
            .filter(has)
            .map(|l| l.name.clone())
            .collect()
    }
}

/// The level of `p` that is where `l` of the other state is.
fn level_of<'a>(p: &'a Project, l: &model::Level) -> Option<&'a model::Level> {
    let near = |x: &&model::Level| (x.elevation - l.elevation).abs() < 1.0 && x.part == l.part;
    p.levels.iter().find(near).or_else(|| p.level(&l.name))
}

fn turned(mut ring: Vec<Point2>) -> Vec<Point2> {
    if area(&ring) < 0.0 {
        ring.reverse();
    }
    ring
}

/// `ring` without all of `others`, in pieces that can be seen; and what they have in common.
fn split(ring: &[Point2], others: &[&Vec<Point2>]) -> (Vec<Vec<Point2>>, Vec<Vec<Point2>>) {
    const SEEN: f64 = 500.0; // mm2
    let mut rest = vec![ring.to_vec()];
    for o in others {
        rest = rest.iter().flat_map(|r| without(r, o)).collect();
    }
    let common = others.iter().map(|o| both(ring, o));
    let seen = |r: &Vec<Point2>| r.len() > 2 && area(r).abs() > SEEN;
    (
        rest.into_iter().filter(seen).collect(),
        common.filter(seen).collect(),
    )
}

/// Pieces of cut walls: filled, with a line round them.
fn walls(
    d: &mut Drawing,
    (fill, line): (&'static str, &'static str),
    rings: &[Vec<Point2>],
    arcs: &[Arc],
) {
    for r in rings {
        d.push(fill, None, Shape::Hatch(r.clone(), "works".into()));
    }
    let (lines, round) = bends(merged_outline(rings), arcs);
    for (a, b) in lines {
        d.push(line, None, Shape::Line(a, b));
    }
    for (o, r, from, to) in round {
        d.push(line, None, Shape::Arc(o, r, from, to));
    }
}

/// Whether two lines or outlines are the same.
fn same(a: &Shape, b: &Shape) -> bool {
    let near = |a: &Point2, b: &Point2| len(sub(*a, *b)) < 1.0;
    match (a, b) {
        (Shape::Line(a, b), Shape::Line(c, d)) => near(a, c) && near(b, d),
        (Shape::Polygon(a), Shape::Polygon(b)) => {
            a.len() == b.len() && a.iter().all(|p| b.iter().any(|q| near(p, q)))
        }
        _ => a == b,
    }
}

/// The plan of `level` with the works on it.
pub(crate) fn plan(
    p: &Project,
    g: &Geometry,
    worked: &Worked,
    level: &str,
    paper: &Paper,
) -> Option<Drawing> {
    let [(bp, bg), (ap, ag)] = worked.states(p, g)?;
    let l = ap.level(level)?;
    let after = drawn(ap, ag, level, CUT, false, paper)?;
    let before = level_of(bp, l).and_then(|x| drawn(bp, bg, &x.name, CUT, false, paper));
    let before = before.unwrap_or_default();
    let shares = |p: &Project, v: &[f64]| -> HashMap<String, (Kind, f64)> {
        let all = p.elements.iter().zip(v);
        all.map(|(e, v)| (e.id().to_string(), (e.kind(), *v)))
            .collect()
    };
    let (new, down) = (shares(ap, &worked.w.new), shares(bp, &worked.w.down));
    let mut d = Drawing {
        title: say::say(&ap.language, "{0} works {1}", &[&ap.name, level]),
        prims: Vec::new(),
        arcs: after.arcs.iter().chain(&before.arcs).copied().collect(),
        ..after.clone()
    };

    // walls at the height of the cut, by piece
    type Cut = (f64, Vec<Point2>);
    let cut = |x: &Drawing, share: &HashMap<String, (Kind, f64)>| -> Vec<Cut> {
        let all = x.prims.iter().filter(|q| q.layer == "A-WALL-HATCH");
        all.filter_map(|q| match (&q.shape, q.id.as_ref()) {
            (Shape::Hatch(ring, _), Some(id)) => {
                Some((share.get(id).map_or(0.0, |x| x.1), turned(ring.clone())))
            }
            _ => None,
        })
        .collect()
    };
    let (was, is) = (cut(&before, &down), cut(&after, &new));
    let stays = |all: &'_ [Cut]| -> Vec<Vec<Point2>> {
        let all = all.iter().filter(|x| x.0 < 1.0);
        all.map(|x| x.1.clone()).collect()
    };
    let (kept_was, kept_is) = (stays(&was), stays(&is));
    let pieces = |all: &[Cut], others: &[Vec<Point2>]| {
        let (mut moved, mut stands) = (Vec::new(), Vec::new());
        for (v, ring) in all {
            if *v == 0.0 {
                stands.push(ring.clone());
            } else if *v == 1.0 {
                moved.push(ring.clone());
            } else {
                let (rest, common) = split(ring, &others.iter().collect::<Vec<_>>());
                moved.extend(rest);
                stands.extend(common);
            }
        }
        (moved, stands)
    };
    let (gone, _) = pieces(&was, &kept_is);
    let (built, stands) = pieces(&is, &kept_was);
    let arcs = d.arcs.clone();
    walls(&mut d, DOWN, &gone, &arcs);
    walls(&mut d, NEW, &built, &arcs);
    walls(&mut d, ("A-WALL-HATCH", "A-WALL"), &stands, &arcs);

    // all else by what became of its element; of a floor that stands, its edges and holes
    const LEFT_OUT: [&str; 5] = ["A-WALL", "A-WALL-HATCH", "A-WALL-LAYR", "A-FURN", "A-DIMS"];
    let outer = |x: &Drawing| -> Vec<bool> {
        let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
        let all = x.prims.iter().map(|q| {
            let ring = q.layer == "S-SLAB-EDGE" && matches!(q.shape, Shape::Polygon(_));
            let id = q.id.as_deref().filter(|_| ring);
            id.is_some_and(|id| {
                let n = seen.entry(id).or_default();
                *n += 1;
                *n == 1
            })
        });
        all.collect()
    };
    for (now, x, other, share) in [
        (true, &after, &before, &new),
        (false, &before, &after, &down),
    ] {
        let edges: Vec<&Shape> = (other.prims.iter())
            .filter(|q| q.layer == "S-SLAB-EDGE")
            .map(|q| &q.shape)
            .collect();
        for (q, first) in x.prims.iter().zip(outer(x)) {
            if LEFT_OUT.contains(&q.layer) && !(now && q.layer == "A-DIMS") {
                continue;
            }
            let (kind, v) = match q.id.as_ref().and_then(|id| share.get(id)) {
                Some(x) => (Some(x.0), x.1),
                None => (None, 0.0),
            };
            let floor = kind == Some(Kind::Slab) && v < 1.0 && q.layer == "S-SLAB-EDGE";
            let other_edge = floor && !edges.iter().any(|e| same(e, &q.shape));
            let to = match (now, v == 1.0) {
                // a hole that is new is a piece of the floor broken out
                _ if other_edge => match now == first {
                    true => Some(NEW),
                    false => Some(DOWN),
                },
                (_, true) if matches!(kind, Some(Kind::Space | Kind::Opening)) => None,
                (true, true) => Some(NEW),
                (false, true) => Some(DOWN),
                _ => None,
            };
            let text = matches!(q.shape, Shape::Text(..));
            match to {
                Some((fill, line)) if now || !text => {
                    let layer = match (&q.shape, text) {
                        (Shape::Hatch(..), _) => fill,
                        (_, true) => q.layer,
                        _ => line,
                    };
                    d.push(layer, q.id.as_deref(), q.shape.clone());
                }
                None if now => d.push(q.layer, q.id.as_deref(), q.shape.clone()),
                _ => {}
            }
        }
    }
    key(&mut d);
    Some(d)
}

/// What the colours mean, under everything else.
fn key(d: &mut Drawing) {
    let n = svg::scale(d);
    let text = svg::text_size(TEXT, n) * n;
    let (mut x, y) = foot(d);
    let y = y - 2.0 * text;
    let of = [
        (("A-WALL-HATCH", "A-WALL"), "stands"),
        (DOWN, "comes down"),
        (NEW, "is new"),
    ];
    for ((fill, line), word) in of {
        let word = say::word(&d.language, word).to_string();
        let ring = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)];
        let ring = ring.map(|q| Point2::new(x + q.0 * text, y + q.1 * text));
        d.push(fill, None, Shape::Hatch(ring.to_vec(), "works".into()));
        d.push(line, None, Shape::Polygon(ring.to_vec()));
        let b = labels::text_box(Point2::default(), TEXT, &word, n);
        let wide = b.2 - b.0;
        let at = Point2::new(x + 2.6 * text + wide / 2.0, centroid(&ring).y);
        d.push("A-ANNO", None, Shape::Text(at, TEXT, word));
        x += 2.6 * text + wide + 2.0 * text;
    }
}
