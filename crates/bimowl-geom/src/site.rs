// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Bodies of the site: ground with a hole for the building, streets and neighbours.

use crate::roof::clip;
use crate::{Geometry, Prism, Profile};
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Look, Mm, Patch, Point2, Project};

/// Thickness of ground and streets.
pub(crate) const THICK: Mm = 300.0;
/// How far a street lies below the ground beside it.
const KERB: Mm = 100.0;
/// Two trees closer than this are one.
const APART: Mm = 1500.0;
/// Paving stands this much out of the grass.
pub(crate) const PROUD: Mm = 20.0;
/// From the ground down to the water of a pool.
pub(crate) const FREE: Mm = 80.0;
/// Walls and floor of a pool with a depth.
const BASIN: Mm = 200.0;
/// Its walls stand this far from its water: two faces in one plane flicker.
const SLIT: Mm = 2.0;
/// Look of water one sees through.
pub const WATER: &str = "pool-water";
/// A hole in the ground floor is a court from this area on, in mm2.
const COURT: Mm = 12e6;
/// How far a street runs on past the plot.
const RUN: Mm = 20_000.0;
/// A slice of ground that falls climbs at most this much.
const STEP: Mm = 100.0;

/// How far the land around the plot reaches: from eye height its edge looks like the horizon.
const LAND: Mm = 500_000.0;
/// Name of that land; a picture of the whole site leaves it out.
pub const AROUND: &str = "around";

/// The bodies one gives away with a building: ground, streets, paving and pools, not the land around,
/// neighbours and trees, nor what stands of terraces (`Geometry::site`).
pub fn land(p: &Project, g: &Geometry) -> Vec<Body> {
    let mut all = site(p, g);
    all.retain(|b| is_land(&b.name));
    all
}

/// Whether a body of that name is one of `land`.
pub fn is_land(name: &str) -> bool {
    let first = name.split('.').next().unwrap_or_default();
    matches!(first, "ground" | "court" | "street" | "paving" | "pool")
}

/// One body of the site and its look.
#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    /// `ground`, `court.1`, `around`, `street.south`, `neighbour.1`
    pub name: String,
    pub look: String,
    /// Its outline; on ground that falls from its lowest to its highest point.
    pub solid: Prism,
    /// What it is made of where its top is not level; else empty.
    pub pieces: Vec<Piece>,
}

/// A point of a plane, and how much it climbs per millimetre to the east and to the north; `None`: level.
pub type Lean = Option<(Point2, Point2)>;

/// A part of a body under one plane.
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    /// `z1` is the height of its top at the first point of `lean`.
    pub solid: Prism,
    /// A point of the top, and how much it climbs per millimetre to the east and to the north.
    pub lean: Lean,
    /// Its foot goes with its top, `solid.z0` at the first point of `lean`; else it is level.
    pub band: bool,
}

impl Body {
    /// The body as upright prisms, in small steps where its top is not level.
    pub fn slices(&self) -> Vec<Prism> {
        if self.pieces.is_empty() {
            return vec![self.solid.clone()];
        }
        self.pieces.iter().flat_map(Piece::slices).collect()
    }
}

impl Piece {
    /// Height of its top at `q`.
    pub fn top(&self, q: Point2) -> Mm {
        let up = |(at, k): (Point2, Point2)| k.x * (q.x - at.x) + k.y * (q.y - at.y);
        self.solid.z1 + self.lean.map_or(0.0, up)
    }

    /// Height of its foot at `q`.
    pub fn foot(&self, q: Point2) -> Mm {
        let up = if self.band {
            self.top(q) - self.solid.z1
        } else {
            0.0
        };
        self.solid.z0 + up
    }

    fn slices(&self) -> Vec<Prism> {
        let (Some((at, k)), Profile::Polygon { outer, holes }) = (self.lean, &self.solid.profile)
        else {
            return vec![self.solid.clone()];
        };
        let up = |q: Point2| k.x * (q.x - at.x) + k.y * (q.y - at.y);
        let (lo, hi) = ends(outer.iter().map(|q| up(*q)));
        let n = ((hi - lo) / STEP - 1e-9).ceil().max(1.0) as usize;
        let slice = |i: usize| {
            let at = |i: usize| lo + (hi - lo) * i as f64 / n as f64;
            let (from, to) = (at(i), at(i + 1));
            let cut = |v: &Vec<Point2>| clip(&clip(v, |q| up(q) - from), |q| to - up(q));
            Prism {
                profile: Profile::Polygon {
                    outer: cut(outer),
                    holes: holes.iter().map(cut).filter(|h| h.len() > 2).collect(),
                },
                z0: self.solid.z0
                    + match self.band {
                        true => f64::midpoint(from, to),
                        false => 0.0,
                    },
                z1: self.solid.z1 + f64::midpoint(from, to),
            }
        };
        (0..n).map(slice).collect()
    }
}

pub(crate) fn ends(all: impl Iterator<Item = Mm>) -> (Mm, Mm) {
    all.fold((Mm::MAX, Mm::MIN), |e, v| (e.0.min(v), e.1.max(v)))
}

/// Lowest and highest ground under and beside the walls, columns, floors and rooms of a level.
pub fn earth_on(p: &Project, g: &Geometry, level: &str) -> (Mm, Mm) {
    if p.lie().is_none() {
        return p.earth_ends();
    }
    let stands = |e: &bimowl_core::model::Element| match &e.data {
        ElementData::Slab(s) => !s.balcony,
        ElementData::Wall(_) | ElementData::Column(_) | ElementData::Space(_) => true,
        _ => false,
    };
    let on = p.elements.iter().zip(&g.items);
    let on = on.filter(|(e, _)| e.level == level && stands(e));
    let (lo, hi) = ends(on.flat_map(|(_, it)| &it.solids).flat_map(|s| {
        let corners = match &s.profile {
            Profile::Polygon { outer, .. } => outer.clone(),
            Profile::Circle { center, .. } => vec![*center],
        };
        corners.into_iter().map(|q| p.earth(q))
    }));
    if lo > hi { p.earth_ends() } else { (lo, hi) }
}

/// Whether one may step out of a level onto the ground somewhere: it is no farther than `by` from the floor.
pub fn meets(p: &Project, g: &Geometry, level: &str, by: Mm) -> bool {
    let Some(z) = p.level(level).map(|l| l.elevation) else {
        return false;
    };
    let (lo, hi) = earth_on(p, g, level);
    z >= lo - by && z <= hi + by
}

/// `outline` with its top `under` the ground, level where the ground around the plot is.
fn lying(p: &Project, outline: &[Point2], under: Mm, z0: Mm) -> Vec<Piece> {
    let (Some((at, k)), Some((a, b))) = (p.lie(), p.plot()) else {
        return Vec::new();
    };
    let up = |q: Point2| k.x * (q.x - at.x) + k.y * (q.y - at.y);
    let (lo, hi) = (up(a).min(up(b)), up(a).max(up(b)));
    let z = p.earth(at) - under;
    let parts = [
        (clip(outline, |q| lo - up(q)), z + lo, None),
        (
            clip(&clip(outline, |q| up(q) - lo), |q| hi - up(q)),
            z,
            Some((at, k)),
        ),
        (clip(outline, |q| up(q) - hi), z + hi, None),
    ];
    let made = |(v, z1, lean): (Vec<Point2>, Mm, Lean)| {
        let profile = Profile::poly(v);
        (profile.area() > 1.0).then_some(Piece {
            solid: Prism { profile, z0, z1 },
            lean,
            band: false,
        })
    };
    parts.into_iter().filter_map(made).collect()
}

pub(crate) fn rect(a: Point2, b: Point2) -> Vec<Point2> {
    vec![a, Point2::new(b.x, a.y), b, Point2::new(a.x, b.y)]
}

/// What a pool with its rim, or paving, takes of the ground.
/// What one stands on at a place of the plot: paving, the rim of a pool, or the ground.
pub(crate) fn surface(p: &Project, q: Point2) -> Option<Mm> {
    let (a, b) = p.plot()?;
    let laid = p.site.patches.iter().find_map(|x| {
        let ring = outer(p, x).filter(|r| crate::poly::inside(q, r))?;
        (!ring.is_empty()).then(|| p.patch_top(x).map(|z| z + PROUD))?
    });
    let on = q.x > a.x && q.x < b.x && q.y > a.y && q.y < b.y;
    laid.or_else(|| on.then(|| p.earth(q)))
}

pub(crate) fn outer(p: &Project, x: &Patch) -> Option<Vec<Point2>> {
    let (a, b) = p.patch(x)?;
    let r = x.rim.unwrap_or(0.0);
    let (mut a, mut b) = (Point2::new(a.x - r, a.y - r), Point2::new(b.x + r, b.y + r));
    // its walls stand outside it
    if let (Some(w), None) = (x.wall, x.rim) {
        for held in p.beside(x).iter().filter(|b| b.steps()) {
            match held.side {
                Look::South => a.y -= w,
                Look::North => b.y += w,
                Look::West => a.x -= w,
                Look::East => b.x += w,
            }
        }
    }
    Some(rect(a, b))
}

/// Where floors, pools and paving pass through the ground: their outlines, together. What reaches the
/// edge of the plot, as a path to the street does, ends just before it.
fn holes(p: &Project, g: &Geometry, plot: (Point2, Point2), top: Mm) -> Vec<Vec<Point2>> {
    let sunk = match p.lie() {
        Some(_) => under(p, g),
        None => Vec::new(),
    };
    let mut through: Vec<&[Point2]> = sunk.iter().map(Vec::as_slice).collect();
    for (e, it) in p.elements.iter().zip(&g.items) {
        if p.lie().is_some() || !matches!(&e.data, ElementData::Slab(s) if !s.balcony) {
            continue;
        }
        through.extend(it.solids.iter().filter_map(|s| match &s.profile {
            Profile::Polygon { outer, .. } if s.z0 < top && s.z1 > top - THICK => {
                Some(outer.as_slice())
            }
            _ => None,
        }));
    }
    let laid: Vec<Vec<Point2>> = p.site.patches.iter().filter_map(|x| outer(p, x)).collect();
    let dug = p.site.patches.iter();
    let dug: Vec<_> = dug.flat_map(|x| crate::terraces::dug(p, x)).collect();
    through.extend(laid.iter().chain(&dug).map(Vec::as_slice));
    let (a, b) = plot;
    const INSET: Mm = 1.0;
    let inside = |ring: &&[Point2]| {
        let ring = clip(ring, |q| q.x - a.x - INSET);
        let ring = clip(&ring, |q| b.x - INSET - q.x);
        let ring = clip(&ring, |q| q.y - a.y - INSET);
        clip(&ring, |q| b.y - INSET - q.y)
    };
    let within = |q: &Point2| q.x > a.x && q.x < b.x && q.y > a.y && q.y < b.y;
    let cut: Vec<Vec<Point2>> = match through.iter().copied().flatten().all(within) {
        true => Vec::new(),
        false => through.iter().map(inside).filter(|r| r.len() > 2).collect(),
    };
    if !cut.is_empty() {
        through = cut.iter().map(Vec::as_slice).collect();
    }
    // nothing is left of ground that lies under one of them whole
    let plot = Profile::poly(rect(a, b)).area();
    let whole = |r: &&[Point2]| Profile::poly(r.to_vec()).area() > 0.99 * plot;
    if through.iter().any(whole) {
        return Vec::new();
    }
    match through.as_slice() {
        [] => Vec::new(),
        [one] => vec![one.to_vec()],
        many => crate::poly::union(many).unwrap_or_else(|| {
            let q = || many.iter().flat_map(|o| o.iter());
            let lo = |f: fn(&Point2) -> f64| q().map(f).fold(f64::MAX, f64::min);
            let hi = |f: fn(&Point2) -> f64| q().map(f).fold(f64::MIN, f64::max);
            vec![rect(
                Point2::new(lo(|q| q.x), lo(|q| q.y)),
                Point2::new(hi(|q| q.x), hi(|q| q.y)),
            )]
        }),
    }
}

/// Where ground that falls runs through the storeys of a building: over each floor as far as the ground is
/// between its underside and the next floor over it.
fn under(p: &Project, g: &Geometry) -> Vec<Vec<Point2>> {
    let mut slabs: Vec<(&[Point2], Mm, Mm)> = Vec::new();
    for (e, it) in p.elements.iter().zip(&g.items) {
        if it.pitched.is_none() && matches!(&e.data, ElementData::Slab(s) if !s.balcony) {
            slabs.extend(it.solids.iter().filter_map(|s| match &s.profile {
                Profile::Polygon { outer, .. } => Some((outer.as_slice(), s.z0, s.z1)),
                Profile::Circle { .. } => None,
            }));
        }
    }
    let over = |x: &(&[Point2], Mm, Mm)| {
        let above = slabs.iter().filter(|o| o.1 >= x.2);
        let above = above.filter(|o| crate::poly::shared(o.0, x.0) > 1.0);
        // a little more, so that two storeys meet
        above.map(|o| o.1 + 1.0).fold(Mm::MAX, Mm::min)
    };
    let cut = |x: &(&[Point2], Mm, Mm)| {
        let top = match over(x) {
            Mm::MAX => x.2,
            z => z,
        };
        clip(&clip(x.0, |q| p.earth(q) - x.1), |q| top - p.earth(q))
    };
    let all = slabs.iter().map(cut);
    all.filter(|v| v.len() > 2 && Profile::poly(v.clone()).area() > 1.0)
        .collect()
}

/// Holes of the floors that pass through the ground, with no floor below: courts, where the ground
/// goes on. Shafts and stairs have something below or are too small to be one.
fn courts(p: &Project, g: &Geometry) -> Vec<(Vec<Point2>, Mm)> {
    let slabs = |top: Mm| {
        let all = p.elements.iter().zip(&g.items);
        let all = all.filter(|(e, _)| matches!(&e.data, ElementData::Slab(s) if !s.balcony));
        all.flat_map(|(_, it)| &it.solids)
            .filter(move |s| s.z0 < top)
    };
    let mut out: Vec<(Vec<Point2>, Mm)> = Vec::new();
    for s in slabs(Mm::MAX) {
        let Profile::Polygon { holes, .. } = &s.profile else {
            continue;
        };
        for hole in holes {
            let (x, y) = (
                ends(hole.iter().map(|q| q.x)),
                ends(hole.iter().map(|q| q.y)),
            );
            let middle = Point2::new(f64::midpoint(x.0, x.1), f64::midpoint(y.0, y.1));
            let top = p.earth(middle);
            if s.z0 >= top || s.z1 <= top - THICK {
                continue;
            }
            let below = slabs(top).any(|o| match &o.profile {
                Profile::Polygon { outer, holes } => {
                    crate::poly::shared(outer, hole) > 1.0
                        && !holes.iter().any(|h| crate::poly::covers(h, hole))
                }
                Profile::Circle { .. } => true,
            });
            let large = Profile::poly(hole.clone()).area() >= COURT;
            if large && !below && !out.iter().any(|o| o.0 == *hole) {
                out.push((hole.clone(), top));
            }
        }
    }
    out
}

/// A tree of a row.
#[derive(Debug, Clone, PartialEq)]
pub struct Tree {
    /// `tree.1`, counted over all rows.
    pub name: String,
    pub at: Point2,
    /// Ground it stands on.
    pub z: Mm,
    pub height: Mm,
    pub side: Look,
    /// What it is, in the words of the author.
    pub plant: Option<String>,
}

impl Tree {
    /// Radius of the crown.
    pub fn crown(&self) -> Mm {
        0.3 * self.height
    }

    /// Radius of the stem.
    pub fn trunk(&self) -> Mm {
        0.015 * self.height
    }

    /// Height at which the crown starts.
    pub fn stem(&self) -> Mm {
        self.z + 0.35 * self.height
    }

    /// A plain stand-in: a stem and a crown of three slices.
    pub(crate) fn bodies(&self) -> impl Iterator<Item = Body> + '_ {
        let ring = move |r: Mm| {
            let corner = move |i: u32| {
                let a = f64::from(2 * i + 1) * std::f64::consts::FRAC_PI_8;
                Point2::new(self.at.x + r * a.cosine(), self.at.y + r * a.sine())
            };
            Profile::poly((0..8).map(corner).collect())
        };
        let (h, r) = (self.height, self.crown());
        let parts = [
            ("stem", "wood", self.trunk(), 0.0, 0.35),
            ("low", "leaves", 0.75 * r, 0.35, 0.5),
            ("middle", "leaves", r, 0.5, 0.8),
            ("top", "leaves", 0.65 * r, 0.8, 1.0),
        ];
        parts.into_iter().map(move |(part, look, r, z0, z1)| Body {
            name: format!("{}.{part}", self.name),
            look: look.into(),
            solid: Prism {
                profile: ring(r),
                z0: self.z + z0 * h,
                z1: self.z + z1 * h,
            },
            pieces: Vec::new(),
        })
    }
}

/// No trunk stands nearer to paving, a way or a pool.
const ROOT: Mm = 500.0;

/// The trees of `p`: as many per side as fit, the row in its middle; where a path, a terrace or a pool lies, none
/// stands.
pub fn trees(p: &Project) -> Vec<Tree> {
    let Some((a, b)) = p.plot() else {
        return Vec::new();
    };
    // what one walks on, as boxes
    let boxed = |ring: Vec<Point2>| {
        let (w, e) = ends(ring.iter().map(|q| q.x));
        let (s, n) = ends(ring.iter().map(|q| q.y));
        (
            Point2::new(w - ROOT, s - ROOT),
            Point2::new(e + ROOT, n + ROOT),
        )
    };
    let mut laid = Vec::new();
    for x in &p.site.patches {
        laid.extend(outer(p, x).map(boxed));
        for (.., way) in crate::terraces::paths(p, x) {
            laid.push(boxed(
                way.ring((0.0, way.width), (0.0, way.reach().max(1.0))),
            ));
        }
    }
    let on = |q: Point2| {
        let within = |(c, d): &(Point2, Point2)| q.x > c.x && q.x < d.x && q.y > c.y && q.y < d.y;
        laid.iter().any(within)
    };
    let mut out: Vec<Tree> = Vec::new();
    // those that stand alone first: a row leaves out what comes too near
    let single = p
        .site
        .trees
        .iter()
        .filter_map(|t| Some((t, t.by.as_ref()?)));
    for (t, by) in single {
        let mut all = p.site.patches.iter();
        let of = all.find(|x| match by.name.as_str() {
            "pool" => x.rim.is_some(),
            n => x.region.as_deref() == Some(n),
        });
        let of = of.and_then(|x| outer(p, x)).map(|r| (r[0], r[2]));
        let house = p.axes().filter(|_| by.name == "house");
        let Some((c, d)) = of.or(house) else {
            continue;
        };
        let (east, north) = (by.out.0 > 0, by.out.1 > 0);
        let to = |more: bool, lo: Mm, hi: Mm| if more { hi + t.gap } else { lo - t.gap };
        let at = Point2::new(to(east, c.x, d.x), to(north, c.y, d.y));
        let inside = at.x > a.x && at.x < b.x && at.y > a.y && at.y < b.y;
        if inside && !on(at) {
            out.push(Tree {
                name: format!("tree.{}", out.len() + 1),
                at,
                z: p.earth(at),
                height: t.height,
                side: t.side,
                plant: t.plant.clone(),
            });
        }
    }
    for t in p.site.trees.iter().filter(|t| t.by.is_none()) {
        let (lo, hi) = match t.side {
            Look::South | Look::North => (a.x, b.x),
            Look::West | Look::East => (a.y, b.y),
        };
        let n = ((hi - lo) / t.every).floor().max(1.0);
        let first = (lo + hi - (n - 1.0) * t.every) / 2.0;
        for i in 0..n as usize {
            let along = first + i as f64 * t.every;
            let at = match t.side {
                Look::South => Point2::new(along, a.y + t.gap),
                Look::North => Point2::new(along, b.y - t.gap),
                Look::West => Point2::new(a.x + t.gap, along),
                Look::East => Point2::new(b.x - t.gap, along),
            };
            // where two rows meet at a corner one tree stands
            let taken = |o: &Tree| (o.at.x - at.x).hypotenuse(o.at.y - at.y) < APART;
            if out.iter().any(taken) || on(at) {
                continue;
            }
            out.push(Tree {
                name: format!("tree.{}", out.len() + 1),
                at,
                z: p.earth(at),
                height: t.height,
                side: t.side,
                plant: t.plant.clone(),
            });
        }
    }
    out
}

/// Ground, streets, neighbours and trees of `p`, whose geometry is `g`; without ground, as in a file
/// read in, what that says of the ground and what stands of its terraces.
pub fn site(p: &Project, g: &Geometry) -> Vec<Body> {
    let (Some(ground), Some((a, b))) = (&p.site.ground, p.plot()) else {
        let mut out = g.land.clone();
        out.extend(crate::terraces::standing(g.site.clone()));
        return out;
    };
    let (low, top) = p.earth_ends();
    let falls = p.lie().is_some();
    let street = |side: Look| {
        let on = p.site.streets.iter().find(|s| s.side == side);
        on.map_or(0.0, |s| s.width)
    };
    let body = |name: String, look: &str, q: Vec<Point2>, z0: Mm, z1: Mm| Body {
        name,
        look: look.to_string(),
        solid: Prism {
            profile: Profile::poly(q),
            z0,
            z1,
        },
        pieces: Vec::new(),
    };
    // where the ground falls it is a wedge down to a level foot
    let mut plot = body("ground".into(), &ground.look, rect(a, b), low - THICK, top);
    if let Profile::Polygon { holes: cut, .. } = &mut plot.solid.profile {
        *cut = holes(p, g, (a, b), top);
    }
    if let Some((at, climb)) = p.lie() {
        let solid = Prism {
            z1: p.earth(at),
            ..plot.solid.clone()
        };
        let lean = Some((at, climb));
        plot.pieces = vec![Piece {
            solid,
            lean,
            band: false,
        }];
    }
    // just under the streets, with a hole for the plot
    let (far, under) = (Point2::new(LAND, LAND), KERB + 10.0);
    let z = top - under;
    let (c, d) = (
        Point2::new(a.x - far.x, a.y - far.y),
        Point2::new(b.x + far.x, b.y + far.y),
    );
    let foot = low - under - THICK;
    let mut land = body(AROUND.into(), "earth", rect(c, d), foot, z);
    if let Profile::Polygon { holes, .. } = &mut land.solid.profile {
        holes.push(rect(a, b));
    }
    if falls {
        let round = [
            rect(c, Point2::new(d.x, a.y)),
            rect(Point2::new(c.x, a.y), Point2::new(a.x, b.y)),
            rect(Point2::new(b.x, a.y), Point2::new(d.x, b.y)),
            rect(Point2::new(c.x, b.y), d),
        ];
        let all = round.iter().flat_map(|r| lying(p, r, under, foot));
        land.pieces = all.collect();
    }
    let mut out = vec![plot, land];
    if !matches!(&out[0].solid.profile, Profile::Polygon { holes, .. } if holes.is_empty()) {
        for (i, (q, top)) in courts(p, g).into_iter().enumerate() {
            let name = format!("court.{}", i + 1);
            out.push(body(name, &ground.look, q, top - THICK, top));
        }
    }
    for s in &p.site.streets {
        // streets along x run through the crossings, those along y stop at them
        let past = |side: Look| match street(side) {
            w if w > 0.0 => 0.0,
            _ => RUN,
        };
        let (x0, x1) = (
            a.x - street(Look::West) - RUN,
            b.x + street(Look::East) + RUN,
        );
        let (y0, y1) = (a.y - past(Look::South), b.y + past(Look::North));
        let (from, to) = match s.side {
            Look::South => (Point2::new(x0, a.y - s.width), Point2::new(x1, a.y)),
            Look::North => (Point2::new(x0, b.y), Point2::new(x1, b.y + s.width)),
            Look::West => (Point2::new(a.x - s.width, y0), Point2::new(a.x, y1)),
            Look::East => (Point2::new(b.x, y0), Point2::new(b.x + s.width, y1)),
        };
        let name = format!("street.{}", s.side.name());
        let q = rect(from, to);
        let (lo, hi) = ends(q.iter().map(|q| p.earth(*q) - KERB));
        let mut lane = body(name, &s.look, q, lo - THICK, hi);
        if falls && hi - lo > 1.0 {
            let Profile::Polygon { outer, .. } = &lane.solid.profile else {
                continue;
            };
            lane.pieces = lying(p, outer, KERB, lo - THICK);
        }
        out.push(lane);
    }
    for (i, n) in p.site.neighbours.iter().enumerate() {
        let (along, deep) = n.size;
        let start = |lo: Mm, hi: Mm| match n.at {
            Some(at) => lo + at,
            None => (lo + hi - along) / 2.0,
        };
        let off = street(n.side) + n.gap;
        let (x, y) = (start(a.x, b.x), start(a.y, b.y));
        let (from, size) = match n.side {
            Look::South => (Point2::new(x, a.y - off - deep), (along, deep)),
            Look::North => (Point2::new(x, b.y + off), (along, deep)),
            Look::West => (Point2::new(a.x - off - deep, y), (deep, along)),
            Look::East => (Point2::new(b.x + off, y), (deep, along)),
        };
        let to = Point2::new(from.x + size.0, from.y + size.1);
        let name = format!("neighbour.{}", i + 1);
        let q = rect(from, to);
        let middle = Point2::new(f64::midpoint(from.x, to.x), f64::midpoint(from.y, to.y));
        let (low, _) = ends(q.iter().map(|q| p.earth(*q)));
        out.push(body(
            name,
            &n.look,
            q,
            low - THICK,
            p.earth(middle) + n.height,
        ));
    }
    let (mut pools, mut places) = (0, 0);
    for x in &p.site.patches {
        let (Some((c, d)), Some(edge)) = (p.patch(x), outer(p, x)) else {
            continue;
        };
        let Some(top) = p.patch_top(x) else { continue };
        let foot = ends(edge.iter().map(|q| p.earth(*q))).0.min(top) - THICK;
        if x.rim.is_some() {
            pools += 1;
            let mut rim = body(
                format!("pool.{pools}.rim"),
                "paving",
                edge,
                foot,
                top + PROUD,
            );
            if let Profile::Polygon { holes, .. } = &mut rim.solid.profile {
                holes.push(rect(c, d));
            }
            let name = format!("pool.{pools}");
            let Some(depth) = x.depth else {
                let water = body(name, &x.look, rect(c, d), foot, top - FREE);
                out.extend([water, rim]);
                continue;
            };
            let grown = |by: Mm| {
                let (c, d) = (
                    Point2::new(c.x - by, c.y - by),
                    Point2::new(d.x + by, d.y + by),
                );
                rect(c, d)
            };
            let (water, floor) = (top - FREE, top - FREE - depth);
            let piece = |outer: Vec<Point2>, hole: Option<Vec<Point2>>, z0: Mm, z1: Mm| Piece {
                solid: Prism {
                    profile: Profile::Polygon {
                        outer,
                        holes: hole.into_iter().collect(),
                    },
                    z0,
                    z1,
                },
                lean: None,
                band: false,
            };
            // its walls stand under the rim and carry it
            if let (Some(r), Profile::Polygon { outer, .. }) = (x.rim, &rim.solid.profile) {
                rim.pieces = vec![piece(outer.clone(), Some(grown(0.0)), water, top + PROUD)];
                if r > BASIN {
                    let low = piece(outer.clone(), Some(grown(BASIN)), foot, water);
                    rim.pieces.push(low);
                }
            }
            let mut basin = body(
                format!("{name}.basin"),
                &x.look,
                grown(BASIN),
                floor - BASIN,
                water,
            );
            basin.pieces = vec![
                piece(grown(BASIN), None, floor - BASIN, floor),
                piece(grown(BASIN), Some(grown(SLIT)), floor, water),
            ];
            let water = body(name, WATER, rect(c, d), floor + SLIT, water);
            out.extend([water, rim, basin]);
            continue;
        }
        places += 1;
        let name = format!("paving.{places}");
        // between its walls, if it has some
        let own = if x.wall.is_some() { rect(c, d) } else { edge };
        let mut plate = body(name, &x.look, own, foot, top + PROUD);
        if let Profile::Polygon { outer: o, holes } = &mut plate.solid.profile {
            let all = p.site.patches.iter().filter(|q| q.rim.is_some());
            let all = all.filter_map(|q| outer(p, q));
            holes.extend(all.filter(|q| crate::poly::covers(o, q)));
        }
        out.push(plate);
        out.extend(crate::terraces::bodies(p, x, places));
    }
    out.extend(crate::borders::bodies(p));
    let lamps = g
        .site
        .iter()
        .filter(|x| x.sort == crate::terraces::Sort::Light);
    out.extend(crate::terraces::standing(lamps.cloned().collect()));
    for t in trees(p) {
        out.extend(t.bodies());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimowl_core::resolve::{MemLoader, load};

    fn bodies(lines: &str) -> Vec<Body> {
        let src = format!(
            "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\n{lines}\
             type slab S thickness 200 material concrete\ntemplate t\n  slab S within A/1 .. B/2\n"
        );
        let l = MemLoader([("t.bimowl".to_string(), src)].into());
        let (p, d) = load("t.bimowl", &l);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        site(&p, &crate::build(&p))
    }

    #[test]
    fn pools_and_paving_lie_in_the_ground() {
        let all = bodies(
            "site ground 9000 at -200\nsite paving south size 6000x5000\n\
             site pool south gap 1000 size 3000x2000 at 500 rim 400\nsite pool east gap 2000 size 4000x2000\n",
        );
        let of = |n: &str| all.iter().find(|b| b.name == n).unwrap();
        let holes = |n: &str| match &of(n).solid.profile {
            Profile::Polygon { holes, .. } => holes.len(),
            Profile::Circle { .. } => 0,
        };
        // the water is lower than the ground, along the side by away from it
        assert_eq!(
            bounds(of("pool.1")),
            [500.0, -3000.0, 3500.0, -1000.0, -500.0, -280.0]
        );
        assert_eq!(bounds(of("pool.2"))[..4], [8000.0, 500.0, 10000.0, 4500.0]);
        assert_eq!(
            bounds(of("pool.1.rim"))[..4],
            [100.0, -3400.0, 3900.0, -600.0]
        );
        // the first pool stands in the paving, the second in the grass: that and the terrace are out of it
        assert_eq!((holes("paving.1"), holes("pool.1.rim")), (1, 1));
        assert_eq!(holes("ground"), 2);
    }

    /// The path ends at the edge of the plot, and the pool is still a hole in the ground.
    #[test]
    fn a_path_to_the_street_leaves_the_pool_open() {
        let all = bodies(
            "site ground 9000 at -200\nsite paving north size 1500x9000\n\
             site pool south gap 1000 size 3000x2000\n",
        );
        let ground = all.iter().find(|b| b.name == "ground").unwrap();
        let Profile::Polygon { holes, .. } = &ground.solid.profile else {
            panic!()
        };
        let mut area: Vec<f64> = (holes.iter())
            .map(|h| (Profile::poly(h.clone()).area() / 1e4).round() / 100.0)
            .collect();
        area.sort_by(f64::total_cmp);
        // the pool with its rim of 500; 1.5 x 9 m less a millimetre
        assert_eq!(area, [12.0, 13.5]);
    }

    /// 3 x 2 m of water, 1.4 m deep, in walls and on a floor of 200 mm.
    #[test]
    fn a_pool_with_a_depth_has_walls_and_a_floor() {
        let all = bodies(
            "site ground 9000 at -200\nsite pool south gap 1000 size 3000x2000 at 500 depth 1400\n",
        );
        let of = |n: &str| all.iter().find(|b| b.name == n).unwrap();
        let volume = |n: &str| of(n).slices().iter().map(Prism::volume).sum::<f64>() / 1e9;
        assert_eq!(
            bounds(of("pool.1")),
            [500.0, -3000.0, 3500.0, -1000.0, -1678.0, -280.0]
        );
        assert_eq!(
            (&*of("pool.1").look, &*of("pool.1.basin").look),
            (WATER, "pool")
        );
        assert_eq!(
            bounds(of("pool.1.basin")),
            [300.0, -3200.0, 3700.0, -800.0, -1880.0, -280.0]
        );
        // 3.4 x 2.4 x 1.6 less 3.004 x 2.004 x 1.4
        let basin = volume("pool.1.basin");
        assert!((basin - 4.628).abs() < 1e-3, "{basin}");
        // the rim, 4 x 3 m, rests on the walls: (12 - 6) x 0.1 and (12 - 8.16) x 0.22
        let rim = volume("pool.1.rim");
        assert!((rim - 1.4448).abs() < 1e-3, "{rim}");
    }

    /// West, south, east, north, bottom, top.
    fn bounds(b: &Body) -> [f64; 6] {
        let Profile::Polygon { outer, .. } = &b.solid.profile else {
            panic!("{b:?}")
        };
        let x = |f: fn(f64, f64) -> f64| outer.iter().map(|q| q.x).reduce(f).unwrap();
        let y = |f: fn(f64, f64) -> f64| outer.iter().map(|q| q.y).reduce(f).unwrap();
        let (z0, z1) = (b.solid.z0, b.solid.z1);
        [x(f64::min), y(f64::min), x(f64::max), y(f64::max), z0, z1]
    }

    #[test]
    fn trees_stand_in_a_row_inside_the_plot() {
        // the plot goes from -1000 to 7000 and from -4000 to 6000
        let b = bodies(
            "site ground 1000 south 4000 at -100\nsite trees south every 3000 height 5000 gap 1500\n\
             site trees east every 20000\n",
        );
        let stems: Vec<[f64; 6]> = (b.iter())
            .filter(|b| b.name.ends_with(".stem"))
            .map(bounds)
            .collect();
        let middle = |q: &[f64; 6]| ((q[0] + q[2]) / 2.0, (q[1] + q[3]) / 2.0);
        let got: Vec<(f64, f64)> = stems.iter().map(middle).collect();
        assert_eq!(
            got,
            [(1500.0, -2500.0), (4500.0, -2500.0), (5000.0, 1000.0)]
        );
        assert_eq!((stems[0][4], stems[0][5]), (-100.0, 1650.0));
        assert_eq!(b.last().unwrap().name, "tree.3.top");
        assert_eq!(bounds(b.last().unwrap())[5], 6900.0);
    }

    #[test]
    fn two_rows_share_the_tree_at_their_corner() {
        // stems at (1,0), (5,0) and (1,2.5); of the row behind, (1,3) stands too near that and (5,3) does not
        let src = "site ground 1000 at 0\nsite trees south every 4000 gap 1000\n\
                   site trees west every 4000 gap 2000\nsite trees south every 4000 gap 4000\n";
        let stems = bodies(src)
            .iter()
            .filter(|b| b.name.ends_with(".stem"))
            .count();
        assert_eq!(stems, 4);
    }

    #[test]
    fn the_plot_has_streets_and_neighbours_around_it() {
        let b = bodies(
            "site ground 1000 south 4000 at -100\nsite street south width 5000\n\
             site street west width 3000\n\
             site neighbour west gap 500 size 2000x4000 height 9000 at 0\n\
             site neighbour north size 2000x4000 height 6000\n",
        );
        let names: Vec<&str> = b.iter().map(|x| x.name.as_str()).collect();
        let want = [
            "ground",
            "around",
            "street.south",
            "street.west",
            "neighbour.1",
            "neighbour.2",
        ];
        assert_eq!(names, want);
        let got = b.iter().filter(|b| b.name != AROUND).map(bounds);
        let got: Vec<[f64; 6]> = got.collect();
        assert_eq!(got[0], [-1000.0, -4000.0, 7000.0, 6000.0, -400.0, -100.0]);
        assert_eq!(
            got[1],
            [-24000.0, -9000.0, 27000.0, -4000.0, -500.0, -200.0]
        );
        // the street in the west stops at the one in the south
        assert_eq!(got[2], [-4000.0, -4000.0, -1000.0, 26000.0, -500.0, -200.0]);
        // beyond that street, 2 m wide along it and 4 m deep, from the south end of the plot
        assert_eq!(got[3], [-8500.0, -4000.0, -4500.0, -2000.0, -400.0, 8900.0]);
        assert_eq!(got[4], [2000.0, 6000.0, 4000.0, 10000.0, -400.0, 5900.0]);
    }

    #[test]
    fn the_ground_follows_two_floors_side_by_side() {
        let got = bodies("site ground 9000\n");
        let l = bodies(
            "site ground 9000\ntemplate more\n  slab S within B/1 .. B/2+(3000,-2000)\n\
             level M at -100 use more\n",
        );
        let hole = |b: &[Body]| match &b[0].solid.profile {
            Profile::Polygon { holes, .. } => holes.iter().map(Vec::len).collect::<Vec<_>>(),
            Profile::Circle { .. } => Vec::new(),
        };
        assert_eq!((hole(&got), hole(&l)), (vec![4], vec![6]));
    }

    #[test]
    fn the_ground_goes_on_in_a_court() {
        let courts = |lines: &str| {
            let b = bodies(&format!("site ground 9000\ntemplate more\n{lines}"));
            b.iter().filter(|b| b.name.starts_with("court.")).count()
        };
        let court = "  void within A/1+(1000,1000) .. B/2+(-1000,-1000) in A-1.B-2 as c\n";
        let small = "  void within A/1+(1000,1000) .. A/1+(3000,4000) in A-1.B-2 as c\n";
        let on = |v: &str| format!("override L\n{v}");
        assert_eq!(courts(&on(court)), 1);
        assert_eq!(courts(&on(small)), 0, "a stair or a shaft");
        let below = "level M at -3000 use low\ntemplate low\n  slab S within A/1 .. B/2\n";
        assert_eq!(
            courts(&format!("{}{below}", on(court))),
            0,
            "a hole over a cellar"
        );
    }

    #[test]
    fn the_ground_leaves_room_for_the_floor() {
        let holes = |b: &[Body]| match &b[0].solid.profile {
            Profile::Polygon { holes, .. } => holes.len(),
            Profile::Circle { .. } => 0,
        };
        assert_eq!(
            holes(&bodies("site ground 1000\n")),
            1,
            "flush with the floor"
        );
        assert_eq!(
            holes(&bodies("site ground 1000 at -200\n")),
            0,
            "floor lies on it"
        );
        assert_eq!(holes(&bodies("site ground 1000 at -100\n")), 1);
        assert_eq!(
            holes(&bodies("site ground 0 at -100\n")),
            0,
            "no ground beside it"
        );
        assert!(bodies("").is_empty());
    }

    /// tests/fixtures/slope: 24 x 24 m falling 9 m to the south, a house of 10 x 8 m with a cellar.
    #[test]
    fn ground_that_falls_is_a_wedge_round_the_storeys() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/slope");
        let (p, d) = load(
            &format!("{root}/main.bimowl"),
            &bimowl_core::resolve::FsLoader,
        );
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        let all = site(&p, &crate::build(&p));
        let of = |n: &str| all.iter().find(|b| b.name == n).unwrap();
        // 3 m in 8 m: as given at the axis 3, a storey lower at the axis 1; level past the plot
        let at = |x: f64, y: f64| p.earth(Point2::new(x, y));
        assert_eq!((at(0.0, 8e3), at(5e3, 0.0)), (-150.0, -3150.0));
        assert_eq!((at(0.0, 16e3), at(0.0, 99e3)), (2850.0, 2850.0));
        assert_eq!((at(0.0, -8e3), at(0.0, -99e3)), (-6150.0, -6150.0));
        // 24 x 24 x (0.3 + 9 / 2) = 2764.8 m3 less the house, 10 x 8 x (6.45 - 1.65) = 384, the
        // terrace with its walls, 9.5 x 4.25 x (6.45 - 3.947) = 101.1, and the garden, 5.5 x 3.5 x
        // (6.45 - 1.65) = 92.4; the place before the entrance, 2.5 x 1.75 x (6.45 + 0.178) = 29.0, and
        // the steps from it to the street, 1.7 x 6.25 x (6.45 + 1.678) = 86.4
        let volume = |b: &Body| b.slices().iter().map(Prism::volume).sum::<f64>() / 1e9;
        let ground = volume(of("ground"));
        assert!((ground - 2071.9).abs() < 1.5, "{ground}");
        // the terrace lies where the doors open, the neighbour stands where the ground is at its middle
        assert_eq!(of("paving.1").solid.z1, -3150.0 + PROUD);
        assert_eq!(of("neighbour.1").solid.z1, at(-14e3, 4e3) + 6000.0);
        assert!(trees(&p).iter().all(|t| t.z == at(0.0, -6e3)));
        // the street up the slope is three planes, the one across it is level
        let parts = |n: &str| {
            of(n)
                .pieces
                .iter()
                .map(|x| x.lean.is_some())
                .collect::<Vec<_>>()
        };
        assert_eq!(parts("street.east"), [false, true]);
        assert!(parts("street.north").is_empty());
        assert_eq!(of("street.north").solid.z1, 2850.0 - KERB);
    }

    #[test]
    fn ground_that_falls_covers_what_is_under_it_and_passes_below_what_is_over_it() {
        // the floor lies over the ground everywhere: no hole; from -100 at the high side: a strip
        let hole = |lines: &str| {
            let all = bodies(lines);
            match &all[0].solid.profile {
                Profile::Polygon { holes, .. } => {
                    holes
                        .iter()
                        .map(|h| Profile::poly(h.clone()).area())
                        .sum::<f64>()
                        / 1e6
                }
                Profile::Circle { .. } => 0.0,
            }
        };
        assert_eq!(hole("site ground 5000 at -300 falls 1500 south\n"), 0.0);
        // 100 lower after 1 m of 5, on 6 m
        assert!((hole("site ground 5000 at -100 falls 1500 south\n") - 6.0).abs() < 1e-6);
        // a floor under the ground, with nothing over it, is no room
        assert_eq!(hole("site ground 5000 at 3000 falls 1500 south\n"), 0.0);
    }

    /// A tree alone stands off the corner that is named, and a row leaves it its place.
    #[test]
    fn a_tree_stands_by_a_corner() {
        let of = |more: &str| {
            let src = format!(
                "grid x A..B every 8000\ngrid y 1..2 every 6000\nlevel L at 0\nsite ground 9000\n\
                 site paving south size 4000x3000 as patio\nsite pool south gap 4500 size 4000x2000\n{more}"
            );
            let l = [("t.bimowl".to_string(), src)].into();
            bimowl_core::resolve::load_sources("t.bimowl", &bimowl_core::resolve::MemLoader(l))
        };
        let p = of(
            "site tree at patio.se\nsite tree at house.nw gap 2000 height 9000\nsite tree at pool.sw\n",
        );
        let all = trees(&p.project.unwrap());
        let at: Vec<_> = all
            .iter()
            .map(|t| (t.at.x.round(), t.at.y.round()))
            .collect();
        // the patio reaches from 2000 to 6000, the rim of the pool is 500 wide
        assert_eq!(at[0].0, 7500.0);
        assert_eq!(at[1], (-2000.0, 8000.0));
        assert_eq!(at[2].0, 0.0);
        let bad = of("site tree at deck.se\n").diags;
        assert!(
            bad.iter()
                .any(|d| d.to_string().contains("there are patio, pool, house")),
            "{bad:?}"
        );
    }
}
