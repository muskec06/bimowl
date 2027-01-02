// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What a building takes of its plot. A storey counts to the outside of its walls, as far as a floor or
//! roof lies over it, with columns that stand proud of them; a terrace under the sky and a balcony do not count, nor a floor more than
//! [`UNDER`] below the ground. Stair wells and shafts do, holes larger than [`COURT`] do not.
//! Which of it a town counts, and how much it allows, is for the brief to say (D-172).

use crate::poly::{covers, inside};
use crate::{Geometry, Prism, Profile};
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Level, Mm, Point2, Project, room_group};

/// A hole in a floor is a court or a hall from this area on, in mm2.
pub const COURT: f64 = 12e6;
/// A storey counts as above ground up to this far below it.
pub const UNDER: Mm = 1000.0;
/// What is lower than this is a parapet or a screen, no wall of a storey.
const HEAD: Mm = 1800.0;

/// Areas in m2, lengths in mm.
#[derive(Debug, Clone, PartialEq)]
pub struct Built {
    pub plot: f64,
    /// Ground under all storeys together.
    pub covered: f64,
    /// Each storey above ground and its area, from below.
    pub storeys: Vec<(String, f64)>,
    /// From the building to each side of the plot, in the order of `Look::ALL`; less than 0 past
    /// it.
    pub free: [Mm; 4],
    /// m2 that count for the floor ratio, where lines of the model say what does not: this module cannot tell.
    pub counts: Option<f64>,
}

impl Built {
    pub fn floor(&self) -> f64 {
        self.storeys.iter().map(|s| s.1).sum()
    }

    /// Covered share of the plot, in per cent.
    pub fn coverage(&self) -> f64 {
        self.covered / self.plot * 100.0
    }

    /// What the floor ratio is made of: what counts by the lines of the model, else all storeys.
    pub fn counted(&self) -> f64 {
        self.counts.unwrap_or_else(|| self.floor())
    }

    /// Floor area for each m2 of plot.
    pub fn ratio(&self) -> f64 {
        self.counted() / self.plot
    }
}

/// An outline and the holes that count.
#[derive(Debug, Clone, PartialEq)]
struct Shape {
    outer: Vec<Point2>,
    holes: Vec<Vec<Point2>>,
}

/// What a storey takes: `floor` where something is `over` it, and all of `solid`.
#[derive(Debug, Clone, PartialEq, Default)]
struct Storey {
    floor: Vec<Shape>,
    over: Vec<Shape>,
    solid: Vec<Shape>,
}

fn area(v: &[Point2]) -> f64 {
    let two: f64 = (0..v.len())
        .map(|i| (v[i], v[(i + 1) % v.len()]))
        .map(|(p, q)| p.x * q.y - q.x * p.y)
        .sum();
    two.abs() / 2.0
}

fn shape(q: &Profile) -> Shape {
    match q {
        Profile::Polygon { outer, holes } => Shape {
            outer: outer.clone(),
            holes: holes.iter().filter(|h| area(h) > COURT).cloned().collect(),
        },
        Profile::Circle { center, radius } => {
            let at = |i: i32| {
                let (s, c) = (f64::from(i) * std::f64::consts::PI / 90.0).sine_cosine();
                Point2::new(center.x + radius * c, center.y + radius * s)
            };
            Shape {
                outer: (0..180).map(at).collect(),
                holes: Vec::new(),
            }
        }
    }
}

/// Adds what is not there yet: storeys are often alike.
fn add<T: PartialEq>(to: &mut Vec<T>, x: T) {
    if !to.contains(&x) {
        to.push(x);
    }
}

/// A level, what it takes without its columns, and the columns.
type Taken = (String, Storey, Vec<Shape>);

/// The storeys of the levels that `up` takes.
fn storeys(p: &Project, g: &Geometry, up: impl Fn(&Level) -> bool) -> Vec<Taken> {
    let height = |l: &str| p.level(l).map_or(Mm::MIN, |l| l.elevation);
    // the hole of a stair, a ramp or a shaft is no court, however large
    let wells: Vec<Vec<Point2>> = (p.shafts.iter().map(|s| s.outline(p)))
        .filter(|v| v.len() > 2)
        .collect();
    let flights: Vec<Point2> = (p.elements.iter())
        .filter_map(|e| {
            let (a, b) = match &e.data {
                ElementData::Stair(s) => (&s.start, &s.end),
                ElementData::Ramp(s) => (&s.start, &s.end),
                _ => return None,
            };
            let (a, b) = (p.grid.resolve(a)?, p.grid.resolve(b)?);
            Some(Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0))
        })
        .collect();
    let court = |h: &Vec<Point2>| {
        let n = h.len() as f64;
        let sum = h.iter().fold((0.0, 0.0), |s, q| (s.0 + q.x, s.1 + q.y));
        let q = Point2::new(sum.0 / n, sum.1 / n);
        !wells.iter().any(|w| inside(q, w)) && !flights.iter().any(|f| inside(*f, h))
    };
    let shape = |q: &Profile| {
        let mut s = shape(q);
        s.holes.retain(court);
        s
    };
    // floors and roofs with the height of their level
    let mut plates: Vec<(Mm, Shape)> = Vec::new();
    let mut slopes: Vec<(Mm, Shape)> = Vec::new();
    for (e, it) in p.elements.iter().zip(&g.items) {
        if matches!(&e.data, ElementData::Slab(s) if !s.balcony) {
            let z = height(&e.level);
            match &it.pitched {
                Some(r) => {
                    plates.push((z, shape(&r.plan)));
                    slopes.push((z, shape(&r.plan)));
                }
                None => plates.extend(it.solids.iter().map(|s| (z, shape(&s.profile)))),
            }
        }
    }
    let mut storeys: Vec<Taken> = Vec::new();
    for l in p.levels.iter().filter(|l| up(l)) {
        let mut s = Storey::default();
        for (z, x) in &plates {
            if *z > l.elevation {
                add(&mut s.over, x.clone());
            } else if *z == l.elevation {
                add(&mut s.floor, x.clone());
            }
        }
        let (mut walls, mut columns) = (Vec::new(), Vec::new());
        for (e, it) in p.elements.iter().zip(&g.items) {
            if e.level != l.name {
                continue;
            }
            let high = |s: &&Prism| e.kind() != Kind::Wall || s.z1 >= l.elevation + HEAD;
            let to = match &e.data {
                ElementData::Wall(_) => &mut walls,
                ElementData::Column(_) => &mut columns,
                ElementData::Space(x) if x.massing => &mut s.solid,
                ElementData::Space(_) => &mut s.floor,
                _ => continue,
            };
            // a low wall is a parapet, but for one under the eaves of the roof over this floor
            let eaves = |x: &Shape| {
                let mut over = slopes.iter().filter(|r| r.0 > l.elevation);
                over.any(|r| covers(&r.1.outer, &x.outer))
            };
            for x in &it.solids {
                let s = shape(&x.profile);
                if high(&x) || eaves(&s) {
                    add(to, s);
                }
            }
        }
        // most walls stand on the floor and under the next one anyway
        let within = |v: &[Shape], w: &Shape| {
            v.iter()
                .any(|x| x.holes.is_empty() && covers(&x.outer, &w.outer))
        };
        for v in [&mut walls, &mut columns] {
            v.retain(|w| !(within(&s.floor, w) && within(&s.over, w)));
        }
        s.solid.extend(walls);
        storeys.push((l.name.clone(), s, columns));
    }
    storeys
}

/// What is built on a level, in m2.
#[derive(Debug, Clone, PartialEq)]
pub struct Floor {
    pub level: String,
    /// Where a floor or roof lies over it, to the outside of its walls.
    pub roofed: f64,
    /// Balconies, and terraces one named as rooms.
    pub open: f64,
    taken: Storey,
}

impl Floor {
    /// Whether a place counts as roofed; the hole of a stair or a shaft does.
    pub fn under_roof(&self, q: Point2) -> bool {
        let on = |v: &[Shape]| {
            v.iter()
                .any(|s| inside(q, &s.outer) && !s.holes.iter().any(|h| inside(q, h)))
        };
        on(&self.taken.floor) && on(&self.taken.over) || on(&self.taken.solid)
    }
}

/// Every level with something built on it, cellars too, from below. No plot is asked for.
pub fn levels(p: &Project, g: &Geometry) -> Vec<Floor> {
    let mut known: Vec<(Storey, f64)> = Vec::new();
    let mut size = |s: Storey| match known.iter().find(|(k, _)| *k == s) {
        Some(x) => x.1,
        None => {
            let a = sweep(std::slice::from_ref(&s)).0 / 1e6;
            known.push((s, a));
            a
        }
    };
    let mut out = Vec::new();
    for (level, mut s, columns) in storeys(p, g, |_| true) {
        let mut open: Vec<Shape> = Vec::new();
        for (i, e) in p.numbered_on(&level) {
            let airy = match &e.data {
                ElementData::Slab(x) => x.balcony,
                // a table in the garden makes no floor
                ElementData::Space(x) => {
                    room_group(&x.usage) == Some("out")
                        && crate::furniture::in_garden(p, &g.items, i).is_none()
                }
                _ => false,
            };
            if airy {
                open.extend(g.items[i].solids.iter().map(|x| shape(&x.profile)));
            }
        }
        // a terrace on a roof lies on its floor, but nothing is over it
        let mut roofed = size(s.clone());
        if roofed > 0.01 {
            s.solid.extend(columns);
            roofed = size(s.clone());
        } else {
            (roofed, s) = (0.0, Storey::default());
        }
        let taken = s.clone();
        s.solid.extend(open);
        let open = size(s) - roofed;
        if roofed + open > 0.01 {
            out.push(Floor {
                level,
                roofed,
                open,
                taken,
            });
        }
    }
    out
}

/// `None` without `site ground`, or without anything built above it.
pub fn built(p: &Project, g: &Geometry) -> Option<Built> {
    let (a, b) = p.plot()?;
    // on ground that falls a cellar open to one side is a storey
    let storeys = storeys(p, g, |l| {
        l.elevation >= crate::site::earth_on(p, g, &l.name).0 - UNDER
    });
    let mut each: Vec<(String, f64)> = Vec::new();
    let mut kinds: Vec<(Storey, f64)> = Vec::new();
    for (name, mut s, columns) in storeys {
        // a level that is only a roof, whatever sticks out of it
        if sweep(std::slice::from_ref(&s)).0 < 1e4 {
            continue;
        }
        s.solid.extend(columns);
        let known = kinds.iter().find(|(k, _)| *k == s).map(|x| x.1);
        let size = known.unwrap_or_else(|| {
            let size = sweep(std::slice::from_ref(&s)).0;
            kinds.push((s, size));
            size
        });
        each.push((name, size / 1e6));
    }
    let all: Vec<Storey> = kinds.into_iter().map(|x| x.0).collect();
    let (covered, reach) = sweep(&all);
    let (c, d) = reach?;
    let mut free = [0.0; 4];
    use bimowl_core::model::Look;
    for l in Look::ALL {
        free[l as usize] = match l {
            Look::West => c.x - a.x,
            Look::South => c.y - a.y,
            Look::East => b.x - d.x,
            _ => b.y - d.y,
        };
    }
    Some(Built {
        plot: (b.x - a.x) * (b.y - a.y) / 1e6,
        covered: covered / 1e6,
        storeys: each,
        free,
        counts: None,
    })
}

/// Pieces of a line, from left to right, that do not touch.
type Pieces = Vec<(Mm, Mm)>;

fn join(mut v: Pieces) -> Pieces {
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Pieces = Vec::new();
    for (a, b) in v {
        match out.last_mut() {
            Some(l) if a <= l.1 => l.1 = l.1.max(b),
            _ => out.push((a, b)),
        }
    }
    out
}

fn common(a: &Pieces, b: &Pieces) -> Pieces {
    let all = a.iter().flat_map(|x| b.iter().map(move |y| (x, y)));
    all.map(|(x, y)| (x.0.max(y.0), x.1.min(y.1)))
        .filter(|x| x.0 < x.1)
        .collect()
}

/// Area of the storeys over each other, and the corners of the box round them. Between two heights at
/// which an edge ends or crosses another all edges run straight, so the middle says it all.
fn sweep(all: &[Storey]) -> (f64, Option<(Point2, Point2)>) {
    let rings = all
        .iter()
        .flat_map(|s| s.floor.iter().chain(&s.over).chain(&s.solid))
        .flat_map(|x| std::iter::once(&x.outer).chain(&x.holes));
    let mut edges: Vec<(Point2, Point2)> = Vec::new();
    for r in rings {
        for i in 0..r.len() {
            let (a, b) = (r[i], r[(i + 1) % r.len()]);
            edges.push(if a.y <= b.y { (a, b) } else { (b, a) });
        }
    }
    edges.sort_by(|a, b| a.0.y.total_cmp(&b.0.y).then(a.0.x.total_cmp(&b.0.x)));
    edges.dedup();
    let mut ys: Vec<Mm> = edges.iter().flat_map(|(a, b)| [a.y, b.y]).collect();
    let at = |(a, b): (Point2, Point2), y: Mm| a.x + (y - a.y) / (b.y - a.y) * (b.x - a.x);
    for (i, e) in edges.iter().enumerate() {
        for f in edges[i + 1..].iter().take_while(|f| f.0.y < e.1.y) {
            let (lo, hi) = (e.0.y.max(f.0.y), e.1.y.min(f.1.y));
            if lo >= hi {
                continue;
            }
            let (s, t) = (at(*e, lo) - at(*f, lo), at(*e, hi) - at(*f, hi));
            if s * t < 0.0 {
                ys.push(lo + (hi - lo) * s / (s - t));
            }
        }
    }
    ys.sort_by(f64::total_cmp);
    ys.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    let mut sum = 0.0;
    let mut reach: Option<(Point2, Point2)> = None;
    for w in ys.windows(2) {
        let (lo, hi) = (w[0], w[1]);
        let line = |y: Mm| -> Pieces {
            let cut = |r: &[Point2]| -> Pieces {
                let mid = (lo + hi) / 2.0;
                let mut x: Vec<(Mm, Mm)> = (0..r.len())
                    .map(|i| (r[i], r[(i + 1) % r.len()]))
                    .filter(|(a, b)| (a.y > mid) != (b.y > mid))
                    .map(|e| (at(e, mid), at(e, y)))
                    .collect();
                x.sort_by(|a, b| a.0.total_cmp(&b.0));
                x.as_chunks::<2>()
                    .0
                    .iter()
                    .map(|[a, b]| (a.1, b.1))
                    .collect()
            };
            let of = |v: &[Shape]| -> Pieces {
                let mut out = Vec::new();
                for s in v {
                    let mut left = cut(&s.outer);
                    for h in &s.holes {
                        for (a, b) in cut(h) {
                            left = left
                                .into_iter()
                                .flat_map(|(c, d)| [(c, d.min(a)), (c.max(b), d)])
                                .filter(|x| x.0 < x.1)
                                .collect();
                        }
                    }
                    out.extend(left);
                }
                join(out)
            };
            let mut out = Vec::new();
            for s in all {
                out.extend(common(&of(&s.floor), &of(&s.over)));
                out.extend(of(&s.solid));
            }
            join(out)
        };
        sum += (hi - lo) * line((lo + hi) / 2.0).iter().map(|x| x.1 - x.0).sum::<Mm>();
        for y in [lo, hi] {
            let v = line(y);
            if let (Some(l), Some(r)) = (v.first(), v.last()) {
                let (c, d) = reach.unwrap_or((Point2::new(l.0, y), Point2::new(r.1, y)));
                reach = Some((
                    Point2::new(c.x.min(l.0), c.y.min(y)),
                    Point2::new(d.x.max(r.1), d.y.max(y)),
                ));
            }
        }
    }
    (sum, reach)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimowl_core::resolve::{FsLoader, MemLoader, load};

    fn of(src: &str) -> Option<Built> {
        let l = MemLoader([("m.bimowl".into(), src.into())].into_iter().collect());
        let (p, d) = load("m.bimowl", &l);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        built(&p, &crate::build(&p))
    }

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-3, "{a} is not {b}");
    }

    /// 10 by 10 m between the axes, 200 mm walls, 5 m of plot round it.
    fn house(levels: &str, more: &str) -> String {
        format!(
            "grid x A..C every 5000\ngrid y 1..3 every 5000\n{levels}\nsite ground 5000 at -150\n\
             type slab S thickness 200 material concrete\ntype wall W thickness 200 material masonry\n\
             type railing R height 1000\n\
             template t\n  slab S within A/1 .. C/3 as f\n  wall W along 1, 3\n  wall W along A, C\n\
             template r\n  slab S within A/1 .. C/3 as f\n  wall W along 1 height 900\n{more}"
        )
    }

    const TWO: &str = "level L00 at 0 use t\nlevel L01 at 3000 use t\nlevel RF at 6000 use r";

    #[test]
    fn a_house_counts_to_the_outside_of_its_walls() {
        let b = of(&house(TWO, "")).unwrap();
        close(b.plot, 400.0);
        close(b.covered, 10.2 * 10.2);
        assert_eq!(b.storeys.len(), 2);
        close(b.floor(), 2.0 * 10.2 * 10.2);
        close(b.free[0], 4900.0);
        assert!(of(&house(TWO, "").replace("site ground 5000 at -150", "")).is_none());
    }

    #[test]
    fn what_lies_under_the_sky_or_the_ground_does_not_count() {
        // a balcony; a well of 9 m2 counts, a hall of 16 does not but covers the plot
        let more = "override L01\n  balcony S on 1 between A and C depth 1500 railing R\n";
        close(of(&house(TWO, more)).unwrap().floor(), 2.0 * 104.04);
        let well = "override L01\n  void within A/1+(1000,1000) .. A/1+(4000,4000) as well\n";
        close(of(&house(TWO, well)).unwrap().floor(), 2.0 * 104.04);
        let hall = "override L01\n  void within A/1+(500,500) .. A/1+(4500,4500) as hall\n";
        let b = of(&house(TWO, hall)).unwrap();
        close(b.floor(), 2.0 * 104.04 - 16.0);
        close(b.covered, 104.04);
        // a cellar
        let deep = format!("level B1 at -3000 use t\n{TWO}");
        close(of(&house(&deep, "")).unwrap().floor(), 2.0 * 104.04);
    }

    #[test]
    fn a_cellar_open_to_one_side_is_a_storey() {
        // 10 m deep: the ground is 150 under the ground floor at the axis 3, at the axis 1 lower by the fall
        let deep = |fall: u32| {
            let falls = format!("at -150 falls {fall} south");
            let src =
                house(&format!("level B1 at -3000 use t\n{TWO}"), "").replace("at -150", &falls);
            of(&src).unwrap().storeys.len()
        };
        // 1 m over the floor of the cellar is at -2000: 1850 in 10.1 m are 3664 in the 20 m of the plot
        assert_eq!((deep(3500), deep(3700)), (2, 3));
    }

    #[test]
    fn a_terrace_on_a_podium_is_no_floor() {
        // the upper storey takes half of the lower one; the roof over it only lies there
        let src = "grid x A..C every 5000\ngrid y 1..3 every 5000\nlevel L00 at 0\nlevel L01 at 3000\n\
                   level RF at 6000\nsite ground 5000\ntype slab S thickness 200 material concrete\n\
                   override L00\n  slab S within A/1 .. C/3 as f\n\
                   override L01\n  slab S within A/1 .. C/3 as f\n\
                   override RF\n  slab S within A/1 .. B/3 as f\n";
        let b = of(src).unwrap();
        let sizes: Vec<f64> = b.storeys.iter().map(|s| s.1).collect();
        assert_eq!(b.storeys.len(), 2);
        close(sizes[0], 100.0);
        close(sizes[1], 50.0);
        close(b.covered, 100.0);
    }

    /// Two examples against sums done by hand from their axes.
    #[test]
    fn examples_agree_with_a_calculation_by_hand() {
        let of = |name: &str| {
            let root = env!("CARGO_MANIFEST_DIR");
            let path = format!("{root}/../../examples/{name}/main.bimowl");
            let p = load(&path, &FsLoader).0.unwrap();
            built(&p, &crate::build(&p)).unwrap()
        };
        // walls of 305 mm on axes 15000 and 10200 apart, two storeys
        let b = of("villa");
        close(b.plot, 29.0 * 34.2);
        close(b.covered, 15.305 * 10.505);
        close(b.floor(), 2.0 * 15.305 * 10.505);
        let b = of("bend");
        // the plate by its corners, without the halves of walls round it
        let (s, c) = (0.5, 3f64.sqrt() / 2.0);
        let turned = |x: f64, y: f64| Point2::new(24.1 + x * c - y * s, 10.0 + x * s + y * c);
        let plate = [
            Point2::new(0.0, 0.0),
            Point2::new(24.1, 0.0),
            turned(0.0, -10.0),
            turned(18.1, -10.0),
            turned(18.1, 1.7),
            Point2::new(23.645, 11.7),
            Point2::new(0.0, 11.7),
        ];
        assert_eq!(b.storeys.len(), 4);
        // half of the 400 mm walls on five sides, their two square corners, two corners of 15 degrees, and where
        // the gables run on past axis 3 to the outside of the wall there
        let slant = 5.0f64.hypotenuse(plate[2].y);
        let long = 24.1 + slant + 18.1 + 2.0 * 10.0;
        let walls = 0.2 * long + 2.0 * 0.04 + 2.0 * 0.04 * 0.13165 + 2.0 * 0.04;
        // stair and lift, 6 by 6 m, behind the gallery, and half of their walls
        let core = 36.0 + 0.1 * 6.0 + 2.0 * 0.1 * 6.1;
        // columns of 300 mm on the edge of the gallery: two at corners, four half outside
        let columns = 2.0 * 0.0675 + 4.0 * 0.045;
        let sum = area(&plate) + walls + core + columns;
        assert!((b.covered - sum).abs() < 0.02, "{} is not {sum}", b.covered);
    }
}
