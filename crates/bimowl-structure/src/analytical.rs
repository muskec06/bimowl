// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Analytical model: a starting point for an engineer's own program, not an analysis (D-009).
//! Beams and columns become lines between nodes, floors and bearing walls become surfaces. All of
//! them lie on their axes and at the level elevations, so that what touches in the building meets
//! in a node. The loads are those of the take-down and add up to the same total.
//!
//! What is not a member (infill walls, balconies, stairs, railings) is a point load at the head
//! of the column or wall that carries it. Holes in walls are not cut.

use crate::{BESIDE, Body, On, Path, SEAT, TOUCH, TakeDown, Weight, at, away, body, len, sub};
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project, Section, Track};
use bimowl_geom::poly::{covers, inside};
use bimowl_geom::roof::Face;
use bimowl_geom::{Geometry, Profile};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub at: [Mm; 3],
    /// Fixed to the ground.
    pub fixed: bool,
}

/// A straight piece of a beam or column between two nodes.
#[derive(Debug, Clone, PartialEq)]
pub struct Member {
    /// Element id; pieces of a divided one end in `#1`, `#2`, …
    pub name: String,
    pub element: usize,
    pub start: usize,
    pub end: usize,
    pub section: Section,
}

/// A floor or bearing wall.
#[derive(Debug, Clone, PartialEq)]
pub struct Surface {
    pub name: String,
    pub element: usize,
    pub thickness: Mm,
    pub outline: Vec<usize>,
    pub holes: Vec<Vec<usize>>,
    /// Other nodes in it, where columns, beams and walls meet it.
    pub inner: Vec<usize>,
    /// Without its holes, in m².
    pub area: f64,
}

/// Where a load acts; indices into the lists of [`Analytical`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum On3 {
    Node(usize),
    /// Evenly along it.
    Member(usize),
    /// Evenly over it.
    Surface(usize),
}

/// A downward load; `total` in kN.
#[derive(Debug, Clone, PartialEq)]
pub struct Load {
    pub on: On3,
    pub total: Weight,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Analytical {
    pub nodes: Vec<Node>,
    pub members: Vec<Member>,
    pub surfaces: Vec<Surface>,
    pub loads: Vec<Load>,
}

#[derive(Default)]
struct Nodes {
    list: Vec<Node>,
    known: HashMap<[i64; 3], usize>,
}

impl Nodes {
    fn at(&mut self, q: Point2, z: Mm) -> usize {
        let key = [q.x, q.y, z].map(|v| v.round() as i64);
        *self.known.entry(key).or_insert_with(|| {
            self.list.push(Node {
                at: [q.x, q.y, z],
                fixed: false,
            });
            self.list.len() - 1
        })
    }

    fn plan(&self, n: usize) -> Point2 {
        Point2::new(self.list[n].at[0], self.list[n].at[1])
    }
}

/// How far along a line the point nearest to `q` lies, 0 to 1.
fn along(q: Point2, line: &Track) -> f64 {
    (line.local(q).0 / line.length().max(1e-9)).clamp(0.0, 1.0)
}

/// Where the lines `a`–`b` and `c`–`d` cross, as a share of `a`–`b`; both within their ends.
fn crossing(a: Point2, b: Point2, c: Point2, d: Point2) -> Option<f64> {
    let (r, s, o) = (sub(b, a), sub(d, c), sub(c, a));
    let den = r.x * s.y - r.y * s.x;
    if den.abs() < 1e-6 * len(r) * len(s) {
        return None;
    }
    let t = (o.x * s.y - o.y * s.x) / den;
    let u = (o.x * r.y - o.y * r.x) / den;
    ((0.0..=1.0).contains(&t) && (-1e-6..=1.0 + 1e-6).contains(&u)).then_some(t)
}

/// Builds the analytical model from the load path and the take-down of the same project.
pub fn analytical(p: &Project, g: &Geometry, path: &Path, down: &TakeDown) -> Analytical {
    let bodies: Vec<Option<Body>> = p
        .elements
        .iter()
        .zip(&g.items)
        .enumerate()
        .map(|(i, (_, it))| body(i, it))
        .collect();
    let mut nodes = Nodes::default();
    // a level's elevation, for tops and feet that stop a beam's depth short of it
    let level = |z: Mm| {
        let near = p.levels.iter().map(|l| l.elevation);
        near.min_by(|a, b| (a - z).abs().total_cmp(&(b - z).abs()))
            .filter(|e| (e - z).abs() <= SEAT)
            .unwrap_or(z)
    };
    // foot and head of a column
    let posts = |i: usize| match &p.elements[i].data {
        ElementData::Column(c) => {
            let q = p.grid.resolve(&c.at)?;
            Some((q, Point2::new(q.x + c.lean.x, q.y + c.lean.y)))
        }
        _ => None,
    };
    let axis = |i: usize| Some(posts(i)?.1);
    // the nodes of each line, with where along it they lie
    let mut lines: BTreeMap<usize, Vec<(f64, usize)>> = BTreeMap::new();
    let mut heads: HashMap<usize, Vec<usize>> = HashMap::new();
    for (i, on) in &path.columns {
        let (Some((base, q)), Some(b)) = (posts(*i), &bodies[*i]) else {
            continue;
        };
        // it stands on the axis of the column below, also when its own is a little beside
        let foot = on.iter().find_map(|x| match x {
            On::Element(o) => axis(*o),
            On::Ground => None,
        });
        let (z0, z1) = (level(b.z0), level(b.z1));
        let start = nodes.at(foot.unwrap_or(base), z0);
        nodes.list[start].fixed |= on.contains(&On::Ground);
        let end = nodes.at(q, z1);
        lines.insert(*i, vec![(z0, start), (z1, end)]);
        heads.insert(*i, vec![end]);
    }
    let mut surfaces = Vec::new();
    for (i, on) in &path.walls {
        let (ElementData::Wall(w), Some(b)) = (&p.elements[*i].data, &bodies[*i]) else {
            continue;
        };
        let Some(line) = p.wall_track(&w.path) else {
            continue;
        };
        // a parapet ends below any level: its top stays where it is
        let (z0, z1) = (level(b.z0), level(b.z1));
        let z1 = if z1 > z0 { z1 } else { b.z1 };
        // up to a roof: its top there, so that both share their nodes
        if let Some(r) = &g.items[*i].pitched {
            // on its own level or on one of its own over it
            let middle = line.at(line.length() / 2.0, 0.0).0;
            let over = (p.elements.iter().zip(&g.items))
                .filter(|(e, _)| e.kind() == Kind::Slab)
                .filter_map(|(_, it)| it.pitched.as_ref())
                .filter(|o| away(middle, &o.plan) < TOUCH)
                .filter_map(|o| Some((o, o.underside(middle).filter(|z| *z > b.z0)?)))
                .min_by(|x, y| x.1.total_cmp(&y.1));
            let Some((over, _)) = over else { continue };
            let top = |q: Point2| over.underside(q).unwrap_or(z0);
            let mut us: Vec<Mm> = vec![0.0, line.length()];
            us.extend(r.faces.iter().map(|f| line.local(f.at).0));
            us.retain(|u| *u > -TOUCH && *u < line.length() + TOUCH);
            us.sort_by(|a, b| b.total_cmp(a));
            us.dedup_by(|a, b| (*a - *b).abs() < TOUCH);
            let foot = [nodes.at(line.a, z0), nodes.at(line.b, z0)];
            for n in foot {
                nodes.list[n].fixed |= on.contains(&On::Ground);
            }
            let mut outline = foot.to_vec();
            for u in us {
                let q = line.at(u, 0.0).0;
                let n = nodes.at(q, top(q).max(z0));
                if !outline.contains(&n) {
                    outline.push(n);
                }
                heads.entry(*i).or_default().push(n);
            }
            surfaces.push(Surface {
                name: p.elements[*i].id().to_string(),
                element: *i,
                thickness: p.types.wall.get(&w.wall_type).map_or(0.0, |t| t.core()),
                area: ring_area(&outline, &nodes, &line),
                outline,
                holes: Vec::new(),
                inner: Vec::new(),
            });
            continue;
        }
        // a curved wall is as many flat ones as it has chords
        let turns = line.points();
        for (k, q) in turns.windows(2).enumerate() {
            let (s, e) = (q[0], q[1]);
            let foot = [nodes.at(s, z0), nodes.at(e, z0)];
            for n in foot {
                nodes.list[n].fixed |= on.contains(&On::Ground);
            }
            let head = [nodes.at(e, z1), nodes.at(s, z1)];
            heads.entry(*i).or_default().extend(head);
            let id = p.elements[*i].id();
            surfaces.push(Surface {
                name: if turns.len() > 2 {
                    format!("{id}#{}", k + 1)
                } else {
                    id.to_string()
                },
                element: *i,
                thickness: p.types.wall.get(&w.wall_type).map_or(0.0, |t| t.core()),
                outline: [foot, head].concat(),
                holes: Vec::new(),
                inner: Vec::new(),
                area: len(sub(e, s)) * (z1 - z0) / 1e6,
            });
        }
    }
    let ends = |i: usize| match &p.elements[i].data {
        ElementData::Beam(b) => p.beam_track(b),
        _ => None,
    };
    let mut guests: Vec<(usize, usize)> = Vec::new();
    for (i, on) in &path.beams {
        let (Some(way), Some(b)) = (ends(*i), &bodies[*i]) else {
            continue;
        };
        if on.iter().all(|x| x.contains(&On::Ground)) {
            continue;
        }
        let z = level(b.z1);
        let l = way.length();
        let mut line = Vec::new();
        for (t, q, on) in [(0.0, way.a, &on[0]), (1.0, way.b, &on[1])] {
            // only what is right there: an overhang rests farther in
            let here: Vec<usize> = on
                .iter()
                .filter_map(|x| match x {
                    On::Element(o) => Some(*o),
                    On::Ground => None,
                })
                .filter(|o| bodies[*o].as_ref().is_some_and(|o| o.near(q, BESIDE)))
                .collect();
            let host = here.iter().find(|o| ends(**o).is_some());
            let n = if let Some(c) = here.iter().find_map(|o| axis(*o)) {
                nodes.at(c, z)
            } else if let (Some(h), true) = (host, here.iter().all(|o| ends(*o).is_some())) {
                let h_way = ends(*h).unwrap_or(way);
                let n = nodes.at(h_way.at(along(q, &h_way) * h_way.length(), 0.0).0, z);
                guests.push((*h, n));
                n
            } else {
                nodes.at(q, z)
            };
            line.push((t, n));
        }
        // columns and walls it runs over
        let inner = |t: f64| t * l > SEAT / 2.0 && (1.0 - t) * l > SEAT / 2.0;
        for (o, _) in path.columns.iter().chain(&path.walls) {
            let Some(o) = bodies[*o].as_ref() else {
                continue;
            };
            if o.z0 > b.z0 - TOUCH || o.z1 < b.z0 - TOUCH || !o.meets(b) {
                continue;
            }
            if let Some(c) = axis(o.i) {
                let t = along(c, &way);
                if inner(t) && b.near(c, BESIDE) {
                    line.push((t, nodes.at(c, z)));
                }
            } else if let ElementData::Wall(w) = &p.elements[o.i].data
                && let Some(wall) = p.wall_track(&w.path)
            {
                let (ps, qs) = (way.points(), wall.points());
                let meet = ps.windows(2).find_map(|p| {
                    qs.windows(2).find_map(|q| {
                        let t = crossing(p[0], p[1], q[0], q[1])?;
                        Some(along(at(p[0], p[1], t), &way)).filter(|t| inner(*t))
                    })
                });
                if let Some(t) = meet {
                    line.push((t, nodes.at(way.at(t * l, 0.0).0, z)));
                }
            }
        }
        // a curved beam is as many straight ones as it has chords, less where something is near
        let near =
            |t: f64, line: &[(f64, usize)]| line.iter().any(|x| (x.0 - t).abs() * l < SEAT / 2.0);
        let turns = way.points();
        for k in 1..turns.len() - 1 {
            let t = k as f64 / (turns.len() - 1) as f64;
            if !near(t, &line) {
                line.push((t, nodes.at(way.at(t * l, 0.0).0, z)));
            }
        }
        lines.insert(*i, line);
    }
    // beams that carry beams, and beams that carry a column with no other below it
    for (i, on) in &path.columns {
        let no_post = on
            .iter()
            .all(|x| matches!(x, On::Element(o) if ends(*o).is_some()));
        if let (true, Some(q), Some(b)) = (no_post, posts(*i).map(|x| x.0), &bodies[*i]) {
            let n = nodes.at(q, level(b.z0));
            for (o, _) in &path.beams {
                if lines.contains_key(o)
                    && bodies[*o].as_ref().is_some_and(|o| {
                        (level(o.z1) - level(b.z0)).abs() < TOUCH && o.near(q, BESIDE)
                    })
                {
                    guests.push((*o, n));
                }
            }
        }
    }
    for (host, n) in guests {
        if let (Some(line), Some(way)) = (lines.get_mut(&host), ends(host)) {
            line.push((along(nodes.plan(n), &way), n));
        }
    }
    // beams that end on a column between its foot and its head
    let on_columns: Vec<usize> = (0..nodes.list.len()).collect();
    for (i, _) in &path.columns {
        let (Some((base, head)), Some(line)) = (posts(*i), lines.get_mut(i)) else {
            continue;
        };
        let (z0, z1) = (line[0].0, line[1].0);
        for n in &on_columns {
            let z = nodes.list[*n].at[2];
            let q = at(base, head, (z - z0) / (z1 - z0));
            if z > z0 + TOUCH && z < z1 - TOUCH && len(sub(nodes.plan(*n), q)) < TOUCH {
                line.push((z, *n));
            }
        }
    }
    let mut out = Analytical::default();
    for (i, mut line) in lines {
        line.sort_by(|a, b| a.0.total_cmp(&b.0));
        line.dedup_by_key(|x| x.1);
        let e = &p.elements[i];
        let section = match &e.data {
            ElementData::Column(c) => p.types.column.get(&c.column_type).map(|t| t.section),
            ElementData::Beam(b) => p.types.beam.get(&b.beam_type).map(|t| t.section),
            _ => None,
        };
        let Some(section) = section else { continue };
        let pieces = line.len().saturating_sub(1);
        for (k, w) in line.windows(2).enumerate() {
            out.members.push(Member {
                name: match pieces {
                    1 => e.id().to_string(),
                    _ => format!("{}#{}", e.id(), k + 1),
                },
                element: i,
                start: w[0].1,
                end: w[1].1,
                section,
            });
        }
    }
    // the plane of a surface that is part of a roof
    let mut planes: HashMap<usize, &Face> = HashMap::new();
    for s in &path.slabs {
        let (ElementData::Slab(x), Some(b)) = (&p.elements[s.slab].data, &bodies[s.slab]) else {
            continue;
        };
        let Some(Profile::Polygon { outer, holes }) = b.plan.first() else {
            continue;
        };
        // that of a dormer weighs on what carries the roof around it
        if s.on.contains(&On::Ground) || x.dormer.is_some() {
            continue;
        }
        // a roof: one surface for each face, without the eaves
        if let Some(r) = &g.items[s.slab].pitched {
            let thickness = p.types.slab.get(&x.slab_type).map_or(0.0, |t| t.core());
            for (k, f) in r.inner.iter().enumerate() {
                let corners = f.ring.iter().map(|q| nodes.at(*q, f.bottom(*q)));
                let along = f.climb.x.hypotenuse(f.climb.y).hypotenuse(1.0);
                let plan = Profile::Polygon {
                    outer: f.ring.clone(),
                    holes: Vec::new(),
                };
                planes.insert(surfaces.len(), f);
                surfaces.push(Surface {
                    name: format!("{}#{}", p.elements[s.slab].id(), k + 1),
                    element: s.slab,
                    thickness,
                    outline: corners.collect(),
                    holes: Vec::new(),
                    inner: Vec::new(),
                    area: plan.area() * along / 1e6,
                });
            }
            continue;
        }
        let z = level(b.z1);
        let mut ring = |r: &Vec<Point2>| r.iter().map(|q| nodes.at(*q, z)).collect::<Vec<_>>();
        surfaces.push(Surface {
            name: p.elements[s.slab].id().to_string(),
            element: s.slab,
            thickness: p.types.slab.get(&x.slab_type).map_or(0.0, |t| t.core()),
            outline: ring(outer),
            holes: holes.iter().map(ring).collect(),
            inner: Vec::new(),
            area: b.plan[0].area() / 1e6,
        });
    }
    // every node that lies in a surface belongs to it
    for (k, s) in surfaces.iter_mut().enumerate() {
        let Some(b) = &bodies[s.element] else {
            continue;
        };
        let own: Vec<usize> = s
            .outline
            .iter()
            .chain(s.holes.iter().flatten())
            .copied()
            .collect();
        let slab = p.elements[s.element].kind() == Kind::Slab;
        let (z0, z1) = own.iter().fold((f64::MAX, f64::MIN), |(a, b), n| {
            let z = nodes.list[*n].at[2];
            (a.min(z), b.max(z))
        });
        for (n, node) in nodes.list.iter().enumerate() {
            let (q, z) = (nodes.plan(n), node.at[2]);
            if z < z0 - TOUCH || z > z1 + TOUCH || own.contains(&n) {
                continue;
            }
            if let Some(f) = planes.get(&k) {
                if (z - f.bottom(q)).abs() < TOUCH && covers(&f.ring, &[q]) {
                    s.inner.push(n);
                }
                continue;
            }
            let within = match (slab, b.plan.first()) {
                (true, Some(Profile::Polygon { outer, holes })) => {
                    covers(outer, &[q]) && !holes.iter().any(|h| inside(q, h))
                }
                (true, _) => false,
                (false, _) => b.near(q, BESIDE),
            };
            if within {
                s.inner.push(n);
            }
        }
    }
    out.surfaces = surfaces;
    out.nodes = nodes.list;
    out.loads = loads(&out, &heads, down);
    out
}

/// Area of an upright ring of nodes over a wall's line, in m².
fn ring_area(ring: &[usize], nodes: &Nodes, line: &Track) -> f64 {
    let at = |n: usize| (line.local(nodes.plan(n)).0, nodes.list[n].at[2]);
    let twice: f64 = (0..ring.len())
        .map(|i| (at(ring[i]), at(ring[(i + 1) % ring.len()])))
        .map(|(a, b)| a.0 * b.1 - b.0 * a.1)
        .sum();
    (twice / 2.0).abs() / 1e6
}

fn part(w: Weight, share: f64) -> Weight {
    Weight {
        own: w.own * share,
        dead: w.dead * share,
        live: w.live * share,
    }
}

fn loads(a: &Analytical, heads: &HashMap<usize, Vec<usize>>, down: &TakeDown) -> Vec<Load> {
    let mut lines: HashMap<usize, Vec<(usize, Mm)>> = HashMap::new();
    for (k, m) in a.members.iter().enumerate() {
        lines.entry(m.element).or_default().push((k, a.length(m)));
    }
    let mut areas: HashMap<usize, Vec<usize>> = HashMap::new();
    for (k, s) in a.surfaces.iter().enumerate() {
        areas.entry(s.element).or_default().push(k);
    }
    let mut points: BTreeMap<usize, Weight> = BTreeMap::new();
    let mut out: Vec<Load> = Vec::new();
    // on the element itself if it is a member, otherwise on the heads of what carries it
    let mut whole: BTreeMap<usize, Weight> = BTreeMap::new();
    for f in &down.feet {
        whole.entry(f.element).or_default().own += f.own;
    }
    for x in &down.given {
        if lines.contains_key(&x.element) || areas.contains_key(&x.element) {
            whole.entry(x.element).or_default().add(x.load, 1.0);
        } else if let Some(h) = x.to.and_then(|t| heads.get(&t)) {
            for n in h {
                let w = points.entry(*n).or_default();
                w.add(x.load, 1.0 / h.len() as f64);
            }
        }
    }
    for (e, w) in whole {
        if let Some(pieces) = areas.get(&e) {
            let whole: f64 = pieces.iter().map(|k| a.surfaces[*k].area).sum();
            out.extend(pieces.iter().map(|k| Load {
                on: On3::Surface(*k),
                total: match pieces.len() {
                    1 => w,
                    _ => part(w, a.surfaces[*k].area / whole),
                },
            }));
        } else if let Some(pieces) = lines.get(&e) {
            let l: Mm = pieces.iter().map(|x| x.1).sum();
            out.extend(pieces.iter().map(|(k, x)| Load {
                on: On3::Member(*k),
                total: part(w, x / l),
            }));
        }
    }
    out.extend(points.into_iter().map(|(n, w)| Load {
        on: On3::Node(n),
        total: w,
    }));
    out
}

impl Analytical {
    /// Length of a member in mm.
    pub fn length(&self, m: &Member) -> Mm {
        let (a, b) = (self.nodes[m.start].at, self.nodes[m.end].at);
        (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
    }

    /// Nodes from which no way through members and surfaces leads to the ground.
    pub fn loose(&self) -> Vec<usize> {
        let mut up: Vec<usize> = (0..self.nodes.len()).collect();
        fn root(up: &mut [usize], mut n: usize) -> usize {
            while up[n] != n {
                up[n] = up[up[n]];
                n = up[n];
            }
            n
        }
        let mut join = |ns: &mut dyn Iterator<Item = usize>| {
            let Some(first) = ns.next() else { return };
            for n in ns {
                let (a, b) = (root(&mut up, first), root(&mut up, n));
                up[a.max(b)] = a.min(b);
            }
        };
        for m in &self.members {
            join(&mut [m.start, m.end].into_iter());
        }
        for s in &self.surfaces {
            join(&mut s.nodes().into_iter());
        }
        let held: Vec<usize> = (0..self.nodes.len())
            .filter(|n| self.nodes[*n].fixed)
            .map(|n| root(&mut up, n))
            .collect();
        (0..self.nodes.len())
            .filter(|n| !held.contains(&root(&mut up, *n)))
            .collect()
    }

    pub fn total(&self) -> Weight {
        let mut w = Weight::default();
        for l in &self.loads {
            w.add(l.total, 1.0);
        }
        w
    }

    /// The model as plain tables: (name, CSV text) of nodes, members, surfaces and loads.
    /// Lengths in mm, forces in kN, all loads downwards.
    pub fn csv(&self, p: &Project) -> [(&'static str, String); 4] {
        let list = |v: &[usize]| {
            let v: Vec<String> = v.iter().map(|n| format!("N{}", n + 1)).collect();
            v.join(" ")
        };
        let (mut n, mut m) = (
            String::from("node,x_mm,y_mm,z_mm,support\n"),
            String::from("member,start,end,type,width_mm,depth_mm,material\n"),
        );
        let (mut s, mut l) = (
            String::from("surface,type,thickness_mm,material,area_m2,outline,holes,inner\n"),
            String::from("case,on,name,value,unit,total_kN\n"),
        );
        for (k, x) in self.nodes.iter().enumerate() {
            let [a, b, c] = x.at.map(|v| (v * 1000.0).round() / 1000.0 + 0.0);
            let held = if x.fixed { "fixed" } else { "" };
            let _ = writeln!(n, "N{},{a},{b},{c},{held}", k + 1);
        }
        for x in &self.members {
            let (kind, name) = crate::type_name(p, x.element);
            let (w, d) = match x.section {
                Section::Rect { width, depth } => (width.to_string(), depth.to_string()),
                // a round one has a diameter only
                Section::Circle { diameter } => (diameter.to_string(), String::new()),
            };
            let material = crate::material(p, kind, name);
            let (a, b) = (x.start + 1, x.end + 1);
            let _ = writeln!(m, "{},N{a},N{b},{name},{w},{d},{material}", x.name);
        }
        for x in &self.surfaces {
            let (kind, name) = crate::type_name(p, x.element);
            let holes: Vec<String> = x.holes.iter().map(|h| list(h)).collect();
            let _ = writeln!(
                s,
                "{},{name},{},{},{:.4},{},{},{}",
                x.name,
                x.thickness,
                crate::material(p, kind, name),
                x.area,
                list(&x.outline),
                holes.join(" | "),
                list(&x.inner)
            );
        }
        for (case, of) in CASES {
            for x in &self.loads {
                let total = of(&x.total);
                if total <= 0.0 {
                    continue;
                }
                let (on, name, size, unit) = match x.on {
                    On3::Node(k) => ("node", format!("N{}", k + 1), 1.0, "kN"),
                    On3::Member(k) => {
                        let m = &self.members[k];
                        ("member", m.name.clone(), self.length(m) / 1000.0, "kN/m")
                    }
                    On3::Surface(k) => {
                        let s = &self.surfaces[k];
                        ("surface", s.name.clone(), s.area, "kN/m2")
                    }
                };
                let _ = writeln!(
                    l,
                    "{case},{on},{name},{:.6},{unit},{total:.4}",
                    total / size
                );
            }
        }
        [("nodes", n), ("members", m), ("surfaces", s), ("loads", l)]
    }
}

/// The three load cases and which part of a weight belongs to them.
pub type Part = fn(&Weight) -> f64;
pub const CASES: [(&str, Part); 3] = [
    ("own", |w| w.own),
    ("dead", |w| w.dead),
    ("live", |w| w.live),
];

impl Surface {
    /// All its nodes, each once: a hole may touch the edge or another hole.
    pub fn nodes(&self) -> Vec<usize> {
        let mut out = Vec::new();
        for n in self.outline.iter().chain(self.holes.iter().flatten()) {
            if !out.contains(n) {
                out.push(*n);
            }
        }
        out.extend(&self.inner);
        out
    }
}
