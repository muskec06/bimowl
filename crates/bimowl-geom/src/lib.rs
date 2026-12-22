// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! bimowl-geom: explicit 3D geometry of a resolved model, shared by the IFC, GLB and SVG
//! writers. Every element is a vertical prism (a plan profile extruded between two heights);
//! there is no solid kernel (D-003, D-024). Millimetres, z up, project zero at 0.
//!
//! Conventions (docs/LANGUAGE.md): walls are centred on their line; walls, columns and spaces
//! run to the next level unless a height is given (3000 on the top level); slab tops are at
//! the level, beam tops at the level minus drop. Walls are joined at corners, tees and
//! crossings ([`joins`]).

use bimowl_core::model::{
    Anchor, Arc, ArcEdge, Element, ElementData, ElementId, Frame, Infill, Kind, Mm, Opening,
    OpeningHost, Point2, Project, RailingType, Section, Worn,
};
use std::collections::{BTreeMap, HashMap};

pub mod film;
pub mod frames;
pub mod joins;
pub mod parking;
pub mod poly;
pub mod shots;
pub mod site;
pub mod slope;
pub mod sun;

pub use slope::Slope;

/// Height used for walls, columns and spaces on the top level when none is given.
pub const TOP_STOREY: Mm = 3000.0;
/// Maximum riser height used to divide a stair flight into steps.
pub const MAX_RISER: Mm = 175.0;

/// A plan profile.
#[derive(Debug, Clone, PartialEq)]
pub enum Profile {
    /// Closed polygon, counter-clockwise, with polygon holes.
    Polygon {
        outer: Vec<Point2>,
        holes: Vec<Vec<Point2>>,
    },
    Circle {
        center: Point2,
        radius: Mm,
    },
}

impl Profile {
    fn poly(outer: Vec<Point2>) -> Self {
        Profile::Polygon {
            outer: ccw(outer),
            holes: Vec::new(),
        }
    }

    /// Net area (outer minus holes).
    pub fn area(&self) -> Mm {
        match self {
            Profile::Polygon { outer, holes } => {
                signed_area(outer).abs() - holes.iter().map(|h| signed_area(h).abs()).sum::<Mm>()
            }
            Profile::Circle { radius, .. } => std::f64::consts::PI * radius * radius,
        }
    }

    /// Length of the outer boundary (holes not included).
    pub fn perimeter(&self) -> Mm {
        match self {
            Profile::Polygon { outer, .. } => (0..outer.len())
                .map(|i| dist(outer[i], outer[(i + 1) % outer.len()]))
                .sum(),
            Profile::Circle { radius, .. } => 2.0 * std::f64::consts::PI * radius,
        }
    }
}

/// A profile extruded from `z0` up to `z1`.
#[derive(Debug, Clone, PartialEq)]
pub struct Prism {
    pub profile: Profile,
    pub z0: Mm,
    pub z1: Mm,
}

impl Prism {
    pub fn volume(&self) -> Mm {
        self.profile.area() * (self.z1 - self.z0)
    }
}

/// Geometry of one element.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub id: ElementId,
    pub kind: Kind,
    /// Material word of the element's type, empty if none.
    pub material: String,
    pub solids: Vec<Prism>,
    /// Prisms cut out of the solids (openings, doors and windows hosted by a wall).
    pub voids: Vec<Prism>,
    /// A window, door or curtain wall in detail (`solids` is the whole of it); else empty.
    pub parts: Vec<Part>,
    /// Looks its type asks for.
    pub worn: Worn,
    /// The body of a wall that is outside on one side, if its type looks different there.
    pub sides: Option<Sides>,
    /// The exact body of a ramp; `solids` are then its slices.
    pub slope: Option<Slope>,
    /// The true curves behind runs of chords in its outline.
    pub arcs: Vec<Arc>,
}

/// Prisms of one material inside an element.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    /// A pane or leaf, not the frame.
    pub pane: bool,
    pub material: String,
    pub solids: Vec<Prism>,
}

impl Item {
    /// Solid volume minus voids (voids are assumed to lie inside the solids).
    pub fn net_volume(&self) -> Mm {
        self.solids.iter().map(Prism::volume).sum::<Mm>()
            - self.voids.iter().map(Prism::volume).sum::<Mm>()
    }
}

/// Geometry of a whole project, in model element order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Geometry {
    pub items: Vec<Item>,
}

impl Geometry {
    pub fn get(&self, id: &ElementId) -> Option<&Item> {
        self.items.iter().find(|i| i.id == *id)
    }
}

fn signed_area(p: &[Point2]) -> Mm {
    let n = p.len();
    (0..n)
        .map(|i| {
            let (a, b) = (p[i], p[(i + 1) % n]);
            a.x * b.y - b.x * a.y
        })
        .sum::<Mm>()
        / 2.0
}

fn ccw(mut p: Vec<Point2>) -> Vec<Point2> {
    if signed_area(&p) < 0.0 {
        p.reverse();
    }
    p
}

fn add(a: Point2, b: Point2, s: Mm) -> Point2 {
    Point2::new(a.x + b.x * s, a.y + b.y * s)
}

/// Rectangle around the segment `a`→`b`, `width` across it, between distances `u0..u1`
/// along it.
fn band(a: Point2, b: Point2, width: Mm, u0: Mm, u1: Mm) -> Vec<Point2> {
    let len = ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt().max(1e-9);
    let u = Point2::new((b.x - a.x) / len, (b.y - a.y) / len);
    let n = Point2::new(-u.y, u.x);
    let (s, e) = (add(a, u, u0), add(a, u, u1));
    vec![
        add(s, n, -width / 2.0),
        add(e, n, -width / 2.0),
        add(e, n, width / 2.0),
        add(s, n, width / 2.0),
    ]
}

fn dist(a: Point2, b: Point2) -> Mm {
    ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt()
}

struct Ctx<'a> {
    p: &'a Project,
}

impl Ctx<'_> {
    fn pt(&self, a: &Anchor) -> Point2 {
        self.p.grid.resolve(a).unwrap_or_default()
    }

    fn elevation(&self, level: &str) -> Mm {
        self.p.level(level).map_or(0.0, |l| l.elevation)
    }

    fn storey(&self, level: &str) -> Mm {
        self.p.storey_height(level).unwrap_or(TOP_STOREY)
    }

    /// Start, end, thickness and base of a wall on `level` named `name`.
    fn wall(&self, level: &str, name: &str) -> Option<(Point2, Point2, Mm, Mm)> {
        let e = self
            .p
            .elements_on(level)
            .find(|e| e.kind() == Kind::Wall && e.name == name)?;
        let ElementData::Wall(w) = &e.data else {
            return None;
        };
        let (a, b) = self.p.wall_endpoints(&w.path)?;
        let t = self
            .p
            .types
            .wall
            .get(&w.wall_type)
            .map_or(0.0, |t| t.thickness);
        Some((a, b, t, self.elevation(level)))
    }

    /// Void prism of a rectangular hole in a wall.
    fn wall_hole(
        &self,
        level: &str,
        wall: &str,
        at: Mm,
        width: Mm,
        sill: Mm,
        height: Mm,
    ) -> Option<(String, Prism)> {
        let (a, b, t, z) = self.wall(level, wall)?;
        let profile = Profile::poly(band(a, b, t, at, at + width));
        Some((
            wall.to_string(),
            Prism {
                profile,
                z0: z + sill,
                z1: z + sill + height,
            },
        ))
    }

    /// Frame and panes of a door or window in such a hole.
    fn in_hole(
        &self,
        (level, wall, at): (&str, &str, Mm),
        (width, height, z): (Mm, Mm, Mm),
        frame: Option<&Frame>,
        sill: bool,
    ) -> Vec<Part> {
        let (Some((a, b, thickness, _)), Some(f)) = (self.wall(level, wall), frame) else {
            return Vec::new();
        };
        let h = frames::Hole {
            a,
            b,
            at,
            width,
            height,
            thickness,
            z,
        };
        frames::parts(&h, f, sill)
    }

    fn arcs(&self, e: &Element) -> Vec<Arc> {
        let b = match &e.data {
            ElementData::Slab(s) => &s.boundary,
            ElementData::Space(s) => &s.boundary,
            ElementData::Opening(Opening {
                host: OpeningHost::Slab { boundary, .. },
            }) => boundary,
            _ => return Vec::new(),
        };
        let end = |i: usize| self.pt(&b[i % b.len()]);
        let arc = |x: &ArcEdge| Arc::new(end(x.from), end(x.from + x.steps), x.rise);
        e.arcs.iter().map(arc).collect()
    }

    fn polygon(&self, b: &[Anchor]) -> Vec<Point2> {
        b.iter().map(|a| self.pt(a)).collect()
    }
}

/// Height of a hand rail and of the lower rail.
const RAIL: Mm = 40.0;
/// Clear space under the infill.
const RAIL_GAP: Mm = 80.0;
/// Side of a bar and thickness of a glass panel.
const BAR: Mm = 12.0;
/// Largest distance between bar centres: no gap wider than 100 mm.
const BAR_STEP: Mm = 110.0;

/// Posts, hand rail and infill of a railing from `a` to `b` on a floor at `z`.
fn railing(t: &RailingType, a: Point2, b: Point2, z: Mm) -> Vec<Prism> {
    let len = dist(a, b);
    let part = |w: Mm, (u0, u1): (Mm, Mm), (z0, z1): (Mm, Mm)| Prism {
        profile: Profile::poly(band(a, b, w, u0, u1)),
        z0: z + z0,
        z1: z + z1,
    };
    let under = t.height - RAIL;
    let mut out = vec![part(t.post, (0.0, len), (under, t.height))];
    if len <= 2.0 * t.post || under <= RAIL_GAP + RAIL {
        return out;
    }
    let bays = (len / t.every.max(2.0 * t.post)).ceil().max(1.0);
    let step = (len - t.post) / bays;
    for i in 0..=bays as usize {
        let u = i as Mm * step;
        out.push(part(t.post, (u, u + t.post), (0.0, under)));
    }
    for i in 0..bays as usize {
        let (u0, u1) = (i as Mm * step + t.post, (i as Mm + 1.0) * step);
        match t.infill {
            Infill::Open => {}
            Infill::Glass => out.push(part(BAR, (u0, u1), (RAIL_GAP, under))),
            Infill::Bars => {
                out.push(part(BAR, (u0, u1), (RAIL_GAP, RAIL_GAP + RAIL)));
                let n = ((u1 - u0) / BAR_STEP).ceil();
                for k in 1..n as usize {
                    let u = u0 + (u1 - u0) * k as Mm / n;
                    let at = (u - BAR / 2.0, u + BAR / 2.0);
                    out.push(part(BAR, at, (RAIL_GAP + RAIL, under)));
                }
            }
        }
    }
    out
}

/// Builds the geometry of every element of `p`. Unknown references (which the resolver
/// rejects) give empty or zero-sized geometry rather than a panic.
pub fn build(p: &Project) -> Geometry {
    let cx = Ctx { p };
    let t = &p.types;
    let mut items: Vec<Item> = Vec::with_capacity(p.elements.len());
    // (level, wall name) → voids to cut; (level, slab name) → holes
    let mut wall_voids: HashMap<(String, String), Vec<Prism>> = HashMap::new();
    let mut slab_holes: HashMap<(String, String), Vec<Vec<Point2>>> = HashMap::new();
    let mut walls = BTreeMap::new();
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Wall(w) = &e.data else {
            continue;
        };
        let Some((a, b)) = p.wall_endpoints(&w.path) else {
            continue;
        };
        let th = t.wall.get(&w.wall_type).map_or(0.0, |x| x.thickness);
        let z = cx.elevation(&e.level);
        walls.insert(
            i,
            (a, b, th, (z, z + w.height.unwrap_or(cx.storey(&e.level)))),
        );
    }
    let spans = joins::spans(p, &walls);
    for (i, e) in p.elements.iter().enumerate() {
        let z = cx.elevation(&e.level);
        let storey = cx.storey(&e.level);
        let (mut material, mut solids) = (String::new(), Vec::new());
        let mut slope = None;
        let mut parts = Vec::new();
        match &e.data {
            ElementData::Wall(w) => {
                let wt = t.wall.get(&w.wall_type);
                material = wt.map(|x| x.material.clone()).unwrap_or_default();
                if let Some((a, b)) = p.wall_endpoints(&w.path) {
                    let th = wt.map_or(0.0, |x| x.thickness);
                    let pieces = spans
                        .get(&i)
                        .map_or_else(|| vec![(0.0, dist(a, b))], joins::Span::pieces);
                    for (u0, u1) in pieces {
                        solids.push(Prism {
                            profile: Profile::poly(band(a, b, th, u0, u1)),
                            z0: z,
                            z1: z + w.height.unwrap_or(storey),
                        });
                    }
                }
            }
            ElementData::Column(c) => {
                let ct = t.column.get(&c.column_type);
                material = ct.map(|x| x.material.clone()).unwrap_or_default();
                let at = cx.pt(&c.at);
                let profile = match ct.map(|x| x.section) {
                    Some(Section::Circle { diameter }) => Profile::Circle {
                        center: at,
                        radius: diameter / 2.0,
                    },
                    Some(Section::Rect { width, depth }) => {
                        let r = c.rotation.to_radians();
                        let (cs, sn) = (r.cos(), r.sin());
                        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
                        Profile::poly(
                            corners
                                .iter()
                                .map(|(sx, sy)| {
                                    let (x, y) = (sx * width / 2.0, sy * depth / 2.0);
                                    Point2::new(at.x + x * cs - y * sn, at.y + x * sn + y * cs)
                                })
                                .collect(),
                        )
                    }
                    None => Profile::poly(vec![at, at, at]),
                };
                solids.push(Prism {
                    profile,
                    z0: z,
                    z1: z + c.height.unwrap_or(storey),
                });
            }
            ElementData::Railing(r) => {
                if let (Some(rt), Some((a, b))) =
                    (t.railing.get(&r.railing_type), p.wall_endpoints(&r.path))
                {
                    material = rt.material.clone();
                    solids = railing(rt, a, b, z);
                }
            }
            ElementData::Slab(s) => {
                let st = t.slab.get(&s.slab_type);
                material = st.map(|x| x.material.clone()).unwrap_or_default();
                let profile = Profile::poly(cx.polygon(&s.boundary));
                solids.push(Prism {
                    profile,
                    z0: z - st.map_or(0.0, |x| x.thickness),
                    z1: z,
                });
            }
            ElementData::Beam(b) => {
                let bt = t.beam.get(&b.beam_type);
                material = bt.map(|x| x.material.clone()).unwrap_or_default();
                let (w, d) = match bt.map(|x| x.section) {
                    Some(Section::Rect { width, depth }) => (width, depth),
                    Some(Section::Circle { diameter }) => (diameter, diameter),
                    None => (0.0, 0.0),
                };
                let (a, e2) = (cx.pt(&b.start), cx.pt(&b.end));
                let top = z + b.top_offset;
                solids.push(Prism {
                    profile: Profile::poly(band(a, e2, w, 0.0, dist(a, e2))),
                    z0: top - d,
                    z1: top,
                });
            }
            ElementData::Door(d) => {
                let dt = t.door.get(&d.door_type);
                let (w, h) = dt.map_or((0.0, 0.0), |x| (x.width, x.height));
                if let Some((wall, v)) = cx.wall_hole(&e.level, &d.wall, d.at, w, 0.0, h) {
                    let place = (&*e.level, &*d.wall, d.at);
                    parts = cx.in_hole(place, (w, h, v.z0), dt.map(|x| &x.frame), false);
                    solids.push(v.clone());
                    wall_voids
                        .entry((e.level.clone(), wall))
                        .or_default()
                        .push(v);
                }
            }
            ElementData::Window(win) => {
                let wt = t.window.get(&win.window_type);
                let (w, h, s) = wt.map_or((0.0, 0.0, 0.0), |x| (x.width, x.height, x.sill));
                if let Some((wall, v)) =
                    cx.wall_hole(&e.level, &win.wall, win.at, w, win.sill.unwrap_or(s), h)
                {
                    let place = (&*e.level, &*win.wall, win.at);
                    parts = cx.in_hole(place, (w, h, v.z0), wt.map(|x| &x.frame), true);
                    solids.push(v.clone());
                    wall_voids
                        .entry((e.level.clone(), wall))
                        .or_default()
                        .push(v);
                }
            }
            ElementData::Opening(o) => match &o.host {
                OpeningHost::Wall {
                    wall,
                    at,
                    width,
                    height,
                    sill,
                } => {
                    if let Some((wall, v)) =
                        cx.wall_hole(&e.level, wall, *at, *width, *sill, *height)
                    {
                        solids.push(v.clone());
                        wall_voids
                            .entry((e.level.clone(), wall))
                            .or_default()
                            .push(v);
                    }
                }
                OpeningHost::Slab { slab, boundary } => {
                    let poly = ccw(cx.polygon(boundary));
                    let th = p.elements_on(&e.level).find_map(|s| match &s.data {
                        ElementData::Slab(sl) if s.name == *slab => {
                            t.slab.get(&sl.slab_type).map(|x| x.thickness)
                        }
                        _ => None,
                    });
                    solids.push(Prism {
                        profile: Profile::poly(poly.clone()),
                        z0: z - th.unwrap_or(0.0),
                        z1: z,
                    });
                    slab_holes
                        .entry((e.level.clone(), slab.clone()))
                        .or_default()
                        .push(poly);
                }
            },
            ElementData::Space(s) => {
                if s.massing {
                    material = "massing".into();
                }
                solids.push(Prism {
                    profile: Profile::poly(cx.polygon(&s.boundary)),
                    z0: z,
                    z1: z + storey,
                });
            }
            // after everything it has to keep clear of
            ElementData::Parking(_) => {}
            ElementData::Ramp(r) => {
                let body = Slope {
                    a: cx.pt(&r.start),
                    b: cx.pt(&r.end),
                    width: r.width,
                    za: z,
                    zb: cx.elevation(&r.to_level),
                    thickness: r.thickness,
                };
                solids = body.slices();
                slope = Some(body);
            }
            ElementData::Stair(s) => {
                let rise = cx.elevation(&s.to_level) - z;
                let n = (rise / MAX_RISER).ceil().max(1.0);
                let (a, b) = (cx.pt(&s.start), cx.pt(&s.end));
                let going = dist(a, b) / n;
                for i in 0..n as usize {
                    let u = i as Mm * going;
                    let profile = Profile::poly(band(a, b, s.width, u, u + going));
                    let r = rise / n;
                    solids.push(Prism {
                        profile,
                        z0: z + i as Mm * r,
                        z1: z + (i as Mm + 1.0) * r,
                    });
                }
            }
        }
        items.push(Item {
            id: e.id(),
            kind: e.kind(),
            material,
            solids,
            voids: Vec::new(),
            parts,
            worn: Worn::default(),
            sides: None,
            slope,
            arcs: cx.arcs(e),
        });
    }
    for (i, (it, e)) in items.iter_mut().zip(&p.elements).enumerate() {
        let key = (e.level.clone(), e.name.clone());
        match it.kind {
            Kind::Wall => {
                it.voids = wall_voids.remove(&key).unwrap_or_default();
                let ElementData::Wall(w) = &e.data else {
                    continue;
                };
                let curtain = t.wall.get(&w.wall_type).and_then(|x| x.curtain.as_ref());
                if let (Some(c), Some(&(a, b, thickness, z))) = (curtain, walls.get(&i)) {
                    let whole = || vec![(0.0, dist(a, b))];
                    let facade = frames::Facade {
                        a,
                        b,
                        thickness,
                        z,
                        pieces: spans.get(&i).map_or_else(whole, joins::Span::pieces),
                        axes: frames::crossings(&p.grid, a, b),
                    };
                    it.parts = frames::curtain(&facade, c, &it.voids);
                }
            }
            Kind::Slab => {
                if let (
                    Some(h),
                    Some(Prism {
                        profile: Profile::Polygon { holes, .. },
                        ..
                    }),
                ) = (slab_holes.remove(&key), it.solids.first_mut())
                {
                    *holes = h;
                }
            }
            _ => {}
        }
    }
    for (i, e) in p.elements.iter().enumerate() {
        let ty = e.type_name().unwrap_or_default().to_string();
        let Some(worn) = t.worn.get(&(e.kind(), ty)) else {
            continue;
        };
        items[i].worn = worn.clone();
        if let (true, Some(w)) = (
            worn.outside.is_some() || worn.inside.is_some(),
            walls.get(&i),
        ) {
            let &(a, b, thickness, z) = w;
            let out = outside(p, &items, e, (a, b, thickness));
            let pieces = spans
                .get(&i)
                .map_or_else(|| vec![(0.0, dist(a, b))], joins::Span::pieces);
            items[i].sides = out.map(|n| sides((a, b, thickness), z, &pieces, n));
        }
    }
    for (i, e) in p.elements.iter().enumerate() {
        if let ElementData::Parking(x) = &e.data {
            items[i].solids = parking::bays(p, &items, i, x, cx.elevation(&e.level));
        }
    }
    Geometry { items }
}

/// A wall split along its centre line into what is seen from outside and from inside.
#[derive(Debug, Clone, PartialEq)]
pub struct Sides {
    pub outside: Vec<Prism>,
    pub inside: Vec<Prism>,
}

/// How far beside a wall the floor is looked for.
const BESIDE: Mm = 100.0;

/// The side of a wall (`a` to `b`, thickness) with no floor on it while the other has one, at
/// most of three places along it. A level without a floor is told by the one above.
fn outside(p: &Project, items: &[Item], e: &Element, w: (Point2, Point2, Mm)) -> Option<Point2> {
    let floor = |level: &str| -> Vec<&Profile> {
        let on = p
            .elements
            .iter()
            .zip(items)
            .filter(|(x, _)| x.level == level);
        on.filter(|(x, _)| matches!(&x.data, ElementData::Slab(s) if !s.balcony))
            .flat_map(|(_, it)| it.solids.iter().map(|s| &s.profile))
            .collect()
    };
    let mut slabs = floor(&e.level);
    if slabs.is_empty() {
        let li = p.levels.iter().position(|l| l.name == e.level)?;
        slabs = floor(&p.levels.get(li + 1)?.name);
    }
    let (a, b, thickness) = w;
    let len = dist(a, b).max(1e-9);
    let n = Point2::new(-(b.y - a.y) / len, (b.x - a.x) / len);
    let over = |q: Point2| {
        slabs.iter().any(|s| match s {
            Profile::Polygon { outer, .. } => poly::inside(q, outer),
            Profile::Circle { .. } => false,
        })
    };
    let mut votes = 0;
    for k in [0.25, 0.5, 0.75] {
        let m = Point2::new(a.x + (b.x - a.x) * k, a.y + (b.y - a.y) * k);
        let d = thickness / 2.0 + BESIDE;
        votes += i32::from(over(add(m, n, -d))) - i32::from(over(add(m, n, d)));
    }
    match votes {
        2.. => Some(n),
        ..=-2 => Some(Point2::new(-n.x, -n.y)),
        _ => None,
    }
}

/// The two halves of a wall whose outside is towards `n`. Where it runs past its end point to
/// close a corner, the end is outside too: the wall it meets covers it from the room.
fn sides(w: (Point2, Point2, Mm), z: (Mm, Mm), pieces: &[(Mm, Mm)], n: Point2) -> Sides {
    let (a, b, thickness) = w;
    let len = dist(a, b);
    let half = |k: f64, u0: Mm, u1: Mm| {
        let d = k * thickness / 4.0;
        let poly = band(add(a, n, d), add(b, n, d), thickness / 2.0, u0, u1);
        Prism {
            profile: Profile::poly(poly),
            z0: z.0,
            z1: z.1,
        }
    };
    let mut s = Sides {
        outside: Vec::new(),
        inside: Vec::new(),
    };
    for &(u0, u1) in pieces {
        s.outside.push(half(1.0, u0, u1));
        let (from, to) = (u0.max(-u0), u1.min(2.0 * len - u1));
        if from >= to {
            s.outside.push(half(-1.0, u0, u1));
            continue;
        }
        s.inside.push(half(-1.0, from, to));
        for (e0, e1) in [(u0, from), (to, u1)] {
            if e1 > e0 {
                s.outside.push(half(-1.0, e0, e1));
            }
        }
    }
    s
}

#[cfg(test)]
mod tests;
