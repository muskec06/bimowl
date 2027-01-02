// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Plans, sections and elevations of the works on a building that stands (D-184, D-193): what stands
//! in black and grey, what comes down in yellow with a dashed edge, what is new in red.

use crate::section::{self, Front, Reach, Rect};
use crate::{CUT, Drawing, Paper, Shape, area, bends, centroid, drawn, labels, len, sub};
use crate::{Prim, TEXT, foot, merged_outline, say, svg};
use bimowl_changes::works::{self, Fate, level_of, loose, lost};
use bimowl_core::model::{self, Arc, Kind, Look, Point2, Project, SectionCut};
use bimowl_geom::Geometry;
use bimowl_geom::poly::{both, without};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Layers of what comes down and of what is new, and pipes that stand; drawings without works have none of them.
pub const LAYERS: [&str; 5] = ["A-DEMO-HATCH", "A-NEWW-HATCH", "A-DEMO", "A-NEWW", PIPED];
/// Pipes that stay as they are.
const PIPED: &str = "P-PIPE-EXST";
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

    /// Levels on which something comes down or is new, from below; those that go altogether too.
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
        let kept = a.levels.iter().filter(has);
        let mut all: Vec<_> = kept.map(|l| (l.elevation, l.name.clone())).collect();
        let gone = lost(b, a).into_iter().filter(|l| down.contains(&l.0.name));
        all.extend(gone.map(|(l, name)| (l.elevation, name)));
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all.into_iter().map(|l| l.1).collect()
    }

    /// Sections and elevations on which something comes down or is new.
    pub fn upright(&self, p: &Project, g: &Geometry) -> (Vec<String>, Vec<Look>) {
        let shows = |d: Option<Drawing>| {
            // the key has two of each
            let of = |x: &&Prim| LAYERS.contains(&x.layer);
            d.is_some_and(|d| d.prims.iter().filter(of).count() > 4)
        };
        let paper = Paper::default();
        let Some([_, (a, _)]) = self.states(p, g) else {
            return (Vec::new(), Vec::new());
        };
        let names = a.sections.iter().map(|c| c.name.clone());
        let looks = Look::ALL.into_iter();
        (
            names
                .filter(|n| shows(section(p, g, self, n, &paper)))
                .collect(),
            looks
                .filter(|l| shows(elevation(p, g, self, *l, &paper)))
                .collect(),
        )
    }
}

/// Which elements there are, and how much of each comes down or is new.
type Shares = HashMap<String, (Kind, f64)>;

fn shares(p: &Project, v: &[f64]) -> Shares {
    let all = p.elements.iter().zip(v);
    all.map(|(e, v)| (e.id().to_string(), (e.kind(), *v)))
        .collect()
}

/// A piece of something, and how much of all of it comes down or is new.
type Cut = (f64, Vec<Point2>);

/// The filled pieces on `layer`.
fn cuts(x: &Drawing, layer: &str, share: &Shares) -> Vec<Cut> {
    let all = x.prims.iter().filter(|q| q.layer == layer);
    all.filter_map(|q| match (&q.shape, q.id.as_ref()) {
        (Shape::Hatch(ring, _), Some(id)) => {
            Some((share.get(id).map_or(0.0, |x| x.1), turned(ring.clone())))
        }
        _ => None,
    })
    .collect()
}

/// What of `was` comes down, what of `is` is new, and what stands.
fn sorted(was: &[Cut], is: &[Cut]) -> [Vec<Vec<Point2>>; 3] {
    let stays = |all: &[Cut]| -> Vec<Vec<Point2>> {
        let all = all.iter().filter(|x| x.0 < 1.0);
        all.map(|x| x.1.clone()).collect()
    };
    let (kept_was, kept_is) = (stays(was), stays(is));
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
    let (gone, _) = pieces(was, &kept_is);
    let (built, stands) = pieces(is, &kept_was);
    [gone, built, stands]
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
/// The plan of the works with the pipes that were found: what stands grey, what goes dashed, what is new
/// red with its sizes. `None` if none of them is on that level.
pub(crate) fn piped(
    p: &Project,
    g: &Geometry,
    worked: &Worked,
    level: &str,
    paper: &Paper,
) -> Option<Drawing> {
    let mut all = works::pipes(p, g)?;
    all.retain(|x| x.level == level);
    if all.is_empty() {
        return None;
    }
    let mut d = planned(p, g, worked, level, paper)?;
    d.title = say::say(&d.language, "{0} works on pipes {1}", &[&p.name, level]);
    // the longest piece of each size tells it
    let mut told: BTreeMap<(&str, &str), (Point2, Point2)> = BTreeMap::new();
    for x in &all {
        let layer = match x.fate {
            Fate::Stands => PIPED,
            Fate::Down => DOWN.1,
            Fate::New => NEW.1,
        };
        let [a, b] = x.line.map(|q| Point2::new(q[0], q[1]));
        if len(sub(b, a)) < 1.0 {
            d.push(layer, None, Shape::Circle(a, 30.0));
            continue;
        }
        d.push(layer, None, Shape::Line(a, b));
        if x.fate != Fate::Stands && !x.back {
            let size = x.type_name.rsplit_once('-').map_or("", |s| s.1);
            let of = told.entry((layer, size)).or_insert((a, b));
            if len(sub(of.1, of.0)) < len(sub(b, a)) {
                *of = (a, b);
            }
        }
    }
    let texts = told.into_iter().map(|((layer, size), (a, b))| {
        let (way, long) = (sub(b, a), len(sub(b, a)));
        let mid = Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
        let way = Point2::new(way.x / long, way.y / long);
        // a duct is round and says so
        let size = match size.parse::<u32>() {
            Ok(d) => format!("D{d}"),
            _ => size.to_string(),
        };
        (mid, way, long, size, layer)
    });
    let n = svg::scale(&d);
    crate::pipes::tell(texts.collect(), n, &mut d);
    key(&mut d);
    Some(d)
}

pub(crate) fn plan(
    p: &Project,
    g: &Geometry,
    worked: &Worked,
    level: &str,
    paper: &Paper,
) -> Option<Drawing> {
    let mut d = planned(p, g, worked, level, paper)?;
    key(&mut d);
    Some(d)
}

/// Without its key.
fn planned(
    p: &Project,
    g: &Geometry,
    worked: &Worked,
    level: &str,
    paper: &Paper,
) -> Option<Drawing> {
    let [(bp, bg), (ap, ag)] = worked.states(p, g)?;
    let after = drawn(ap, ag, level, CUT, crate::For::Building, paper);
    let before = match ap.level(level) {
        Some(l) => level_of(bp, l),
        // it goes altogether
        None => lost(bp, ap).into_iter().find(|l| l.1 == level).map(|l| l.0),
    };
    let before = before.and_then(|x| drawn(bp, bg, &x.name, CUT, crate::For::Building, paper));
    let lost = after.is_none();
    let after = match after {
        Some(x) => x,
        None => Drawing {
            prims: Vec::new(),
            language: ap.language.clone(),
            ..before.clone()?
        },
    };
    let before = before.unwrap_or_default();
    let (new, down) = (shares(ap, &worked.w.new), shares(bp, &worked.w.down));
    let (is_loose, was_loose) = (loose(ap), loose(bp));
    let mut d = Drawing {
        title: say::say(&ap.language, "{0} works {1}", &[&ap.name, level]),
        prims: Vec::new(),
        arcs: after.arcs.iter().chain(&before.arcs).copied().collect(),
        ..after.clone()
    };

    // walls at the height of the cut, by piece
    let of = |x: &Drawing, share: &Shares| cuts(x, "A-WALL-HATCH", share);
    let [gone, built, stands] = sorted(&of(&before, &down), &of(&after, &new));
    let arcs = d.arcs.clone();
    walls(&mut d, DOWN, &gone, &arcs);
    walls(&mut d, NEW, &built, &arcs);
    walls(&mut d, ("A-WALL-HATCH", "A-WALL"), &stands, &arcs);

    // all else by what became of its element; of a floor that stands, its edges and holes
    const LEFT_OUT: [&str; 4] = ["A-WALL", "A-WALL-HATCH", "A-WALL-LAYR", "A-DIMS"];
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
    for (now, x, other, share, loose) in [
        (true, &after, &before, &new, &is_loose),
        (false, &before, &after, &down, &was_loose),
    ] {
        // of a level that goes, all that is not taken down is as it was
        let tells = now || lost;
        let edges: Vec<&Shape> = (other.prims.iter())
            .filter(|q| q.layer == "S-SLAB-EDGE")
            .map(|q| &q.shape)
            .collect();
        for (q, first) in x.prims.iter().zip(outer(x)) {
            if LEFT_OUT.contains(&q.layer) && !(tells && q.layer == "A-DIMS")
                || q.id.as_ref().is_some_and(|id| loose.contains(id))
            {
                continue;
            }
            let (kind, v) = match q.id.as_ref().and_then(|id| share.get(id)) {
                Some(x) => (Some(x.0), x.1),
                None => (None, 0.0),
            };
            let floor = !lost && kind == Some(Kind::Slab) && v < 1.0 && q.layer == "S-SLAB-EDGE";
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
                Some((fill, line)) if tells || !text => {
                    let layer = match (&q.shape, text) {
                        (Shape::Hatch(..), _) => fill,
                        (_, true) => q.layer,
                        _ => line,
                    };
                    d.push(layer, q.id.as_deref(), q.shape.clone());
                }
                None if tells => d.push(q.layer, q.id.as_deref(), q.shape.clone()),
                _ => {}
            }
        }
    }
    Some(d)
}

/// Lines and texts of both states in a section or an elevation, but for what `filled` has drawn.
fn lines(
    d: &mut Drawing,
    after: (&Drawing, &Shares, &HashSet<String>),
    before: (&Drawing, &Shares, &HashSet<String>),
    filled: impl Fn(&Prim, f64) -> bool,
) {
    for (now, (x, share, loose), (fill, line)) in [(true, after, NEW), (false, before, DOWN)] {
        for q in &x.prims {
            let (kind, v) = match q.id.as_ref().and_then(|id| share.get(id)) {
                Some(x) => (Some(x.0), x.1),
                None => (None, 0.0),
            };
            if filled(q, v) || q.id.as_ref().is_some_and(|id| loose.contains(id)) {
                continue;
            }
            let text = matches!(q.shape, Shape::Text(..));
            if v == 1.0 && !matches!(kind, Some(Kind::Space | Kind::Opening)) {
                let layer = match (&q.shape, text) {
                    (Shape::Hatch(..), _) => fill,
                    (_, true) => q.layer,
                    _ => line,
                };
                if now || !text {
                    d.push(layer, q.id.as_deref(), q.shape.clone());
                }
            } else if now {
                d.push(q.layer, q.id.as_deref(), q.shape.clone());
            }
        }
    }
}

/// The heights of levels that are no longer there.
fn lost_levels(d: &mut Drawing, before: &Drawing, bp: &Project, ap: &Project) {
    let gone = bp.levels.iter().filter(|l| {
        let near = |x: &model::Level| (x.elevation - l.elevation).abs() < 1.0;
        !ap.levels.iter().any(near)
    });
    let gone: Vec<f64> = gone.map(|l| l.elevation).collect();
    let lost = |y: f64| gone.iter().any(|z| (z - y).abs() < 1.0);
    // each line has its text after it
    for w in before.prims.windows(2).filter(|w| w[0].layer == "A-LEVEL") {
        if let (Shape::Line(a, _), Shape::Text(..)) = (&w[0].shape, &w[1].shape)
            && lost(a.y)
        {
            d.push(DOWN.1, None, w[0].shape.clone());
            d.prims.push(w[1].clone());
        }
    }
}

/// A sheet for what both states show, named after `after`.
fn sheet(ap: &Project, after: &Drawing) -> Drawing {
    Drawing {
        title: say::say(&ap.language, "{0}: works", &[&after.title]),
        prims: Vec::new(),
        ..after.clone()
    }
}

/// The section `name` with the works on it.
pub(crate) fn section(
    p: &Project,
    g: &Geometry,
    worked: &Worked,
    name: &str,
    paper: &Paper,
) -> Option<Drawing> {
    let [(bp, bg), (ap, ag)] = worked.states(p, g)?;
    let c: &SectionCut = ap.sections.iter().find(|c| c.name == name)?;
    // as far as the one that goes farther
    let (was, mut reach) = (Reach::of(bp, bg, c), Reach::of(ap, ag, c));
    reach.range = (
        reach.range.0.min(was.range.0),
        reach.range.1.max(was.range.1),
    );
    for (p, g) in [(bp, bg), (ap, ag)] {
        reach.heights = section::cut_on(p, g, c, &reach, paper).1;
    }
    let draw = |p, g| section::cut_on(p, g, c, &reach, paper).0;
    let (before, after) = (draw(bp, bg), draw(ap, ag));
    let (new, down) = (shares(ap, &worked.w.new), shares(bp, &worked.w.down));
    let mut d = sheet(ap, &after);
    const CUTS: [(&str, &str); 4] = [
        ("S-FNDN-HATCH", "S-FNDN"),
        ("S-SLAB-HATCH", "S-SLAB"),
        ("S-COLS-HATCH", "S-COLS"),
        ("A-WALL-HATCH", "A-WALL"),
    ];
    for as_is in CUTS {
        let of = |x: &Drawing, share: &Shares| cuts(x, as_is.0, share);
        let [gone, built, stands] = sorted(&of(&before, &down), &of(&after, &new));
        walls(&mut d, DOWN, &gone, &[]);
        walls(&mut d, NEW, &built, &[]);
        walls(&mut d, as_is, &stands, &[]);
    }
    let filled = |q: &Prim, _| {
        let cut = CUTS.iter().any(|c| q.layer == c.0 || q.layer == c.1);
        q.id.is_some() && (cut || ["A-WALL-LAYR", crate::room::JOINTS].contains(&q.layer))
    };
    let (is_loose, was_loose) = (loose(ap), loose(bp));
    lines(
        &mut d,
        (&after, &new, &is_loose),
        (&before, &down, &was_loose),
        filled,
    );
    lost_levels(&mut d, &before, bp, ap);
    key(&mut d);
    Some(d)
}

/// An outline without its holes, in pieces.
fn net(f: &Front) -> Vec<Vec<Point2>> {
    let holes: Vec<Vec<Point2>> = f.holes.iter().cloned().map(turned).collect();
    split(&turned(f.shape.clone()), &holes.iter().collect::<Vec<_>>()).0
}

/// What one sees from the front of what comes down or is new: of each face the part that is not in the
/// same plane in the other state, without what stands before it.
fn faces(own: &[Front], share: &Shares, other: &[Front], others: &Shares) -> Vec<Vec<Point2>> {
    let of = |f: &Front, share: &Shares| share.get(&f.id).map_or(0.0, |x| x.1);
    let mut out = Vec::new();
    for f in own {
        let v = of(f, share);
        let body = matches!(
            f.kind,
            Kind::Wall | Kind::Column | Kind::Beam | Kind::Slab | Kind::Stair | Kind::Ramp
        );
        if v == 0.0 || !body {
            continue;
        }
        let mut rest = net(f);
        if v < 1.0 {
            let same = |x: &&Front| (x.near - f.near).abs() < 1.0 && of(x, others) < 1.0;
            let kept: Vec<_> = other.iter().filter(same).flat_map(net).collect();
            let kept: Vec<_> = kept.iter().collect();
            rest = rest.iter().flat_map(|r| split(r, &kept).0).collect();
        }
        let before = |x: &&Front| x.opaque && x.near < f.near - 1.0;
        let before = own.iter().filter(before).map(|x| turned(x.shape.clone()));
        let before: Vec<_> = before.collect();
        let before: Vec<_> = before.iter().collect();
        out.extend(rest.iter().flat_map(|r| split(r, &before).0));
    }
    out
}

/// The elevation `facing` with the works on it.
pub(crate) fn elevation(
    p: &Project,
    g: &Geometry,
    worked: &Worked,
    facing: Look,
    paper: &Paper,
) -> Option<Drawing> {
    let [(bp, bg), (ap, ag)] = worked.states(p, g)?;
    let all = |p, g| section::facade(p, g, facing, paper, None, false).map(|x| x.2);
    let least: Option<Rect> = match (all(bp, bg), all(ap, ag)) {
        (Some(a), Some(b)) => Some((a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))),
        (a, b) => a.or(b),
    };
    let (after, is, _) = section::facade(ap, ag, facing, paper, least, false)?;
    let (before, was) = section::facade(bp, bg, facing, paper, least, false)
        .map_or((Drawing::default(), Vec::new()), |x| (x.0, x.1));
    let (new, down) = (shares(ap, &worked.w.new), shares(bp, &worked.w.down));
    let mut d = sheet(ap, &after);
    walls(&mut d, DOWN, &faces(&was, &down, &is, &new), &[]);
    walls(&mut d, NEW, &faces(&is, &new, &was, &down), &[]);
    // their lines go round what is seen of them
    let filled = |q: &Prim, v: f64| {
        v == 1.0 && ["A-WALL", "S-COLS", "S-SLAB", "S-SLAB-EDGE"].contains(&q.layer)
    };
    let (is_loose, was_loose) = (loose(ap), loose(bp));
    lines(
        &mut d,
        (&after, &new, &is_loose),
        (&before, &down, &was_loose),
        filled,
    );
    lost_levels(&mut d, &before, bp, ap);
    key(&mut d);
    Some(d)
}

/// What the colours mean, under everything else; as large as it is on the sheet with it.
fn key(d: &mut Drawing) {
    let bare = d.prims.len();
    let n = svg::scale(d);
    key_at(d, n);
    let with = svg::scale(d);
    if with != n {
        d.prims.truncate(bare);
        key_at(d, with);
    }
}

fn key_at(d: &mut Drawing, n: f64) {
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
