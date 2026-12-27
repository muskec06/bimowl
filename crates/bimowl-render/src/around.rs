// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What stands around the plot in a picture: blocks, trees, street lamps and grass. The model says
//! nothing of them and nothing but a picture has them; its own streets, neighbours and trees come
//! first, and nothing gets between the camera and the building. Placed by a fixed rule, not by chance.

use crate::{list, text};
use bimowl_core::math::Exact;
use bimowl_core::model::{Look, Mm, Point2, Project};
use bimowl_geom::shots::Camera;
use bimowl_geom::site::{self, Body};
use bimowl_geom::{Geometry, Profile};

/// How far from the plot things stand, for an eye near the ground and for one above the roofs.
const REACH: [Mm; 2] = [260_000.0, 480_000.0];
/// From how far on the air takes the colour of the sky, for the same two.
const CLEAR: [Mm; 2] = [260_000.0, 1_000_000.0];
/// How far a street of the model goes on by itself (see `bimowl_geom::site`).
const RUN: Mm = 20_000.0;
/// Between two street lamps.
const POST: Mm = 24_000.0;
/// Lower than this a town is made of houses with pitched roofs.
const HOUSES: Mm = 9_000.0;

type Ring = Vec<Point2>;

fn rect(x0: Mm, y0: Mm, x1: Mm, y1: Mm) -> Ring {
    vec![
        Point2::new(x0, y0),
        Point2::new(x1, y0),
        Point2::new(x1, y1),
        Point2::new(x0, y1),
    ]
}

fn wider(r: &[Point2], m: Mm) -> Ring {
    let e = |f: fn(&Point2) -> Mm| {
        let v = r.iter().map(f);
        v.fold((Mm::MAX, Mm::MIN), |(a, b), x| (a.min(x), b.max(x)))
    };
    let (x, y) = (e(|q| q.x), e(|q| q.y));
    rect(x.0 - m, y.0 - m, x.1 + m, y.1 + m)
}

/// Whether two convex rings overlap: no edge of either has all of the other beyond it.
fn meet(a: &[Point2], b: &[Point2]) -> bool {
    let apart = |a: &[Point2], b: &[Point2]| {
        (0..a.len()).any(|i| {
            let (p, q) = (a[i], a[(i + 1) % a.len()]);
            let out = |r: &Point2| (q.x - p.x) * (r.y - p.y) - (q.y - p.y) * (r.x - p.x) <= 0.0;
            b.iter().all(out)
        })
    };
    !apart(a, b) && !apart(b, a)
}

/// The convex ring round some points, counter-clockwise.
fn hull(mut all: Ring) -> Ring {
    all.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let half = |points: &mut dyn Iterator<Item = &Point2>| {
        let mut out = Ring::new();
        for q in points {
            while let [.., a, b] = out[..]
                && (b.x - a.x) * (q.y - a.y) - (b.y - a.y) * (q.x - a.x) <= 0.0
            {
                out.pop();
            }
            out.push(*q);
        }
        out.pop();
        out
    };
    let mut out = half(&mut all.iter());
    out.extend(half(&mut all.iter().rev()));
    out
}

/// From 0 to 1, the same for the same numbers.
fn chance(a: i64, b: i64, c: i64) -> f64 {
    let mut h = 0x9e37_79b9_7f4a_7c15_u64;
    for v in [a, b, c] {
        h = (h ^ v as u64).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        h ^= h >> 29;
    }
    (h >> 11) as f64 / (1_u64 << 53) as f64
}

/// A block or a house: its ring, its height, whether its roof is pitched.
pub struct Block {
    ring: Ring,
    height: Mm,
    pitched: bool,
}

pub struct Tree {
    at: Point2,
    /// Ground it stands on.
    z: Mm,
    height: Mm,
}

/// Ground with grass on it.
struct Lawn {
    z: Mm,
    ring: Ring,
    cut: Vec<Ring>,
    /// It goes with ground that falls; `z` is then so much over `Around::z` as it is over that ground.
    lies: bool,
}

/// Everything around the plot, in the coordinates of the model.
pub struct Around {
    z: Mm,
    clear: Mm,
    pub blocks: Vec<Block>,
    pub trees: Vec<Tree>,
    /// Foot of a street lamp and where its arm points.
    pub posts: Vec<(Point2, Look)>,
    /// Streets of the model, further on, with their looks.
    roads: Vec<(Ring, String)>,
    /// Neighbours of the model without a look of their own: they get windows.
    dressed: Vec<(String, Ring, Mm)>,
    /// Ground with grass on it: its height, what it is in, what is cut out.
    lawns: Vec<Lawn>,
    /// Ground that falls: a point of its plane, its climb, the lowest and the highest ground.
    fall: Option<(Point2, Point2, (Mm, Mm))>,
    eyes: Ring,
    green: bool,
}

fn outer(b: &Body) -> &[Point2] {
    match &b.solid.profile {
        Profile::Polygon { outer, .. } => outer,
        Profile::Circle { .. } => &[],
    }
}

/// `None` without `site ground`. The cameras are all those the scene is made for.
pub fn around(p: &Project, g: &Geometry, cameras: &[&Camera], inside: bool) -> Option<Around> {
    let (ground, (a, b)) = (p.site.ground.as_ref()?, p.plot()?);
    let bodies = site::site(p, g);
    let named = |what: &'static str| bodies.iter().filter(move |b| b.name.starts_with(what));
    let plot = rect(a.x, a.y, b.x, b.y);
    let top = ground.elevation;
    let roof = g.items.iter().flat_map(|i| &i.solids).map(|s| s.z1);
    let roof = roof.fold(top, Mm::max) - top;

    // as tall as what the model has beside it, or in keeping with the building
    let given: Vec<Mm> = p.site.neighbours.iter().map(|n| n.height).collect();
    let tall = match given.len() {
        0 => (0.6 * roof).clamp(6_500.0, 30_000.0),
        n => given.iter().sum::<Mm>() / n as Mm,
    };
    let above = |c: &&&Camera| c.eye[2] - p.earth(Point2::new(c.eye[0], c.eye[1])) > 2.5 * tall;
    let high = usize::from(cameras.iter().any(|c| above(&c)));
    let reach = REACH[high];

    let mut solid: Vec<Ring> = named("neighbour.").map(|b| outer(b).to_vec()).collect();
    let far = reach + RUN;
    let mut lanes = Vec::new();
    let mut roads = Vec::new();
    for s in &p.site.streets {
        let width = |side: Look| {
            let on = p.site.streets.iter().find(|s| s.side == side);
            on.map_or(0.0, |s| s.width)
        };
        let (west, east) = (a.x - width(Look::West), b.x + width(Look::East));
        let along = |y0: Mm, y1: Mm| {
            (
                rect(west - far, y0, east + far, y1),
                vec![
                    rect(west - far, y0, west - RUN, y1),
                    rect(east + RUN, y0, east + far, y1),
                ],
            )
        };
        let across = |x0: Mm, x1: Mm| {
            let mut on = Vec::new();
            if width(Look::South) == 0.0 {
                on.push(rect(x0, a.y - far, x1, a.y - RUN));
            }
            if width(Look::North) == 0.0 {
                on.push(rect(x0, b.y + RUN, x1, b.y + far));
            }
            let south = a.y - if width(Look::South) > 0.0 { 0.0 } else { far };
            let north = b.y + if width(Look::North) > 0.0 { 0.0 } else { far };
            (rect(x0, south, x1, north), on)
        };
        let (lane, on) = match s.side {
            Look::South => along(a.y - s.width, a.y),
            Look::North => along(b.y, b.y + s.width),
            Look::West => across(a.x - s.width, a.x),
            Look::East => across(b.x, b.x + s.width),
        };
        lanes.push((lane, s.side));
        roads.extend(on.into_iter().map(|r| (r, s.look.clone())));
    }

    // from each eye to the whole plot nothing stands in the way
    let mut free: Vec<Ring> = Vec::new();
    for c in cameras.iter().filter(|c| !inside && !above(c)) {
        let ring = (0..8).map(|i| f64::from(i) * std::f64::consts::FRAC_PI_4);
        let mut all: Ring = ring
            .map(|t| Point2::new(c.eye[0] + 8e3 * t.cosine(), c.eye[1] + 8e3 * t.sine()))
            .collect();
        all.extend(&plot);
        free.push(hull(all));
    }
    let clear = |ring: &[Point2], all: &[Ring]| !all.iter().any(|r| meet(r, ring));
    let streets: Vec<Ring> = lanes.iter().map(|l| l.0.clone()).collect();

    let houses = tall < HOUSES;
    let pitch = if houses { 23_000.0 } else { 40_000.0 };
    let (mut blocks, mut trees) = (Vec::new(), Vec::new());
    let near = wider(&plot, if houses { 9_000.0 } else { 14_000.0 });
    let count = |l: Mm| ((l + reach) / pitch).ceil() as i64;
    let middle = Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
    let mut park = Vec::new();
    for i in -count((b.x - a.x) / 2.0)..=count((b.x - a.x) / 2.0) {
        for j in -count((b.y - a.y) / 2.0)..=count((b.y - a.y) / 2.0) {
            let of = |k: i64| chance(i, j, k);
            let shift = |k: i64| (of(k) - 0.5) * 0.16 * pitch;
            let (x, y) = (
                middle.x + i as Mm * pitch + shift(1),
                middle.y + j as Mm * pitch + shift(2),
            );
            let half = |k: i64| match houses {
                true => 4_500.0 + 2_000.0 * of(k),
                false => 8_000.0 + 7_000.0 * of(k),
            };
            let (w, d) = (half(3), half(4));
            let ring = rect(x - w, y - d, x + w, y + d);
            let room = wider(&ring, 3_000.0);
            let ok = !meet(&near, &ring)
                && clear(&room, &solid)
                && clear(&room, &streets)
                && clear(&ring, &free);
            if ok && of(5) > 0.2 {
                let storeys = (tall * (0.7 + 0.6 * of(6)) / 3_000.0).round().max(1.0);
                blocks.push(Block {
                    ring,
                    height: storeys * 3_000.0,
                    pitched: houses,
                });
            } else {
                park.extend((0..5).map(|k| {
                    let at = |k: i64| (of(k) - 0.5) * 0.9 * pitch;
                    Point2::new(x + at(20 + 2 * k), y + at(21 + 2 * k))
                }));
            }
            // one in the corner of every lot
            park.push(Point2::new(x + 0.45 * pitch, y + 0.45 * pitch));
        }
    }
    solid.extend(blocks.iter().map(|b: &Block| b.ring.clone()));

    // a belt just outside the plot, and one along the other side of each street
    let mut belt = Vec::new();
    for (k, side) in [Look::South, Look::East, Look::North, Look::West]
        .into_iter()
        .enumerate()
    {
        let on = p.site.streets.iter().find(|s| s.side == side);
        let off = 5_000.0 + on.map_or(0.0, |s| s.width);
        let (lo, hi) = match side {
            Look::South | Look::North => (a.x, b.x),
            Look::West | Look::East => (a.y, b.y),
        };
        let n = ((hi - lo + 60_000.0) / 7_000.0) as i64;
        for i in 0..=n {
            let of = |c: i64| chance(i, 100 + k as i64, c);
            let u = lo - 30_000.0 + i as Mm * 7_000.0 + 4_000.0 * (of(1) - 0.5);
            let v = off + 4_000.0 * of(2);
            belt.push(match side {
                Look::South => Point2::new(u, a.y - v),
                Look::North => Point2::new(u, b.y + v),
                Look::West => Point2::new(a.x - v, u),
                Look::East => Point2::new(b.x + v, u),
            });
        }
    }
    let outside = wider(&plot, 1_500.0);
    let eyes: Ring = cameras
        .iter()
        .map(|c| Point2::new(c.eye[0], c.eye[1]))
        .collect();
    for (i, at) in belt.into_iter().chain(park).enumerate() {
        let height = 6_000.0 + 4_500.0 * chance(i as i64, 7, 7);
        let crown = 0.33 * height;
        let ring = rect(at.x - crown, at.y - crown, at.x + crown, at.y + crown);
        let stem = rect(at.x - 1e3, at.y - 1e3, at.x + 1e3, at.y + 1e3);
        let far = |e: &Point2| (e.x - at.x).hypotenuse(e.y - at.y) > 11_000.0;
        let ok = clear(&ring, &solid)
            && clear(&ring, &free)
            && clear(&stem, &streets)
            && !meet(&outside, &stem)
            && eyes.iter().all(far);
        // two trunks never share a place
        let alone = |t: &Tree| (t.at.x - at.x).hypotenuse(t.at.y - at.y) > 3_500.0;
        if ok && trees.iter().all(alone) {
            let z = p.earth(at);
            trees.push(Tree { at, z, height });
        }
    }

    // on the far side of a street, looking over it
    let mut posts = Vec::new();
    for (k, (lane, side)) in lanes.iter().enumerate() {
        let (from, to) = (lane[0], lane[2]);
        let (lo, hi) = match side {
            Look::South | Look::North => (a.x, b.x),
            Look::West | Look::East => (a.y, b.y),
        };
        let n = (120_000.0 / POST) as i64;
        for i in -n..=n + ((hi - lo) / POST) as i64 {
            let u = lo + i as Mm * POST + 5_000.0;
            let at = match side {
                Look::South => Point2::new(u, from.y - 700.0),
                Look::North => Point2::new(u, to.y + 700.0),
                Look::West => Point2::new(from.x - 700.0, u),
                Look::East => Point2::new(to.x + 700.0, u),
            };
            let foot = rect(at.x - 300.0, at.y - 300.0, at.x + 300.0, at.y + 300.0);
            let others = streets.iter().enumerate().filter(|o| o.0 != k);
            if clear(&foot, &free)
                && clear(&foot, &solid)
                && !others.clone().any(|o| meet(o.1, &foot))
                && eyes
                    .iter()
                    .all(|e| (e.x - at.x).hypotenuse(e.y - at.y) > 6_000.0)
            {
                let over = match side {
                    Look::South => Look::North,
                    Look::North => Look::South,
                    Look::West => Look::East,
                    Look::East => Look::West,
                };
                posts.push((at, over));
            }
        }
    }

    let green = ground.look == "grass";
    let mut lawns = Vec::new();
    if green && !inside {
        let cut = bodies.iter().find(|b| b.name == "ground").into_iter();
        let cut = cut.filter_map(|b| match &b.solid.profile {
            Profile::Polygon { holes, .. } => Some(holes.clone()),
            Profile::Circle { .. } => None,
        });
        let falls = p.lie().is_some();
        lawns.push(Lawn {
            z: top,
            ring: plot.clone(),
            cut: cut.flatten().collect(),
            lies: falls,
        });
        for b in bodies.iter().filter(|b| b.name.starts_with("court.")) {
            lawns.push(Lawn {
                z: if falls { b.solid.z1 } else { top },
                ring: outer(b).to_vec(),
                cut: Vec::new(),
                lies: false,
            });
        }
        let land = named(site::AROUND).next().map_or(top, |b| match falls {
            true => top + b.solid.z1 - p.earth_ends().1,
            false => b.solid.z1,
        });
        let gone = [vec![plot.clone()], streets, solid].concat();
        lawns.push(Lawn {
            z: land,
            ring: wider(&plot, 60_000.0),
            cut: gone,
            lies: falls,
        });
    }
    let dressed = named("neighbour.").zip(&p.site.neighbours);
    let dressed = dressed.filter(|(_, n)| n.look == "massing");
    let dressed = dressed.map(|(b, n)| (b.name.clone(), outer(b).to_vec(), n.height));
    Some(Around {
        z: top,
        clear: CLEAR[high],
        dressed: dressed.collect(),
        blocks,
        trees,
        posts,
        roads,
        lawns,
        fall: p.lie().map(|(at, k)| (at, k, p.earth_ends())),
        eyes,
        green,
    })
}

impl Around {
    /// For outside.py, in metres.
    pub fn json(&self) -> String {
        let m = |v: Mm| v / 1000.0;
        let ends = |r: &[Point2]| {
            let (a, b) = (r[0], r[2.min(r.len() - 1)]);
            [m(a.x), m(a.y), m(b.x), m(b.y)]
        };
        let ring = |r: &Ring| {
            let all: Vec<String> = r.iter().map(|q| list([m(q.x), m(q.y)])).collect();
            format!("[{}]", all.join(","))
        };
        let rows = |it: &mut dyn Iterator<Item = String>| it.collect::<Vec<_>>().join(",");
        let kind = |b: bool| if b { 1.0 } else { 0.0 };
        let block = |r: &[Point2], h: Mm, pitched: bool| {
            list(ends(r).into_iter().chain([m(h), kind(pitched)]))
        };
        let turn = |l: &Look| {
            [180.0, 0.0, -90.0, 90.0][match l {
                Look::South => 0,
                Look::North => 1,
                Look::East => 2,
                Look::West => 3,
            }]
        };
        let ring = &ring;
        let fall = self.fall.map_or(String::new(), |(at, k, (lo, hi))| {
            let all = list([m(at.x), m(at.y), k.x, k.y, m(lo), m(hi)]);
            format!("\"fall\":{all},")
        });
        format!(
            "{{{fall}\"z\":{},\"clear\":{},\"green\":{},\"blocks\":[{}],\"dressed\":[{}],\"trees\":[{}],\
             \"posts\":[{}],\"roads\":[{}],\"lawns\":[{}],\"eyes\":{}}}",
            m(self.z),
            m(self.clear),
            self.green,
            rows(
                &mut self
                    .blocks
                    .iter()
                    .map(|b| block(&b.ring, b.height, b.pitched))
            ),
            rows(&mut self.dressed.iter().map(|(n, r, h)| {
                format!(
                    "[{},{}]",
                    text(&format!("site/space/{n}")),
                    block(r, *h, false)
                )
            })),
            rows(&mut self.trees.iter().map(|t| list([
                m(t.at.x),
                m(t.at.y),
                m(t.z - 100.0),
                m(t.height)
            ]))),
            rows(
                &mut self
                    .posts
                    .iter()
                    .map(|(q, l)| list([m(q.x), m(q.y), turn(l)]))
            ),
            rows(
                &mut self
                    .roads
                    .iter()
                    .map(|(r, look)| { format!("[{},{}]", text(look), list(ends(r))) })
            ),
            rows(&mut self.lawns.iter().map(|l| {
                let cut = rows(&mut l.cut.iter().map(ring));
                let lies = if l.lies { ",1" } else { "" };
                format!("[{},{},[{cut}]{lies}]", m(l.z), ring(&l.ring))
            })),
            ring(&self.eyes)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimowl_core::resolve::{MemLoader, load};
    use bimowl_geom::shots::camera;

    const SITE: &str = "site ground 6000 at -150\nsite street south width 7000\n\
        site neighbour west gap 4000 size 9000x10000 height 6500\n";

    fn with(site: &str) -> (Project, Geometry) {
        let src = format!(
            "grid x A..C every 6000\ngrid y 1..3 every 5000\n\
             level L0 at 0 use t\nlevel L1 at 3000 use t\n{site}\
             shot a from sw\nshot b from ne eye 90000 distance 60000\n\
             type slab S thickness 200 material concrete\ntemplate t\n  slab S within A/1 .. C/3\n"
        );
        let l = MemLoader([("t.bimowl".to_string(), src)].into());
        let (p, d) = load("t.bimowl", &l);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        let g = bimowl_geom::build(&p);
        (p, g)
    }

    fn seen(p: &Project, g: &Geometry, shot: usize) -> Around {
        let c = camera(p, g, &p.shots[shot]).unwrap();
        around(p, g, &[&c], false).unwrap()
    }

    #[test]
    fn nothing_is_in_the_way_of_the_camera_or_the_model() {
        let (p, g) = with(SITE);
        let c = camera(&p, &g, &p.shots[0]).unwrap();
        let a = seen(&p, &g, 0);
        assert!(a.blocks.len() > 100 && a.trees.len() > 100 && a.posts.len() > 4);
        let (lo, hi) = p.plot().unwrap();
        let plot = rect(lo.x, lo.y, hi.x, hi.y);
        let sight = hull([vec![Point2::new(c.eye[0], c.eye[1])], plot.clone()].concat());
        let street = rect(lo.x - 1e5, lo.y - 7000.0, hi.x + 1e5, lo.y);
        let beside = &a.dressed[0].1;
        for b in &a.blocks {
            for r in [&plot, &sight, &street, beside] {
                assert!(!meet(&b.ring, r), "{:?}", b.ring);
            }
        }
        for at in a
            .trees
            .iter()
            .map(|t| t.at)
            .chain(a.posts.iter().map(|p| p.0))
        {
            let r = rect(at.x - 100.0, at.y - 100.0, at.x + 100.0, at.y + 100.0);
            for no in [&plot, &sight, &street, beside] {
                assert!(!meet(&r, no), "{at:?}");
            }
        }
    }

    #[test]
    fn the_town_is_as_tall_as_the_model_says_and_the_same_every_time() {
        let (p, g) = with(SITE);
        let a = seen(&p, &g, 0);
        assert!(a.blocks.iter().all(|b| b.pitched && b.height <= 9000.0));
        assert_eq!(a.json(), seen(&p, &g, 0).json());
        let (p, g) = with(&SITE.replace("height 6500", "height 30000"));
        let a = seen(&p, &g, 0);
        assert!(a.blocks.iter().all(|b| !b.pitched && b.height >= 21_000.0));
        // from above one sees further
        let far = seen(&p, &g, 1);
        assert!(far.blocks.len() > a.blocks.len() && far.clear > a.clear);
    }

    #[test]
    fn a_model_without_ground_stands_alone_and_a_look_of_its_own_stays() {
        let (p, g) = with("");
        let c = camera(&p, &g, &p.shots[0]).unwrap();
        assert!(around(&p, &g, &[&c], false).is_none());
        let (p, g) = with(&SITE.replace("height 6500", "height 6500 look brick"));
        assert!(seen(&p, &g, 0).dressed.is_empty());
    }

    /// The plot is 22 m from north to south and falls 4.4 m: 1 in 5.
    #[test]
    fn what_stands_around_a_slope_stands_on_it() {
        let (p, g) = with(&SITE.replace("at -150", "at -150 falls 4400 south"));
        let a = seen(&p, &g, 0);
        for t in &a.trees {
            assert_eq!(t.z, p.earth(t.at));
        }
        let heights: Vec<Mm> = a.trees.iter().map(|t| t.z).collect();
        let (lo, hi) = p.earth_ends();
        assert!(heights.contains(&lo) && heights.contains(&hi));
        // plot and land go with the slope, the land a little under the plot as on level ground
        assert!(a.lawns.iter().all(|l| l.lies));
        let (q, h) = with(SITE);
        let flat = seen(&q, &h, 0);
        for (l, f) in a.lawns.iter().zip(&flat.lawns) {
            assert!((l.z - f.z).abs() < 1e-6, "{} {}", l.z, f.z);
        }
        assert!(
            a.json().starts_with("{\"fall\":[0,10,0,0.2,"),
            "{}",
            &a.json()[..60]
        );
        assert!(!flat.json().contains("fall"));
    }
}
