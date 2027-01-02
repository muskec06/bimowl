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

use bimowl_core::math::Exact;
use bimowl_core::model::dormer::Shape;
use bimowl_core::model::{
    Anchor, Arc, ArcEdge, Back, Climb, Element, ElementData, ElementId, Frame, Infill, Kind, Level,
    Mm, Opening, OpeningHost, Point2, Project, RailingType, Section, Stair, Track, Wall, Window,
    Worn,
};
use skylight::Skylight;
use std::collections::{BTreeMap, HashMap};

pub mod borders;
pub mod doors;
mod drains;
pub mod dress;
pub mod film;
pub mod finishes;
mod footings;
pub mod frames;
pub mod furniture;
pub mod garden;
pub mod hollow;
pub mod joins;
pub mod layers;
pub mod leans;
pub mod lining;
pub mod loft;
pub mod own;
pub mod parking;
pub mod passes;
pub mod plants;
pub mod plot;
pub mod poly;
mod rake;
pub mod roof;
pub mod runs;
pub mod shots;
pub mod site;
mod skylight;
pub mod slope;
pub mod steps;
pub mod sun;
pub mod terraces;

pub use layers::Strip;
pub use rake::Rake;
pub use roof::{Face, Pitched, Roof};
pub use slope::Slope;

/// Height used for walls, columns and spaces on the top level when none is given.
pub const TOP_STOREY: Mm = 3000.0;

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
    pub fn poly(outer: Vec<Point2>) -> Self {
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
    /// A window, door or curtain wall in detail (`solids` is the whole of it), or the ceiling in a
    /// room; else empty.
    pub parts: Vec<Part>,
    /// Where the layers of a wall or slab lie; empty for one material.
    pub layers: Vec<Strip>,
    /// Looks its type asks for.
    pub worn: Worn,
    /// The body of a wall that is outside on one side, if its type looks different there.
    pub sides: Option<Sides>,
    /// The exact body of a ramp; `solids` are then its slices. A curved one is `pitched` too.
    pub slope: Option<Slope>,
    /// The exact body of a leaning column or wall; `solids` are then its slices, from the foot up.
    pub rake: Option<Rake>,
    /// The exact holes of a wall that leans; its `voids` are slices of them.
    pub holes: Vec<Rake>,
    /// The exact body of a roof slab that falls or of a wall under one; `solids` are then its
    /// slices.
    pub pitched: Option<Pitched>,
    /// A room under a slope: its body in pieces from the floor up to the roof, each under one plane;
    /// `solids` is then its floor as high as the storey. Empty for others.
    pub loft: Vec<Face>,
    /// The exact bodies of a round run; `solids` are then boxes around them.
    pub tubes: Vec<Tube>,
    /// The true curves behind runs of chords in its outline.
    pub arcs: Vec<Arc>,
    /// So many of the last of its solids, or of its faces if it leans, are panes of glass in a frame of `material`.
    pub glazed: usize,
}

/// A piece of a round run, cut square where it starts; one with a bend at both ends is two.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tube {
    pub from: Point2,
    pub to: Point2,
    /// Height of the centre line.
    pub z: Mm,
    pub radius: Mm,
    /// How much longer it is per millimetre to the left of its way: the mitre of a bend.
    pub mitre: f64,
}

/// Prisms of one material inside an element.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    /// A pane or leaf, not the frame.
    pub pane: bool,
    /// One sees through it.
    pub glass: bool,
    /// Its look is its own, not that of the type.
    pub own: bool,
    /// Material or look.
    pub material: String,
    /// The look the style of the project gives it.
    pub look: Option<String>,
    pub solids: Vec<Prism>,
    /// What lies in a slope instead: the frame and the panes of a skylight.
    pub faces: Vec<Face>,
    /// … and that of a window or a door in a leaning wall.
    pub rakes: Vec<Rake>,
}

impl Part {
    /// Without what lies in a slope.
    pub fn volume(&self) -> Mm {
        let leaning = self.rakes.iter().flat_map(Rake::slices);
        let all = self.solids.iter().map(Prism::volume);
        all.sum::<Mm>() + leaning.map(|s| s.volume()).sum::<Mm>()
    }
}

impl Item {
    /// The lowest solids: what of a footing lies on the soil, without a wall going down to it.
    pub fn soles(&self) -> impl Iterator<Item = &Prism> + Clone {
        let low = self.solids.iter().map(|s| s.z0).fold(f64::MAX, f64::min);
        self.solids.iter().filter(move |s| s.z0 < low + 1.0)
    }

    /// The look or material a part shows: that of its type, else that of the style.
    pub fn shown<'a>(&'a self, part: &'a Part) -> &'a str {
        let own = self.worn.look.as_deref();
        let own = own.filter(|_| !part.glass && !part.own);
        own.or(part.look.as_deref()).unwrap_or(&part.material)
    }

    /// The highest place of a room, under a slope or not.
    pub fn top(&self) -> Mm {
        let of = |f: &Face| f.ring.iter().map(|q| f.top(*q)).fold(Mm::MIN, Mm::max);
        match self.loft.is_empty() {
            true => self.solids.iter().map(|s| s.z1).fold(Mm::MIN, Mm::max),
            false => self.loft.iter().map(of).fold(Mm::MIN, Mm::max),
        }
    }

    /// Where a room under a slope is at least so high over its floor, in convex pieces.
    pub fn higher(&self, than: Mm) -> Vec<Vec<Point2>> {
        let z = self.solids.first().map_or(0.0, |s| s.z0) + than;
        let all = self.loft.iter().map(|f| loft::higher(f, z));
        all.filter(|r| r.len() > 2).collect()
    }

    /// How high a room under a slope is over `q`; `None`: no slope, or outside.
    pub fn over(&self, q: Point2) -> Option<Mm> {
        let at = |q: Point2| {
            let all = self.loft.iter().filter(|f| poly::inside(q, &f.ring));
            all.map(|f| f.top(q)).reduce(Mm::max)
        };
        // where two pieces meet neither may hold it
        let near = [(1.0, 0.7), (-1.0, -0.7), (0.7, -1.0), (-0.7, 1.0)];
        let beside = |(x, y): (Mm, Mm)| at(Point2::new(q.x + x, q.y + y));
        at(q).or_else(|| near.into_iter().filter_map(beside).reduce(Mm::max))
    }

    /// Solid volume minus voids (voids are assumed to lie inside the solids).
    pub fn net_volume(&self) -> Mm {
        if let (false, Some(s)) = (self.loft.is_empty(), self.solids.first()) {
            return self.loft.iter().map(|f| loft::volume(f, s.z0)).sum();
        }
        self.solids.iter().map(Prism::volume).sum::<Mm>()
            - self.voids.iter().map(Prism::volume).sum::<Mm>()
    }
}

impl Item {
    /// An element without a body.
    pub fn empty(id: ElementId, kind: Kind) -> Item {
        Item {
            id,
            kind,
            material: String::new(),
            solids: Vec::new(),
            voids: Vec::new(),
            holes: Vec::new(),
            parts: Vec::new(),
            layers: Vec::new(),
            worn: Worn::default(),
            sides: None,
            slope: None,
            rake: None,
            pitched: None,
            loft: Vec::new(),
            tubes: Vec::new(),
            arcs: Vec::new(),
            glazed: 0,
        }
    }
}

/// Geometry of a whole project, in model element order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Geometry {
    pub items: Vec<Item>,
    /// Holes for runs; they are among the `voids` of their walls. None in an import.
    pub passes: Vec<passes::Pass>,
    /// Walls, guards, steps and earth of terraces: on the plot, not in the building.
    pub site: Vec<terraces::Part>,
    /// Ground, streets, paving and pools of a file read in; of a model they follow from its lines
    /// (`site::site`).
    pub land: Vec<site::Body>,
    /// The roofs of dormers.
    pub lids: Vec<lining::Lid>,
}

impl Geometry {
    /// The inside of the room `i` under a slope with the ceiling its use has; `None`: no slope.
    pub fn lining(&self, p: &Project, i: usize) -> Option<lining::Lining> {
        let ElementData::Space(_) = &p.elements[i].data else {
            return None;
        };
        let finish = p.worn(&p.elements[i]);
        let drop = finish.filter(|f| f.ceiling.is_some()).map(|f| f.drop);
        lining::lining(
            p,
            &self.items,
            &self.lids,
            i,
            drop.map_or(0.0, lining::deep),
        )
    }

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

/// Rectangle around the segment `a`→`b`, `width` across it, between distances `u0..u1`
/// along it.
fn band(a: Point2, b: Point2, width: Mm, u0: Mm, u1: Mm) -> Vec<Point2> {
    Track::line(a, b)
        .strip((-width / 2.0, width / 2.0), u0, u1)
        .0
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

    /// Line, thickness and base of a wall on `level` named `name`.
    fn wall(&self, level: &str, name: &str) -> Option<(Track, Mm, Mm)> {
        let e = self
            .p
            .elements_on(level)
            .find(|e| e.kind() == Kind::Wall && e.name == name)?;
        let ElementData::Wall(w) = &e.data else {
            return None;
        };
        let line = self.p.wall_track(&w.path)?;
        let t = self
            .p
            .types
            .wall
            .get(&w.wall_type)
            .map_or(0.0, |t| t.thickness);
        Some((line, t, self.elevation(level)))
    }

    /// A door, a window or an opening, if its wall leans.
    fn in_leaning(&self, e: &Element) -> Option<InLeaning> {
        let t = &self.p.types;
        let (name, at, size, sill, frame) = match &e.data {
            ElementData::Door(d) => {
                let ty = t.door.get(&d.door_type)?;
                (
                    &d.wall,
                    d.at,
                    (ty.width, ty.height),
                    ty.sill,
                    Some(&ty.frame),
                )
            }
            ElementData::Window(w) => {
                let ty = t.window.get(&w.window_type)?;
                let sill = w.sill.unwrap_or(ty.sill);
                (&w.wall, w.at, (ty.width, ty.height), sill, Some(&ty.frame))
            }
            ElementData::Opening(Opening {
                host:
                    OpeningHost::Wall {
                        wall,
                        at,
                        width,
                        height,
                        sill,
                    },
            }) => (wall, *at, (*width, *height), *sill, None),
            _ => return None,
        };
        let mut on = self.p.elements_on(&e.level);
        let wall = on.find_map(|x| match &x.data {
            ElementData::Wall(w) if x.name == *name => Some(w),
            _ => None,
        });
        let wall = wall.filter(|w| w.lean != 0.0)?;
        let (line, thickness, z) = self.wall(&e.level, name)?;
        if line.arc.is_some() {
            return None;
        }
        let tilt = leans::Tilt {
            line,
            thickness,
            z: (z, z + wall.height.unwrap_or_else(|| self.storey(&e.level))),
            lean: wall.lean,
        };
        let foot = z + sill;
        let window = e.kind() == Kind::Window;
        Some(InLeaning {
            wall: name.clone(),
            body: tilt.piece(
                thickness,
                (at, at + size.0),
                (foot, foot + size.1 / tilt.steep()),
            ),
            parts: frame.map_or_else(Vec::new, |f| {
                frames::tilted(&tilt, (at, foot), size, f, window)
            }),
        })
    }

    /// Void prism of a rectangular hole in a wall, and the arcs in its plan.
    fn wall_hole(
        &self,
        level: &str,
        wall: &str,
        at: Mm,
        width: Mm,
        sill: Mm,
        height: Mm,
    ) -> Option<(String, Prism, Vec<Arc>)> {
        let (line, t, z) = self.wall(level, wall)?;
        let (ring, arcs) = line.strip((-t / 2.0, t / 2.0), at, at + width);
        let profile = Profile::poly(ring);
        Some((
            wall.to_string(),
            Prism {
                profile,
                z0: z + sill,
                z1: z + sill + height,
            },
            arcs,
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
        let (Some((line, thickness, _)), Some(f)) = (self.wall(level, wall), frame) else {
            return Vec::new();
        };
        let h = frames::Hole {
            line,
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

/// What stands in a leaning wall: the wall, the hole through it and what fills it.
struct InLeaning {
    wall: String,
    body: Rake,
    parts: Vec<Part>,
}

/// Height of a hand rail and of the lower rail.
const RAIL: Mm = 40.0;
/// Clear space under the infill.
const RAIL_GAP: Mm = 80.0;
/// Side of a bar and thickness of a glass panel.
const BAR: Mm = 12.0;
/// Largest distance between bar centres: no gap wider than 100 mm.
const BAR_STEP: Mm = 110.0;
/// Pieces of a railing up a bend are no longer than this.
const CHORD: Mm = 300.0;

/// A part of a railing: how wide it is, from where to where along its line, how high.
type Stick = (Mm, (Mm, Mm), (Mm, Mm));

/// Posts, hand rail and infill of a railing so long.
fn railing_parts(t: &RailingType, len: Mm) -> Vec<Stick> {
    let under = t.height - RAIL;
    let mut out = vec![(t.post, (0.0, len), (under, t.height))];
    if len <= 2.0 * t.post || under <= RAIL_GAP + RAIL {
        return out;
    }
    let bays = (len / t.every.max(2.0 * t.post)).ceil().max(1.0);
    let step = (len - t.post) / bays;
    for i in 0..=bays as usize {
        let u = i as Mm * step;
        out.push((t.post, (u, u + t.post), (0.0, under)));
    }
    for i in 0..bays as usize {
        let (u0, u1) = (i as Mm * step + t.post, (i as Mm + 1.0) * step);
        match t.infill {
            Infill::Open => {}
            Infill::Glass => out.push((BAR, (u0, u1), (RAIL_GAP, under))),
            Infill::Bars => {
                out.push((BAR, (u0, u1), (RAIL_GAP, RAIL_GAP + RAIL)));
                let n = ((u1 - u0) / BAR_STEP).ceil();
                for k in 1..n as usize {
                    let u = u0 + (u1 - u0) * k as Mm / n;
                    let at = (u - BAR / 2.0, u + BAR / 2.0);
                    out.push((BAR, at, (RAIL_GAP + RAIL, under)));
                }
            }
        }
    }
    out
}

/// How many of the last parts of a railing so long are glass in a frame, each in pieces no longer than `longest`.
fn panes(t: &RailingType, len: Mm, longest: Mm) -> usize {
    if t.infill != Infill::Glass || t.material == "glass" {
        return 0;
    }
    let all = railing_parts(t, len).into_iter().filter(|x| x.0 == BAR);
    all.map(|(_, (u0, u1), _)| ((u1 - u0) / longest).ceil().max(1.0) as usize)
        .sum()
}

/// A railing on a floor at `z`.
fn railing(t: &RailingType, line: &Track, z: Mm) -> Vec<Prism> {
    let part = |(w, (u0, u1), (z0, z1)): Stick| Prism {
        profile: Profile::poly(line.strip((-w / 2.0, w / 2.0), u0, u1).0),
        z0: z + z0,
        z1: z + z1,
    };
    let parts = railing_parts(t, line.length());
    parts.into_iter().map(part).collect()
}

/// A railing that climbs from `foot` at the start of its line to that at its end: every part
/// leans with it.
fn climbing(t: &RailingType, line: &Track, foot: [Mm; 2]) -> Pitched {
    let len = line.length().max(1e-9);
    let k = (foot[1] - foot[0]) / len;
    // straight pieces of an arc
    let longest = if line.arc.is_some() { CHORD } else { f64::MAX };
    let mut faces = Vec::new();
    for (w, (u0, u1), (z0, z1)) in railing_parts(t, len) {
        let n = ((u1 - u0) / longest).ceil().max(1.0);
        for i in 0..n as usize {
            let at = |i: usize| u0 + (u1 - u0) * i as Mm / n;
            let (from, to) = (at(i), at(i + 1));
            let mid = Mm::midpoint(from, to);
            let (q, way) = line.at(mid, 0.0);
            let corners = [(from, -w), (to, -w), (to, w), (from, w)];
            faces.push(roof::Face {
                ring: corners.map(|(u, v)| line.at(u, v / 2.0).0).to_vec(),
                at: q,
                z: foot[0] + k * mid + z1,
                climb: Point2::new(way.x * k, way.y * k),
                foot: roof::Foot::Under(z1 - z0),
            });
        }
    }
    let half = t.post / 2.0;
    Pitched {
        plan: Profile::poly(line.strip((-half, half), 0.0, len).0),
        faces,
        inner: Vec::new(),
        curved: false,
        uncut: Vec::new(),
    }
}

/// Steps of the first flight, the landing, steps of the second flight. With an odd number of
/// risers the second one ends a step early: the rest of its strip is floor.
fn turning(c: &Climb, back: &Back, width: Mm, z: Mm) -> Vec<Prism> {
    let (a, d) = (c.walk[0], c.walk[3]);
    let first = Stair::first(c.risers).max(2);
    let (treads, h) = (first - 1, c.riser);
    let far = treads as Mm * c.tread;
    let l = dist(a, c.walk[1]);
    let to = |q: Point2, u: Mm| {
        let (b, t) = (c.walk[1], u / l);
        Point2::new(q.x + (b.x - a.x) * t, q.y + (b.y - a.y) * t)
    };
    let step = |from: Point2, to: Point2, u: Mm, n: usize| Prism {
        profile: Profile::poly(band(from, to, width, u, u + c.tread)),
        z0: z + (n - 1) as Mm * h,
        z1: z + n as Mm * h,
    };
    let up = (0..treads).map(|i| step(a, to(a, far), i as Mm * c.tread, i + 1));
    let mut all: Vec<Prism> = up.collect();
    // across both flights, from the outer side of one to that of the other
    let mid = |u: Mm| {
        let (p, q) = (to(a, u), to(d, u));
        Point2::new((p.x + q.x) / 2.0, (p.y + q.y) / 2.0)
    };
    let (from, end) = (mid(far), mid(far + back.landing));
    all.push(Prism {
        profile: Profile::poly(band(
            from,
            end,
            back.beside.abs() + width,
            0.0,
            back.landing,
        )),
        z0: z + treads as Mm * h,
        z1: z + first as Mm * h,
    });
    let down = |i: usize| {
        step(
            to(d, far),
            d,
            i as Mm * c.tread,
            (first + i + 1).min(c.risers),
        )
    };
    all.extend((0..treads).map(down));
    all
}

/// Builds the geometry of every element of `p`. Unknown references (which the resolver
/// rejects) give empty or zero-sized geometry rather than a panic.
pub fn build(p: &Project) -> Geometry {
    let cx = Ctx { p };
    let t = &p.types;
    let mut items: Vec<Item> = Vec::with_capacity(p.elements.len());
    // (level, wall name) → voids to cut; (level, slab name) → holes
    let mut wall_voids: HashMap<(String, String), Vec<Prism>> = HashMap::new();
    let mut wall_holes: HashMap<(String, String), Vec<Rake>> = HashMap::new();
    let mut slab_holes: HashMap<(String, String), Vec<Vec<Point2>>> = HashMap::new();
    // (level, roof) of every slab that falls
    let mut roofs: Vec<(&str, usize, Roof)> = p
        .elements
        .iter()
        .enumerate()
        .filter_map(|(i, e)| {
            let ElementData::Slab(s) = &e.data else {
                return None;
            };
            let th = t.slab.get(&s.slab_type).map_or(0.0, |x| x.thickness);
            let (ring, z) = (cx.polygon(&s.boundary), cx.elevation(&e.level));
            let pitch = s.pitch.as_ref().filter(|_| ring.len() > 2)?;
            Some((e.level.as_str(), i, Roof::new(ring, pitch, th, z)))
        })
        .collect();
    // those of dormers, on the roofs they come out of
    let mut dormers: HashMap<(&str, &str), (Shape, Mm)> = HashMap::new();
    let mut lids: Vec<lining::Lid> = Vec::new();
    let own = |e: &Element| match &e.data {
        ElementData::Slab(s) => s.dormer.clone().zip(s.pitch.clone()),
        _ => None,
    };
    for i in 0..roofs.len() {
        let (level, at) = (roofs[i].0, roofs[i].1);
        let Some((d, pitch)) = own(&p.elements[at]) else {
            continue;
        };
        let mut below = roofs.iter().filter(|r| r.0 == level && r.1 != at);
        let below = below.find(|r| p.elements[r.1].name == d.roof).map(|r| &r.2);
        let mid = cx.pt(&d.at);
        let (Some(below), ElementData::Slab(s)) = (below, &p.elements[at].data) else {
            continue;
        };
        let deep = t.slab.get(&s.slab_type).map_or(0.0, |x| x.thickness);
        let thick = [
            below.upright(),
            deep * (pitch.percent / 100.0).hypotenuse(1.0),
        ];
        let slope = below.face(mid).map_or(1.0, |f| f.percent() / 100.0);
        let shape = Shape::new(&d, &pitch, slope, thick, mid);
        let foot = below.underside(mid);
        roofs[i].2 = Roof::dormer(&shape, foot);
        dormers.insert((level, &p.elements[at].name), (shape, foot));
        lids.push((at, shape, foot));
    }
    let dormer = |e: &Element, w: &Wall| {
        let name = w.dormer.as_deref()?;
        dormers.get(&(e.level.as_str(), name)).copied()
    };
    // the holes in them, with how low and how high they reach, and the windows that lie in slabs
    let mut through: HashMap<usize, (Mm, Mm)> = HashMap::new();
    let mut skylights: HashMap<usize, Skylight> = HashMap::new();
    for (i, e) in p.elements.iter().enumerate() {
        let (slab, light) = match &e.data {
            ElementData::Opening(Opening {
                host: OpeningHost::Slab { slab, .. },
            }) => (slab, None),
            ElementData::Window(w) => match &w.lies {
                Some(l) => (&l.slab, Some((l, t.window.get(&w.window_type)))),
                None => continue,
            },
            _ => continue,
        };
        let host = |r: &&mut (&str, usize, Roof)| r.0 == e.level && p.elements[r.1].name == *slab;
        let mut roof = roofs.iter_mut().find(host).map(|r| &mut r.2);
        let hole = match (&e.data, light) {
            (_, Some((l, ty))) => {
                let size = ty.map_or((0.0, 0.0), |x| (x.width, x.height));
                let z = cx.elevation(&e.level);
                let s = Skylight::new(roof.as_deref(), cx.pt(&l.at), z, size);
                let hole = s.hole();
                skylights.insert(i, s);
                hole
            }
            (ElementData::Opening(o), _) => match &o.host {
                OpeningHost::Slab { boundary, .. } => ccw(cx.polygon(boundary)),
                OpeningHost::Wall { .. } => continue,
            },
            _ => continue,
        };
        if let Some(z) = roof.as_mut().and_then(|r| r.cut(&hole)) {
            through.insert(i, z);
        }
    }
    // how deep the slab of a name is
    let depth = |level: &str, slab: &str| {
        let mut on = p.elements_on(level);
        let ty = on.find_map(|s| match &s.data {
            ElementData::Slab(x) if s.name == slab => Some(&x.slab_type),
            _ => None,
        });
        ty.and_then(|n| t.slab.get(n)).map_or(0.0, |x| x.thickness)
    };
    // the one over the middle of a wall that goes up to it
    let roof_over = |e: &Element, w: &Wall, line: &Track| {
        let mid = line.at(line.length() / 2.0, 0.0).0;
        // the roof of its own level, or that over its storey
        let on = |level: &str| {
            let mut on = roofs.iter().filter(|r| w.under && r.0 == level);
            match &w.dormer {
                Some(name) => on.find(|r| p.elements[r.1].name == *name),
                None => on.find(|r| r.2.covers(mid)),
            }
        };
        let over = || p.level_above(&e.level).and_then(|l| on(&l.name));
        on(&e.level).or_else(over).map(|r| &r.2)
    };
    let mut walls = BTreeMap::new();
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Wall(w) = &e.data else {
            continue;
        };
        let Some(line) = p.wall_track(&w.path) else {
            continue;
        };
        // a dormer has no corners with the walls of the rooms under it
        if w.dormer.is_some() {
            continue;
        }
        let th = t.wall.get(&w.wall_type).map_or(0.0, |x| x.thickness);
        let z = cx.elevation(&e.level);
        let top = match roof_over(e, w, &line) {
            Some(r) => r.highest(&line).max(z),
            None if w.under => z,
            None => z + w.height.unwrap_or(cx.storey(&e.level)),
        };
        walls.insert(i, (line, th, (z, top)));
    }
    let over = |i: usize, q: Point2| {
        let (e, (line, ..)) = (&p.elements[i], walls.get(&i)?);
        match &e.data {
            ElementData::Wall(w) => roof_over(e, w, line).map(|r| r.underside(q)),
            _ => None,
        }
    };
    let spans = joins::spans(p, &walls, &over);
    let mut footings = footings::solids(p);
    for (i, e) in p.elements.iter().enumerate() {
        let z = cx.elevation(&e.level);
        let storey = cx.storey(&e.level);
        let (mut material, mut solids) = (String::new(), Vec::new());
        let mut slope = None;
        let mut rake = None;
        let mut pitched = None;
        let mut parts = Vec::new();
        let mut arcs = cx.arcs(e);
        let mut glazed = 0;
        if let Some(x) = cx.in_leaning(e) {
            let mid = (x.body.z0 + x.body.z1) / 2.0;
            // for all that reads plain holes: one of the same size, where it is half way up
            let plain = Prism {
                profile: x.body.at(mid),
                z0: x.body.z0,
                z1: x.body.z1,
            };
            let key = (e.level.clone(), x.wall);
            let voids = wall_voids.entry(key.clone()).or_default();
            voids.extend(x.body.slices());
            wall_holes.entry(key).or_default().push(x.body.clone());
            items.push(Item {
                solids: vec![plain],
                parts: x.parts,
                rake: Some(x.body),
                ..Item::empty(e.id(), e.kind())
            });
            continue;
        }
        match &e.data {
            ElementData::Wall(w) => {
                let wt = t.wall.get(&w.wall_type);
                material = wt.map(|x| x.material.clone()).unwrap_or_default();
                if let Some(line) = p.wall_track(&w.path) {
                    let th = wt.map_or(0.0, |x| x.thickness);
                    let pieces = spans
                        .get(&i)
                        .map_or_else(|| vec![(0.0, line.length())], joins::Span::pieces);
                    if w.under {
                        let r = roof_over(e, w, &line);
                        pitched = match dormer(e, w) {
                            Some((d, foot)) if d.is_cheek(&line) => {
                                Some(roof::cheek(&d, &line, foot))
                            }
                            on => {
                                let z = on.map_or(z, |x| x.1);
                                r.and_then(|r| r.wall(&line, th / 2.0, &pieces, z))
                            }
                        };
                        solids = pitched.as_ref().map(Pitched::slices).unwrap_or_default();
                    }
                    if w.lean != 0.0 {
                        let top = z + w.height.unwrap_or(storey);
                        let ends = leans::ends(p, &walls, i);
                        let body = leans::wall(&line, th, (z, top), w.lean, &pieces, ends);
                        arcs.extend(body.1);
                        solids = body.0.slices();
                        rake = Some(body.0);
                    }
                    let upright = !w.under && w.lean == 0.0;
                    for (u0, u1) in pieces.into_iter().filter(|_| upright) {
                        let (ring, round) = line.strip((-th / 2.0, th / 2.0), u0, u1);
                        arcs.extend(round);
                        solids.push(Prism {
                            profile: Profile::poly(ring),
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
                        let (cs, sn) = (r.cosine(), r.sine());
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
                let z1 = z + c.height.unwrap_or(storey);
                if c.lean == Point2::default() {
                    solids.push(Prism { profile, z0: z, z1 });
                } else {
                    let body = Rake {
                        foot: profile,
                        lean: c.lean,
                        head: None,
                        z0: z,
                        z1,
                    };
                    solids = body.slices();
                    rake = Some(body);
                }
            }
            ElementData::Railing(r) => {
                if let (Some(rt), Some(line)) =
                    (t.railing.get(&r.railing_type), p.wall_track(&r.path))
                {
                    material = rt.material.clone();
                    match r.foot {
                        Some([a, b]) if (a - b).abs() > 1.0 => {
                            let body = climbing(rt, &line, [z + a, z + b]);
                            let bend = if line.arc.is_some() { CHORD } else { f64::MAX };
                            glazed = panes(rt, line.length(), bend);
                            solids = body.slices();
                            pitched = Some(body);
                        }
                        foot => {
                            solids = railing(rt, &line, z + foot.map_or(0.0, |f| f[0]));
                            glazed = panes(rt, line.length(), f64::MAX);
                        }
                    }
                    let half = rt.post / 2.0;
                    arcs.extend(line.strip((-half, half), 0.0, line.length()).1);
                }
            }
            ElementData::Slab(s) => {
                let st = t.slab.get(&s.slab_type);
                material = st.map(|x| x.material.clone()).unwrap_or_default();
                if let Some(r) = roofs.iter().find(|r| r.1 == i) {
                    solids = r.2.slab().slices();
                    pitched = Some(r.2.slab().clone());
                } else {
                    solids.push(Prism {
                        profile: Profile::poly(cx.polygon(&s.boundary)),
                        z0: z - st.map_or(0.0, |x| x.thickness),
                        z1: z,
                    });
                }
            }
            ElementData::Beam(b) => {
                let bt = t.beam.get(&b.beam_type);
                material = bt.map(|x| x.material.clone()).unwrap_or_default();
                let (w, d) = match bt.map(|x| x.section) {
                    Some(Section::Rect { width, depth }) => (width, depth),
                    Some(Section::Circle { diameter }) => (diameter, diameter),
                    None => (0.0, 0.0),
                };
                let line = Track::bow(cx.pt(&b.start), cx.pt(&b.end), b.rise);
                let top = z + b.top_offset;
                let (ring, round) = line.strip((-w / 2.0, w / 2.0), 0.0, line.length());
                arcs.extend(round);
                solids.push(Prism {
                    profile: Profile::poly(ring),
                    z0: top - d,
                    z1: top,
                });
            }
            ElementData::Door(d) => {
                let dt = t.door.get(&d.door_type);
                let (w, h, s) = dt.map_or((0.0, 0.0, 0.0), |x| (x.width, x.height, x.sill));
                if let Some((wall, v, round)) = cx.wall_hole(&e.level, &d.wall, d.at, w, s, h) {
                    let place = (&*e.level, &*d.wall, d.at);
                    parts = cx.in_hole(place, (w, h, v.z0), dt.map(|x| &x.frame), false);
                    arcs.extend(round);
                    solids.push(v.clone());
                    wall_voids
                        .entry((e.level.clone(), wall))
                        .or_default()
                        .push(v);
                }
            }
            ElementData::Window(Window {
                window_type,
                lies: Some(lies),
                ..
            }) => {
                if let Some(s) = skylights.get(&i) {
                    let (z0, z1) =
                        (through.get(&i).copied()).unwrap_or((z - depth(&e.level, &lies.slab), z));
                    let hole = s.hole();
                    solids.push(Prism {
                        profile: Profile::poly(hole.clone()),
                        z0,
                        z1,
                    });
                    if let Some(ty) = t.window.get(window_type) {
                        parts = frames::skylight(s, &ty.frame);
                    }
                    pitched = Some(s.body());
                    slab_holes
                        .entry((e.level.clone(), lies.slab.clone()))
                        .or_default()
                        .push(hole);
                }
            }
            ElementData::Window(win) => {
                let wt = t.window.get(&win.window_type);
                let (w, h, s) = wt.map_or((0.0, 0.0, 0.0), |x| (x.width, x.height, x.sill));
                if let Some((wall, v, round)) =
                    cx.wall_hole(&e.level, &win.wall, win.at, w, win.sill.unwrap_or(s), h)
                {
                    // round a corner the panes of both walls meet
                    let (mut at, mut long) = (win.at, w);
                    if win.corner[0].is_some() {
                        long += at + frames::DEPTH / 2.0;
                        at = -frames::DEPTH / 2.0;
                    }
                    let line = cx.wall(&e.level, &win.wall).map(|x| (x.0, x.1));
                    if let (Some(_), Some((line, _))) = (win.corner[1], line) {
                        long = line.length() + frames::DEPTH / 2.0 - at;
                    }
                    let place = (&*e.level, &*win.wall, at);
                    parts = cx.in_hole(place, (long, h, v.z0), wt.map(|x| &x.frame), true);
                    if let (Some((line, th)), Some(frame)) = (line, parts.first_mut()) {
                        let ends = [0.0, line.length()];
                        let posts = ends.iter().zip(win.corner);
                        frame.solids.extend(posts.filter_map(|(u, left)| {
                            let (d, side) = (frames::DEPTH / 2.0, if left? { 1.0 } else { -1.0 });
                            let (a, b) = (side * d, side * th / 2.0);
                            let across = (a.min(b), a.max(b));
                            Some(Prism {
                                profile: Profile::poly(line.strip(across, u - d, u + d).0),
                                ..v
                            })
                        }));
                    }
                    arcs.extend(round);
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
                    if let Some((wall, v, round)) =
                        cx.wall_hole(&e.level, wall, *at, *width, *sill, *height)
                    {
                        arcs.extend(round);
                        solids.push(v.clone());
                        wall_voids
                            .entry((e.level.clone(), wall))
                            .or_default()
                            .push(v);
                    }
                }
                OpeningHost::Slab { slab, boundary } => {
                    let poly = ccw(cx.polygon(boundary));
                    let flat = || (z - depth(&e.level, slab), z);
                    let (z0, z1) = through.get(&i).copied().unwrap_or_else(flat);
                    solids.push(Prism {
                        profile: Profile::poly(poly.clone()),
                        z0,
                        z1,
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
            // their place depends on what is above
            ElementData::Parking(_) => {}
            ElementData::Footing(x) => {
                let of = t.footing.get(&x.footing_type);
                material = of.map(|x| x.material.clone()).unwrap_or_default();
                solids = footings.remove(&i).unwrap_or_default();
            }
            // from the roof to what is below it: after all slabs
            ElementData::Drain(x) => {
                let of = t.drain.get(&x.drain_type);
                material = of.map(|x| x.material.clone()).unwrap_or_default();
            }
            ElementData::Lift(x) => {
                material = "steel".into();
                solids.push(Prism {
                    profile: Profile::poly(cx.polygon(&x.car)),
                    z0: z,
                    z1: z + t.lift.get(&x.lift_type).map_or(2200.0, |t| t.height),
                });
            }
            ElementData::Piece(x) => {
                material = furniture::material(t, &x.piece_type).to_string();
            }
            ElementData::Run(r) => {
                let of = t.run.get(&(r.kind, r.run_type.clone()));
                material = of.map(|x| x.material.clone()).unwrap_or_default();
            }
            ElementData::Ramp(r) => {
                let line = p
                    .ramp_track(r)
                    .unwrap_or(Track::line(cx.pt(&r.start), cx.pt(&r.end)));
                let body = Slope {
                    line,
                    width: r.width,
                    za: z,
                    zb: cx.elevation(&r.to_level),
                    thickness: r.thickness,
                    ease: r.ease,
                    people: r.people,
                };
                solids = body.slices();
                arcs = body.arcs();
                pitched = body.winding();
                slope = Some(body);
            }
            ElementData::Stair(s) if s.back.is_some() => {
                if let (Some(climb), Some(back)) = (p.climb(&e.level, s), &s.back) {
                    solids = turning(&climb, back, s.width, z);
                }
            }
            ElementData::Stair(s) => {
                let rise = cx.elevation(&s.to_level) - z;
                let n = bimowl_core::model::Stair::risers(rise, s.riser) as Mm;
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
        if let ElementData::Stair(s) = &e.data
            && let Some(st) = t.stair.get(&s.stair_type)
        {
            material = st.material.clone();
            parts = steps::made(p, e, &solids).unwrap_or_default();
            steps::thin(st, &mut solids);
        }
        items.push(Item {
            id: e.id(),
            kind: e.kind(),
            material,
            solids,
            voids: Vec::new(),
            holes: Vec::new(),
            parts,
            layers: Vec::new(),
            worn: Worn::default(),
            sides: None,
            slope,
            rake,
            pitched,
            loft: Vec::new(),
            tubes: Vec::new(),
            arcs,
            glazed,
        });
    }
    for (i, (it, e)) in items.iter_mut().zip(&p.elements).enumerate() {
        let key = (e.level.clone(), e.name.clone());
        match it.kind {
            Kind::Wall => {
                it.voids = wall_voids.remove(&key).unwrap_or_default();
                it.holes = wall_holes.remove(&key).unwrap_or_default();
                let ElementData::Wall(w) = &e.data else {
                    continue;
                };
                let curtain = t.wall.get(&w.wall_type).and_then(|x| x.curtain.as_ref());
                if let (Some(c), Some(&(line, thickness, z))) = (curtain, walls.get(&i)) {
                    let whole = || vec![(0.0, line.length())];
                    let facade = frames::Facade {
                        line,
                        thickness,
                        z,
                        pieces: spans.get(&i).map_or_else(whole, joins::Span::pieces),
                        axes: frames::crossings(&p.grid, &line),
                        storey: p.levels.iter().position(|l| l.name == e.level).unwrap_or(0),
                    };
                    match c.blades {
                        // what stands there is the blades, not the band they fill
                        Some(b) => {
                            it.solids = frames::screen(&facade, c, b, &it.voids);
                            it.voids.clear();
                        }
                        None => it.parts = frames::curtain(&facade, c, &it.voids, t),
                    }
                }
            }
            // the faces of a pitched one have their holes already
            Kind::Slab if it.pitched.is_some() => {}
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
    let floors = Floors::of(p, &items);
    for (i, e) in p.elements.iter().enumerate() {
        let (all, th) = match &e.data {
            ElementData::Wall(w) => match t.wall.get(&w.wall_type) {
                Some(t) if !t.layers.is_empty() => (&t.layers, t.thickness),
                _ => continue,
            },
            ElementData::Slab(s) => {
                if let Some(t) = t
                    .slab
                    .get(&s.slab_type)
                    .filter(|_| items[i].pitched.is_none())
                {
                    items[i].layers = layers::strips(&t.layers, 0.0, -1.0);
                }
                continue;
            }
            _ => continue,
        };
        let Some((line, ..)) = walls.get(&i).filter(|_| items[i].rake.is_none()) else {
            continue;
        };
        // the first layer is outside; between rooms it is on the left
        let way = match outside(p, &floors, e, (line, th)) {
            Faces::Outside(false) => 1.0,
            _ => -1.0,
        };
        items[i].layers = layers::strips(all, -way * th / 2.0, way);
    }
    for (i, body) in loft::lofts(p, &items) {
        items[i].loft = body;
    }
    for (i, part) in layers::ceilings(p, &items, &lids) {
        items[i].parts.push(part);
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
            if items[i].pitched.is_some() || items[i].rake.is_some() {
                continue;
            }
            let &(line, thickness, z) = w;
            let out = outside(p, &floors, e, (&line, thickness));
            let pieces = spans
                .get(&i)
                .map_or_else(|| vec![(0.0, line.length())], joins::Span::pieces);
            items[i].sides = match out {
                Faces::Outside(left) => Some(sides((&line, thickness), z, &pieces, left)),
                Faces::Free => Some(Sides {
                    outside: items[i].solids.clone(),
                    inside: Vec::new(),
                }),
                Faces::Inside => None,
            };
        }
    }
    for (i, e) in p.elements.iter().enumerate() {
        if let ElementData::Parking(x) = &e.data {
            items[i].solids = parking::bays(p, &items, i, x, cx.elevation(&e.level));
        }
    }
    for (i, e) in p.elements.iter().enumerate() {
        if let ElementData::Run(r) = &e.data {
            let next = p.level_above(&e.level).map(|l| l.elevation);
            let next = next.unwrap_or(cx.elevation(&e.level) + 3000.0);
            items[i].solids = runs::solids(p, &items, &e.level, r, next);
            items[i].tubes = runs::tubes(p, r, &items[i].solids);
            // a run looks like what is in it, unless its type says more
            if let (Some(t), None) = (
                t.run.get(&(r.kind, r.run_type.clone())),
                &items[i].worn.look,
            ) && p.types.shows(&t.medium)
            {
                items[i].worn.look = Some(t.medium.clone());
            }
        }
    }
    for (i, e) in p.elements.iter().enumerate() {
        if let ElementData::Drain(x) = &e.data {
            let of = |r: &&(&str, usize, Roof)| r.0 == e.level && p.elements[r.1].name == x.roof;
            let roof = (roofs.iter().find(of).map(|r| &r.2), cx.elevation(&e.level));
            items[i].solids = drains::solids(p, &items, e, x, roof);
        }
    }
    // wooden doors go with the furniture
    if let Some(look) = t.style.get("door") {
        for it in items.iter_mut().filter(|it| it.kind == Kind::Door) {
            for part in it.parts.iter_mut().filter(|x| x.material == "wood") {
                part.look = Some(look.clone());
            }
        }
    }
    furniture::outdoors(p, &mut items);
    hollow::cut(p, &mut items);
    furniture::set(p, &mut items);
    let passes = passes::passes(p, &items, &walls);
    for x in &passes {
        items[x.wall].voids.extend(x.bodies.iter().cloned());
    }
    let mut site = terraces::parts(p);
    site.extend(garden::parts(p, &items));
    site.extend(plants::parts(p));
    Geometry {
        items,
        passes,
        site,
        land: Vec::new(),
        lids,
    }
}

/// A wall split along its centre line into what is seen from outside and from inside.
#[derive(Debug, Clone, PartialEq)]
pub struct Sides {
    pub outside: Vec<Prism>,
    pub inside: Vec<Prism>,
}

/// How far beside a wall the floor is looked for.
const BESIDE: Mm = 100.0;

/// What is on the two sides of a wall.
enum Faces {
    /// Outside to the left (or right), a room on the other side.
    Outside(bool),
    /// Rooms on both.
    Inside,
    /// No floor on either.
    Free,
}

/// Floors of two parts of the building less than this apart stand beside each other.
const HALF: Mm = 2500.0;

/// Plans of the floors by level, balconies left out.
struct Floors {
    slabs: HashMap<String, Vec<Profile>>,
    /// Walls that shut a room, by level.
    walls: HashMap<String, Vec<Vec<Point2>>>,
}

impl Floors {
    fn of(p: &Project, items: &[Item]) -> Self {
        let mut by: HashMap<String, Vec<Profile>> = HashMap::new();
        let mut walls: HashMap<String, Vec<Vec<Point2>>> = HashMap::new();
        for (x, it) in p.elements.iter().zip(items) {
            if x.kind() == Kind::Wall {
                let tall = it.solids.iter().filter(|s| s.z1 - s.z0 > 1500.0);
                let rings = tall.filter_map(|s| match &s.profile {
                    Profile::Polygon { outer, .. } => Some(outer.clone()),
                    Profile::Circle { .. } => None,
                });
                walls.entry(x.level.clone()).or_default().extend(rings);
            }
            if !matches!(&x.data, ElementData::Slab(s) if !s.balcony) {
                continue;
            }
            let on = by.entry(x.level.clone()).or_default();
            match &it.pitched {
                Some(r) => on.push(r.plan.clone()),
                None => on.extend(it.solids.iter().map(|s| s.profile.clone())),
            }
        }
        Floors { slabs: by, walls }
    }

    /// Whether one sees out of the building from `q`: some way of 16 meets no wall.
    fn open(&self, level: &str, q: Point2) -> bool {
        let walls = self.walls.get(level).map_or(&[][..], Vec::as_slice);
        let cross = |a: Point2, b: Point2| a.x * b.y - a.y * b.x;
        let sub = |a: Point2, b: Point2| Point2::new(a.x - b.x, a.y - b.y);
        (0..16).any(|k| {
            // not along the axes, where rays run in the joints of walls
            let t = (f64::from(k) + 0.37) * std::f64::consts::PI / 8.0;
            let d = Point2::new(t.cosine(), t.sine());
            !walls.iter().any(|w| {
                (0..w.len()).any(|i| {
                    let (a, b) = (sub(w[i], q), sub(w[(i + 1) % w.len()], q));
                    let (s, e) = (cross(d, a), cross(d, b));
                    // where the edge crosses the line of sight: ahead?
                    (s > 0.0) != (e > 0.0)
                        && (a.x * d.x + a.y * d.y) * e.abs() + (b.x * d.x + b.y * d.y) * s.abs()
                            > 0.0
                })
            })
        })
    }

    /// Those of the level and of the half storeys beside it.
    fn beside(&self, p: &Project, l: &Level) -> Vec<Profile> {
        let near = |x: &&Level| {
            let half = x.part != l.part && (x.elevation - l.elevation).abs() < HALF;
            half || x.name == l.name
        };
        let near = p.levels.iter().filter(near);
        near.flat_map(|x| self.on(&x.name).to_vec()).collect()
    }

    fn on(&self, level: &str) -> &[Profile] {
        self.slabs.get(level).map_or(&[], Vec::as_slice)
    }
}

/// Which side of a wall (its line, thickness) is outside: the one with no floor while the other has
/// one, or with nothing over its floor (a terrace) while the other has, at most of three places
/// along it. A level without a floor is told by the one above. Under a floor that reaches out over
/// a terrace, the side from which one sees out while the walls shut in the other.
fn outside(p: &Project, floors: &Floors, e: &Element, w: (&Track, Mm)) -> Faces {
    let on = |l: &Level| floors.beside(p, l);
    let above = &p.level_above(&e.level).map_or(Vec::new(), on)[..];
    let own = p.level(&e.level).map_or(Vec::new(), on);
    let mut slabs = &own[..];
    if slabs.is_empty() {
        slabs = above;
    }
    let (line, thickness) = w;
    let over = |q: Point2, slabs: &[Profile]| {
        slabs.iter().any(|s| match s {
            Profile::Polygon { outer, .. } => poly::inside(q, outer),
            Profile::Circle { .. } => false,
        })
    };
    let mut any = false;
    for slabs in [slabs, above] {
        let mut votes = 0;
        for k in [0.25, 0.5, 0.75] {
            let d = thickness / 2.0 + BESIDE;
            let floor = |v: Mm| i32::from(over(line.at(line.length() * k, v).0, slabs));
            let (right, left) = (floor(-d), floor(d));
            votes += right - left;
            any |= right + left > 0;
        }
        match votes {
            2.. => return Faces::Outside(true),
            ..=-2 => return Faces::Outside(false),
            _ => {}
        }
    }
    if any {
        let mut votes = 0;
        for k in [0.25, 0.5, 0.75] {
            let d = thickness / 2.0 + BESIDE;
            let sees = |v: Mm| i32::from(floors.open(&e.level, line.at(line.length() * k, v).0));
            votes += sees(d) - sees(-d);
        }
        if votes.abs() > 1 {
            return Faces::Outside(votes > 0);
        }
    }
    match any {
        true => Faces::Inside,
        false => Faces::Free,
    }
}

/// For every element that is a wall with one side outside: whether that is its left.
pub fn outward(p: &Project, g: &Geometry) -> Vec<Option<bool>> {
    let floors = Floors::of(p, &g.items);
    let each = p.elements.iter().map(|e| {
        let ElementData::Wall(w) = &e.data else {
            return None;
        };
        let thickness = p.types.wall.get(&w.wall_type)?.thickness;
        match outside(p, &floors, e, (&p.wall_track(&w.path)?, thickness)) {
            Faces::Outside(left) => Some(left),
            _ => None,
        }
    });
    each.collect()
}

/// The two halves of a wall whose outside is to the `left` or right. Where it runs past its end point to
/// close a corner, the end is outside too: the wall it meets covers it from the room.
fn sides(w: (&Track, Mm), z: (Mm, Mm), pieces: &[(Mm, Mm)], left: bool) -> Sides {
    let (line, thickness) = w;
    let len = line.length();
    let half = |k: f64, u0: Mm, u1: Mm| {
        let to_left = (k > 0.0) == left;
        let strip = if to_left {
            (0.0, thickness / 2.0)
        } else {
            (-thickness / 2.0, 0.0)
        };
        Prism {
            profile: Profile::poly(line.strip(strip, u0, u1).0),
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
