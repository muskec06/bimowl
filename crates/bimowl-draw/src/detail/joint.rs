// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Where a window meets its wall, at 1:10: sill and head in a cut from top to bottom that goes on to the
//! floor above, and the jamb in a cut across. Frame and glass are those of the type, as the 3D view has them.

use super::*;
use bimowl_core::model::{Track, WindowType};
use bimowl_geom::Prism;

/// The scale one asks for, and that of a joint too high for the largest paper.
const SCALES: [f64; 2] = [10.0, 20.0];
/// What is shown outside and inside of the wall, and of the wall beside the window.
const OUT: Mm = 150.0;
const IN: Mm = 450.0;
const BESIDE: Mm = 250.0;
/// Round sill, head and floor.
const ROUND: Mm = 250.0;
/// Up to here over the head the floor above belongs to the joint.
const OVER: Mm = 1200.0;

/// A window that shows its type: in the wall that has most of them, on its lowest level.
struct Spot<'a> {
    window: usize,
    name: String,
    kind: &'a WindowType,
    track: Track,
    thick: Mm,
    /// Where it begins on the wall, its foot and the floor it stands over.
    at: Mm,
    sill: Mm,
    floor: Mm,
    level: String,
    outside: bool,
}

/// Types of windows in outer walls, in the order of the model; of those made to measure from one type the
/// first.
pub(super) fn types(p: &Project, g: &Geometry) -> Vec<String> {
    let outward = bimowl_geom::outward(p, g);
    let mut out: Vec<(String, String)> = Vec::new();
    for e in &p.elements {
        let ElementData::Window(w) = &e.data else {
            continue;
        };
        let Some(t) = p.types.window.get(&w.window_type) else {
            continue;
        };
        if host(p, g, &outward, &e.level, &w.wall).is_none() {
            continue;
        }
        let name = &w.window_type;
        let made = name.rsplit_once('-').filter(|_| t.every.is_some());
        let base = made.map_or(name.as_str(), |x| x.0);
        if !out.iter().any(|o| o.0 == base) {
            out.push((base.to_string(), name.clone()));
        }
    }
    out.into_iter().map(|o| o.1).collect()
}

/// An upright outer wall by its name, and whether outside is on its left.
fn host(
    p: &Project,
    g: &Geometry,
    outward: &[Option<bool>],
    level: &str,
    wall: &str,
) -> Option<(usize, bool)> {
    let (i, _) = p
        .numbered_on(level)
        .find(|(i, e)| e.name == wall && e.kind() == Kind::Wall && g.items[*i].pitched.is_none())?;
    let upright = g.items[i].rake.is_none();
    outward[i].filter(|_| upright).map(|o| (i, o))
}

fn spot<'a>(p: &'a Project, g: &Geometry, name: &str) -> Option<Spot<'a>> {
    let kind = p.types.window.get(name)?;
    let outward = bimowl_geom::outward(p, g);
    let mut all: Vec<(String, Mm, Spot)> = Vec::new();
    for (k, e) in p.elements.iter().enumerate() {
        let ElementData::Window(w) = &e.data else {
            continue;
        };
        if w.window_type != name {
            continue;
        }
        let Some((i, outside)) = host(p, g, &outward, &e.level, &w.wall) else {
            continue;
        };
        let ElementData::Wall(wall) = &p.elements[i].data else {
            continue;
        };
        let (Some(track), Some(level)) = (p.wall_track(&wall.path), p.level(&e.level)) else {
            continue;
        };
        let (Some(t), Some(body)) = (p.types.wall.get(&wall.wall_type), g.items[k].solids.first())
        else {
            continue;
        };
        let spot = Spot {
            window: k,
            name: name.to_string(),
            kind,
            track,
            thick: t.thickness,
            at: w.at,
            sill: body.z0,
            floor: level.elevation,
            level: e.level.clone(),
            outside,
        };
        all.push((wall.wall_type.clone(), level.elevation, spot));
    }
    let many = |t: &str| all.iter().filter(|x| x.0 == t).count();
    let mut most: Option<(usize, String)> = None;
    for x in &all {
        let n = many(&x.0);
        if most.as_ref().is_none_or(|m| n > m.0) {
            most = Some((n, x.0.clone()));
        }
    }
    let most = most?.1;
    all.retain(|x| x.0 == most);
    let low = all.iter().map(|x| x.1).fold(f64::MAX, f64::min);
    all.into_iter().find(|x| x.1 <= low + 0.5).map(|x| x.2)
}

impl Spot<'_> {
    /// The way in at a place along the wall.
    fn way(&self, at: Mm) -> (Point2, Point2) {
        let (q, _) = self.track.at(at, 0.0);
        let (r, _) = self.track.at(at, 1.0);
        let left = Point2::new(r.x - q.x, r.y - q.y);
        let into = match self.outside {
            true => Point2::new(-left.x, -left.y),
            false => left,
        };
        (q, into)
    }

    /// The middle of its first pane, along and up.
    fn pane(&self) -> (Mm, Mm) {
        let f = &self.kind.frame;
        let (w, h) = f.pane(self.kind.width, self.kind.height, true);
        (f.width + w / 2.0, f.width + h / 2.0)
    }
}

fn dot(a: Point2, b: Point2) -> f64 {
    a.x * b.x + a.y * b.y
}

/// The sheet of one type of window.
pub(super) fn sheet(p: &Project, g: &Geometry, e: &Envelope, name: &str) -> Option<Drawing> {
    let s = spot(p, g, name)?;
    let (at, into) = s.way(s.at + s.pane().0);
    let zero = dot(at, into);
    let range = (zero - s.thick / 2.0 - OUT, zero + s.thick / 2.0 + IN);
    // so that in is to the right
    let look = Point2::new(-into.y, into.x);
    let mut prims = crate::section::strip(p, g, (at, look), range);
    let id = g.items[s.window].id.to_string();
    prims.retain(|x| x.id.as_deref() != Some(&id));
    let (sill, head) = (s.sill, s.sill + s.kind.height);
    let mut edges = vec![sill - ROUND, sill, head];
    // the floor above, with the beam or the wall under it
    let mut over: Vec<(Mm, Mm)> = prims
        .iter()
        .filter(|x| x.layer == "S-SLAB" && matches!(x.shape, Shape::Polygon(_)))
        .map(|x| heights(&x.shape))
        .filter(|(a, _)| *a >= head - 1.0 && *a <= head + OVER)
        .collect();
    over.sort_by(|a, b| a.0.total_cmp(&b.0));
    let top = match over.first() {
        Some((a, b)) => {
            edges.extend([*a, *b]);
            *b
        }
        None => head,
    };
    edges.push(top + ROUND);
    let parts = &g.items[s.window].parts;
    for part in parts {
        for body in &part.solids {
            let Some((a, b)) = across(body, at, into) else {
                continue;
            };
            let q = Point2::new;
            let v = vec![q(a, body.z0), q(b, body.z0), q(b, body.z1), q(a, body.z1)];
            fill(&mut prims, &id, v, &part.material);
        }
    }
    let mut found = None;
    'all: for n in SCALES {
        for paper in Paper::ALL {
            let kept = Pieces::of(&edges, &[], ROUND, BREAK * n);
            if kept.high() / n + SPARE * ROW <= paper.room().1 {
                found = Some((n, paper, kept));
                break 'all;
            }
        }
    }
    let (n, paper, kept) = found?;
    let mut d = Drawing {
        title: say::say(&p.language, "{0} window {1}", &[&p.name, &s.name]),
        language: p.language.clone(),
        paper: Paper {
            scale: Some(n),
            ..paper
        },
        ..Drawing::default()
    };
    broken(&mut d, &prims, &kept, range);
    breaks(&mut d, &kept, range, n);
    // heights of its own edges and of the floors
    let mut own = vec![(s.floor, s.level.clone()), (sill, String::new())];
    own.push((head, String::new()));
    let near = p.levels.iter().filter(|l| l.part.is_none());
    own.extend(near.map(|l| (l.elevation, l.name.clone())));
    beside(p, &mut d, own, &kept, (range.0, n));
    let rest: Vec<Prim> = (prims.iter())
        .filter(|x| x.id.as_deref() != Some(&id))
        .cloned()
        .collect();
    let mut said = named(p, g, e, &rest, &kept);
    said.extend(about(p, e, &s, (&id, &prims), &kept));
    said.sort_by(|a, b| b.at.y.total_cmp(&a.at.y));
    let right = range.1 + 12.0 * n;
    let bottom = kept.0.first().map_or(0.0, |x| x.0);
    let widest = said
        .iter()
        .flat_map(|w| {
            w.lines
                .iter()
                .map(|l| wide(l) + 3.0)
                .chain([wide(&w.title)])
        })
        .fold(0.0, f64::max);
    words(&mut d, said, (right, n), bottom);
    let top = kept.0.last().map_or(0.0, |x| x.1 - x.2);
    let title = top + 1.5 * ROW * n;
    text(
        &mut d,
        n,
        (range.0, title),
        say::word(&p.language, "sill and head"),
    );
    jamb(p, g, &s, &mut d, (right + (widest + 14.0) * n, top));
    let x = right + (widest + 14.0) * n;
    text(&mut d, n, (x, title), say::word(&p.language, "jamb"));
    let (x0, y0, ..) = extent(&d);
    let notes = [
        "Outside is on the left. Depth of frame and thickness of glass are usual ones, not those of a maker.",
        "Joints, sheets, fixings and flashings are not in the model and not drawn.",
    ];
    for (i, t) in notes.into_iter().enumerate() {
        let t = say::word(&p.language, t);
        text(&mut d, n, (x0, y0 - (2.0 + i as f64) * ROW * n), t);
    }
    Some(d)
}

/// From where to where a plane through `at` along `into` cuts an upright body.
fn across(s: &Prism, at: Point2, into: Point2) -> Option<(Mm, Mm)> {
    let ring = crate::outline(&s.profile)?;
    let side = Point2::new(-into.y, into.x);
    let mut hit = Vec::new();
    for i in 0..ring.len() {
        let (q, r) = (ring[i], ring[(i + 1) % ring.len()]);
        let of = |q: Point2| dot(Point2::new(q.x - at.x, q.y - at.y), side);
        let (a, b) = (of(q), of(r));
        if (a > 0.0) != (b > 0.0) {
            let t = a / (a - b);
            let one = Point2::new(q.x + (r.x - q.x) * t, q.y + (r.y - q.y) * t);
            hit.push(dot(one, into));
        }
    }
    let (a, b) = (hit.iter()).fold((f64::MAX, f64::MIN), |e, x| (e.0.min(*x), e.1.max(*x)));
    (b - a > 0.5).then_some((a, b))
}

fn fill(prims: &mut Vec<Prim>, id: &str, v: Vec<Point2>, material: &str) {
    for shape in [
        Shape::Hatch(v.clone(), material.to_string()),
        Shape::Polygon(v),
    ] {
        prims.push(Prim {
            layer: "A-GLAZ",
            id: Some(id.to_string()),
            shape,
        });
    }
}

/// What the type says of the window, at its frame and at its glass.
fn about(
    p: &Project,
    e: &Envelope,
    s: &Spot,
    (id, prims): (&str, &[Prim]),
    kept: &Pieces,
) -> Vec<Named> {
    let word = |t| say::word(&p.language, t);
    let f = &s.kind.frame;
    let pieces: Vec<&Prim> = prims
        .iter()
        .filter(|x| x.id.as_deref() == Some(id) && matches!(x.shape, Shape::Polygon(_)))
        .collect();
    let on = |x: &Prim| match &x.shape {
        Shape::Polygon(v) => middle(v, x, prims, kept),
        _ => None,
    };
    let high = |x: &&&Prim| {
        let (a, b) = heights(&x.shape);
        b - a
    };
    let line = e.lines.iter().find(|l| l.elements.contains(&s.window));
    let mut title = format!(
        "{} {}, {} x {} mm",
        word("window"),
        s.name,
        s.kind.width,
        s.kind.height
    );
    title += &heat(p, line);
    let mut out = Vec::new();
    let pane = pieces.iter().max_by(|a, b| high(a).total_cmp(&high(b)));
    if let Some(at) = pane.and_then(|x| on(x)) {
        let lines = match f.glass {
            true => vec![word("glass").to_string()],
            false => Vec::new(),
        };
        out.push(Named { title, lines, at });
    }
    let foot = pieces.iter().find(|x| heights(&x.shape).0 < s.sill + 1.0);
    if let Some(at) = foot.and_then(|x| on(x)) {
        let stuff = say::stuff(p, &f.material);
        out.push(Named {
            title: format!("{} {} mm, {stuff}", word("frame"), f.width),
            lines: Vec::new(),
            at,
        });
    }
    out
}

/// The cut across: the wall, the frame at one side of the window and its glass, with the top left at a place.
fn jamb(p: &Project, g: &Geometry, s: &Spot, d: &mut Drawing, (x, top): (Mm, Mm)) {
    // the side with more wall
    let after = s.track.length() - s.at - s.kind.width;
    let edge = if s.at >= after {
        s.at
    } else {
        s.at + s.kind.width
    };
    let (at, into) = s.way(edge);
    let up = Point2::new(-into.y, into.x);
    let (low, high) = (-BESIDE, BESIDE);
    let to = |q: Point2| {
        let q = Point2::new(q.x - at.x, q.y - at.y);
        Point2::new(dot(q, into), dot(q, up))
    };
    let (left, right) = (-s.thick / 2.0 - OUT, s.thick / 2.0 + IN);
    let z = s.sill + s.pane().1;
    let Some(plan) = crate::plan_on(p, g, &s.level, z - s.floor, &Paper::default()) else {
        return;
    };
    let id = g.items[s.window].id.to_string();
    let own = [
        "A-WALL",
        "A-WALL-HATCH",
        "A-WALL-LAYR",
        "S-COLS",
        "S-COLS-HATCH",
    ];
    let mut prims: Vec<Prim> = (plan.prims.into_iter())
        .filter(|x| own.contains(&x.layer) || x.layer == "A-GLAZ" && x.id.as_deref() != Some(&id))
        .filter_map(|x| {
            let shape = match x.shape {
                Shape::Line(a, b) => Shape::Line(to(a), to(b)),
                Shape::Polygon(v) => Shape::Polygon(v.into_iter().map(to).collect()),
                Shape::Hatch(v, m) => Shape::Hatch(v.into_iter().map(to).collect(), m),
                _ => return None,
            };
            Some(Prim { shape, ..x })
        })
        .collect();
    for part in &g.items[s.window].parts {
        for body in part.solids.iter().filter(|b| b.z0 <= z && z < b.z1) {
            if let Some(v) = crate::outline(&body.profile) {
                fill(
                    &mut prims,
                    &id,
                    v.iter().copied().map(to).collect(),
                    &part.material,
                );
            }
        }
    }
    let turned = |q: Point2| Point2::new(q.y, q.x);
    let place = |q: Point2| Point2::new(q.x - left + x, q.y - high + top);
    let on_edge = |a: f64, b: f64, e: (f64, f64)| {
        (a - b).abs() < 0.5 && ((a - e.0).abs() < 0.5 || (a - e.1).abs() < 0.5)
    };
    for one in prims {
        let id = one.id.as_deref();
        let line = |d: &mut Drawing, a: Point2, b: Point2| {
            let Some((a, b)) = piece((a, b), low, high) else {
                return;
            };
            let Some((a, b)) = piece((turned(a), turned(b)), left, right) else {
                return;
            };
            let (a, b) = (turned(a), turned(b));
            // it goes on where the cut ends
            if !on_edge(a.x, b.x, (left, right)) && !on_edge(a.y, b.y, (low, high)) {
                d.push(one.layer, id, Shape::Line(place(a), place(b)));
            }
        };
        match &one.shape {
            Shape::Line(a, b) => line(d, *a, *b),
            Shape::Polygon(v) => {
                for i in 0..v.len() {
                    line(d, v[i], v[(i + 1) % v.len()]);
                }
            }
            Shape::Hatch(v, m) => {
                let v: Vec<Point2> = between(v, low, high).into_iter().map(turned).collect();
                let v: Vec<Point2> = between(&v, left, right).into_iter().map(turned).collect();
                if v.len() > 2 {
                    let v = v.into_iter().map(place).collect();
                    d.push(one.layer, id, Shape::Hatch(v, m.clone()));
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::Shape;
    use bimowl_core::resolve::{FsLoader, load_sources};

    fn sheet(model: &str, name: &str) -> crate::Drawing {
        let root = env!("CARGO_MANIFEST_DIR");
        let path = format!("{root}/../../examples/{model}/main.bimowl");
        let p = load_sources(&path, &FsLoader).project.expect("an example");
        let g = bimowl_geom::build(&p);
        let mut all = super::super::lists(&p, &g, Some(name));
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].name, format!("detail-window-{name}"));
        all.remove(0).sheets.remove(0)
    }

    fn says(d: &crate::Drawing, t: &str) -> bool {
        let mut all = d.prims.iter();
        all.any(|x| matches!(&x.shape, Shape::Text(_, _, s) if s == t))
    }

    #[test]
    fn a_window_has_sill_head_and_jamb() {
        for (model, name, words) in [
            (
                "house",
                "F12",
                [
                    "window F12, 1200 x 1400 mm, U 1.80 W/m2K, usual",
                    "300 masonry",
                ],
            ),
            (
                "villa",
                "W18",
                ["window W18, 1800 x 1300 mm, U 1.80 W/m2K, usual", "80 wool"],
            ),
        ] {
            let d = sheet(model, name);
            assert_eq!(d.paper.scale, Some(10.0));
            for t in ["sill and head", "jamb", "glass", "frame 60 mm, aluminium"] {
                assert!(says(&d, t), "{model}: {t}");
            }
            words
                .iter()
                .for_each(|t| assert!(says(&d, t), "{model}: {t}"));
        }
    }

    #[test]
    fn the_jamb_shows_the_layers_of_the_wall() {
        let d = sheet("villa", "W18");
        // plaster, wool, masonry and plaster, as thick as they are
        let far = d.prims.iter().filter_map(|x| match &x.shape {
            Shape::Hatch(v, m) if x.layer == "A-WALL-HATCH" => {
                let xs = v.iter().map(|q| q.x);
                let (a, b) = xs.fold((f64::MAX, f64::MIN), |e, x| (e.0.min(x), e.1.max(x)));
                Some((a, (b - a).round(), m.as_str()))
            }
            _ => None,
        });
        let mut far: Vec<_> = far.collect();
        far.sort_by(|a, b| a.0.total_cmp(&b.0));
        let last: Vec<_> = far[far.len() - 4..].iter().map(|x| (x.1, x.2)).collect();
        assert_eq!(
            last,
            [
                (20.0, "plaster"),
                (80.0, "wool"),
                (190.0, "masonry"),
                (15.0, "plaster")
            ]
        );
    }
}
