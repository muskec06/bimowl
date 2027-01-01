// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Load take-down for pre-sizing: every piece of floor, wall and beam goes to the nearest column
//! or bearing wall below it, and from there down to the ground. Loads are as the model states
//! them, without any factor; no wind, no earthquake, no continuity (D-009).

use crate::transfer::{Beams, OnBeam, Way};
use crate::{Body, Earth, Few, On, Path, SEAT, Storeys, TOUCH, away, body, posts};
use bimowl_core::math::Exact;
use bimowl_core::model::{Base, ElementData, Kind, Load, Mm, Point2, Project, density};
use bimowl_geom::poly::inside;
use bimowl_geom::{Geometry, Item, Prism, Profile};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

/// Largest side of the pieces a floor is cut into (mm).
const PIECE: Mm = 250.0;
/// Weight of 1 kg, in kN.
const G: f64 = 9.81e-3;

/// Unfactored load in kN.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Weight {
    /// Of the elements of the model.
    pub own: f64,
    /// Of what `load … dead` adds.
    pub dead: f64,
    pub live: f64,
}

impl Weight {
    pub fn sum(&self) -> f64 {
        self.own + self.dead + self.live
    }

    pub(crate) fn add(&mut self, o: Weight, share: f64) {
        self.own += o.own * share;
        self.dead += o.dead * share;
        self.live += o.live * share;
    }
}

/// A column or bearing wall and what arrives at its foot.
#[derive(Debug, Clone, PartialEq)]
pub struct Foot {
    /// Index in `Project::elements`.
    pub element: usize,
    /// Floor area that rests on it directly, in m².
    pub area: f64,
    /// The same with everything above.
    pub area_above: f64,
    pub load: Weight,
    /// Its own weight, in kN.
    pub own: f64,
    pub on_ground: bool,
}

/// The part of an element that is no column or bearing wall that goes to one of these.
#[derive(Debug, Clone, PartialEq)]
pub struct Given {
    pub element: usize,
    /// `None`: nothing is below it.
    pub to: Option<usize>,
    pub load: Weight,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct TakeDown {
    /// In model order.
    pub feet: Vec<Foot>,
    /// What everything else hands to the feet, in model order.
    pub given: Vec<Given>,
    /// What columns and bearing walls put on transfer beams, from the top down.
    pub on_beams: Vec<OnBeam>,
    /// Everything that is not on the ground itself; it equals the load of the feet on the ground
    /// plus `lost`.
    pub total: Weight,
    /// What has no column or bearing wall below at all.
    pub lost: Weight,
    /// What lies on the ground over a raft, by raft: floors with their loads, walls that do not
    /// bear. It is in no foot and not in `total`.
    pub on_rafts: BTreeMap<usize, Weight>,
    /// Floor without a `load` line, m² by use; "" is floor outside every space.
    pub bare: BTreeMap<String, f64>,
    /// Material words without a density; they weigh nothing here.
    pub unknown: BTreeSet<String>,
}

/// `a` to `b` cut at the multiples of [`PIECE`], where the middle between two axes mostly is.
fn steps(a: Mm, b: Mm) -> Vec<(Mm, Mm)> {
    let mut out = Vec::new();
    let mut from = a;
    while from < b {
        let next = ((from / PIECE + 1e-6).floor() + 1.0) * PIECE;
        let to = if next > b - 1e-3 { b } else { next };
        out.push((from, to));
        from = to;
    }
    out
}

/// A piece of a floor or of something else that hands its load down.
struct Share<'a> {
    area: Mm,
    /// Place in the list of posts that may carry it.
    to: Option<usize>,
    /// Use of the room it lies in, and what the model says that carries.
    usage: Option<&'a str>,
    rate: Option<&'a Load>,
}

/// Tells most plans apart: a point and the area.
fn mark(plan: &Profile) -> [u64; 3] {
    let q = match plan {
        Profile::Circle { center, .. } => *center,
        Profile::Polygon { outer, .. } => outer.first().copied().unwrap_or_default(),
    };
    [q.x, q.y, plan.area()].map(f64::to_bits)
}

type Case = (usize, Option<usize>, u64, [u64; 3]);

/// A plan and its shares.
type Plan<'a> = (&'a Profile, Rc<Vec<Share<'a>>>);

/// Storeys alike hand their loads down alike: each of them asks once.
#[derive(Default)]
struct Alike<'a> {
    /// Lists of posts that lie alike, and lists of rooms with their uses.
    posts: Vec<Rc<Vec<usize>>>,
    rooms: Vec<&'a str>,
    /// By list of posts, list of rooms and the height where earth beside a basement counts.
    known: HashMap<Case, Vec<Plan<'a>>>,
}

impl<'a> Alike<'a> {
    /// The number of a list of posts; the same where all lie at the same places.
    fn of_posts(&mut self, posts: &[Body], among: Few) -> usize {
        let same = |k: &usize, o: &usize| {
            let (a, b) = (&posts[*k], &posts[*o]);
            (a.boxy, a.low, a.high) == (b.boxy, b.low, b.high) && a.plan == b.plan
        };
        let like =
            |x: &Few| x.len() == among.len() && x.iter().zip(among.iter()).all(|(k, o)| same(k, o));
        self.posts.iter().position(like).unwrap_or_else(|| {
            self.posts.push(among);
            self.posts.len() - 1
        })
    }

    fn of_rooms(&mut self, level: &'a str, same: impl Fn(&str) -> bool) -> usize {
        self.rooms.iter().position(|l| same(l)).unwrap_or_else(|| {
            self.rooms.push(level);
            self.rooms.len() - 1
        })
    }
}

/// A space, with the box around its outline.
#[derive(PartialEq)]
struct Room<'a> {
    usage: &'a str,
    /// What the model says it carries.
    rate: Option<&'a Load>,
    outer: &'a [Point2],
    area: Mm,
    low: Point2,
    high: Point2,
}

impl<'a> Room<'a> {
    fn new(usage: &'a str, rate: Option<&'a Load>, outer: &'a [Point2], area: Mm) -> Self {
        let end = |of: fn(Mm, Mm) -> Mm, v: fn(&Point2) -> Mm, from: Mm| {
            outer.iter().map(v).fold(from, of)
        };
        Room {
            usage,
            rate,
            outer,
            area,
            low: Point2::new(
                end(f64::min, |q| q.x, f64::MAX),
                end(f64::min, |q| q.y, f64::MAX),
            ),
            high: Point2::new(
                end(f64::max, |q| q.x, f64::MIN),
                end(f64::max, |q| q.y, f64::MIN),
            ),
        }
    }

    fn holds(&self, q: Point2) -> bool {
        q.x > self.low.x
            && q.x < self.high.x
            && q.y > self.low.y
            && q.y < self.high.y
            && inside(q, self.outer)
    }
}

/// Cuts a plan into pieces: the middle and area of each. The areas add up to that of the plan.
pub(crate) fn pieces(plan: &Profile) -> Vec<(Point2, Mm)> {
    let (outer, holes) = match plan {
        Profile::Circle { center, .. } => return vec![(*center, plan.area())],
        Profile::Polygon { outer, holes } => (outer, holes),
    };
    // between two corners every side is straight, so the middle of a strip gives its true area
    let mut ys: Vec<Mm> = holes.iter().chain([outer]).flatten().map(|q| q.y).collect();
    ys.sort_by(f64::total_cmp);
    ys.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    let across = |ring: &[Point2], y: Mm| -> Vec<Mm> {
        let mut xs: Vec<Mm> = (0..ring.len())
            .map(|i| (ring[i], ring[(i + 1) % ring.len()]))
            .filter(|(a, b)| (a.y > y) != (b.y > y))
            .map(|(a, b)| a.x + (y - a.y) / (b.y - a.y) * (b.x - a.x))
            .collect();
        xs.sort_by(f64::total_cmp);
        xs
    };
    let mut out = Vec::new();
    for w in ys.windows(2) {
        for (y0, y1) in steps(w[0], w[1]) {
            let y = (y0 + y1) / 2.0;
            let mut free: Vec<(Mm, Mm)> = across(outer, y)
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| (c[0], c[1]))
                .collect();
            for h in holes {
                for c in across(h, y).as_chunks::<2>().0 {
                    free = free
                        .iter()
                        .flat_map(|&(a, b)| [(a, b.min(c[0])), (a.max(c[1]), b)])
                        .filter(|(a, b)| b > a)
                        .collect();
                }
            }
            for (a, b) in free {
                for (x0, x1) in steps(a, b) {
                    out.push((Point2::new((x0 + x1) / 2.0, y), (x1 - x0) * (y1 - y0)));
                }
            }
        }
    }
    out
}

/// Distance in plan from `q` to a body.
pub(crate) fn away_from(q: Point2, b: &Body) -> Mm {
    let gap = |v: Mm, lo: Mm, hi: Mm| (lo - v).max(v - hi).max(0.0);
    match b.boxy {
        true => gap(q.x, b.low.x, b.high.x).hypotenuse(gap(q.y, b.low.y, b.high.y)),
        false => b.plan.iter().map(|s| away(q, s)).fold(f64::MAX, f64::min),
    }
}

/// Side of the squares that remember which posts can be nearest (mm).
pub(crate) const TILE: Mm = 2000.0;

/// Finds the nearest of some posts in plan, the first one if two are as near.
struct Near<'a> {
    posts: &'a [Body<'a>],
    among: Vec<usize>,
    tiles: HashMap<(i64, i64), Few>,
    /// The square asked for last: the next point mostly lies in it too.
    last: Option<((i64, i64), Few)>,
}

impl<'a> Near<'a> {
    fn new(posts: &'a [Body<'a>], among: Vec<usize>) -> Self {
        Near {
            posts,
            among,
            tiles: HashMap::new(),
            last: None,
        }
    }

    /// Place in the list of posts of what is nearest to `q`.
    fn place(&mut self, q: Point2) -> Option<usize> {
        let k = self.find(q)?;
        self.among.iter().position(|o| *o == k)
    }

    fn find(&mut self, q: Point2) -> Option<usize> {
        let (tx, ty) = ((q.x / TILE).floor(), (q.y / TILE).floor());
        let (posts, among) = (self.posts, &self.among);
        let tile = (tx as i64, ty as i64);
        if self.last.as_ref().is_none_or(|(t, _)| *t != tile) {
            let few = self.tiles.entry(tile).or_insert_with(|| {
                let mid = Point2::new((tx + 0.5) * TILE, (ty + 0.5) * TILE);
                let d: Vec<Mm> = among.iter().map(|&k| away_from(mid, &posts[k])).collect();
                // nothing in the square is farther than half its diagonal from the middle
                let most = d.iter().copied().fold(f64::MAX, f64::min) + TILE * 1.415;
                let kept = among.iter().zip(&d).filter(|(_, d)| **d <= most);
                Rc::new(kept.map(|(k, _)| *k).collect())
            });
            self.last = Some((tile, Rc::clone(few)));
        }
        let few = self.last.iter().flat_map(|(_, few)| few.iter());
        let mut best: Option<(Mm, usize)> = None;
        for &k in few {
            let b = &posts[k];
            // farther along one axis than the best of them
            let past = |v: Mm, lo: Mm, hi: Mm, d: Mm| lo - v >= d || v - hi >= d;
            let beyond = |d: Mm| past(q.x, b.low.x, b.high.x, d) || past(q.y, b.low.y, b.high.y, d);
            if best.is_some_and(|(o, _)| beyond(o)) {
                continue;
            }
            let d = away_from(q, b);
            if best.is_none_or(|(o, _)| d < o - 1e-6) {
                best = Some((d, k));
            }
        }
        best.map(|b| b.1)
    }
}

/// Follows the loads down; `g` as for [`crate::path`].
pub fn take_down(p: &Project, g: &Geometry) -> TakeDown {
    take_down_on(p, g, &crate::path(p, g))
}

/// [`take_down`] when the load path is known.
pub fn take_down_on(p: &Project, g: &Geometry, path: &Path) -> TakeDown {
    let posts = posts(p, g);
    let mut out = TakeDown::default();
    let Some(ground) = posts.iter().map(|b| b.z0).reduce(f64::min) else {
        return out;
    };
    let grounded = |z: Mm| z <= ground + TOUCH;
    // beside a basement
    let earth = Earth::of(p, g);
    let stands: HashSet<usize> = path
        .columns
        .iter()
        .chain(&path.walls)
        .filter(|x| x.1 == [On::Ground])
        .map(|x| x.0)
        .collect();
    let carry = Storeys::default();
    let below = |z: Mm, seat: Mm| {
        carry.of(&posts, (z, seat), |b| {
            b.z0 < z - TOUCH && b.z1 >= z - seat - TOUCH
        })
    };
    // one finder for everything that starts at the same height
    let mut finders: HashMap<(u64, u64), Near> = HashMap::new();
    let mut load = vec![Weight::default(); posts.len()];
    let mut alone = vec![0.0; posts.len()];
    let mut area = vec![(0.0, 0.0); posts.len()];
    let rank: HashMap<usize, usize> = posts.iter().enumerate().map(|(k, b)| (b.i, k)).collect();
    let rate = |usage: Option<&str>, level: &str| {
        let of = |named: bool| {
            p.loads.iter().find(|l| {
                l.usage.as_deref() == usage
                    && match &l.levels {
                        Some(on) => named && on.iter().any(|x| x == level),
                        None => !named,
                    }
            })
        };
        of(true).or_else(|| of(false))
    };
    // spaces per level, the smallest first: a room says more than the flat around it
    let mut spaces: HashMap<&str, Vec<Room>> = HashMap::new();
    for (e, it) in p.elements.iter().zip(&g.items) {
        if let (ElementData::Space(s), Some(Profile::Polygon { outer, .. })) =
            (&e.data, it.solids.first().map(|s| &s.profile))
        {
            let a = it.solids[0].profile.area();
            spaces.entry(e.level.as_str()).or_default().push(Room::new(
                &s.usage,
                rate(Some(&s.usage), &e.level),
                outer,
                a,
            ));
        }
    }
    for v in spaces.values_mut() {
        v.sort_by(|a, b| a.area.total_cmp(&b.area));
    }
    let rafts: Vec<(usize, &str, &Prism)> = (p.elements.iter().zip(&g.items).enumerate())
        .filter(|(_, (e, _))| {
            matches!(&e.data, ElementData::Footing(x) if matches!(x.base, Base::Raft(_)))
        })
        .filter_map(|(i, (e, it))| Some((i, e.level.as_str(), it.solids.first()?)))
        .collect();
    let of_floor = |level: &str, q: Point2| {
        let here = spaces.get(level).map_or(&[][..], Vec::as_slice);
        let mut rooms = here.iter().filter(|x| x.holds(q));
        let first = rooms.next();
        let l = first.and_then(|x| x.rate.or_else(|| rooms.find_map(|x| x.rate)));
        (first.map(|x| x.usage), l.or_else(|| rate(None, level)))
    };
    let mut alike = Alike::default();
    let none = Vec::new();
    let of_level = |l: &str| spaces.get(l).unwrap_or(&none);
    let kinds: HashMap<&str, usize> = (p.levels.iter())
        .map(|l| {
            let l = l.name.as_str();
            let by = |l: &str| rate(None, l).map(std::ptr::from_ref);
            let same = |o: &str| by(o) == by(l) && of_level(o) == of_level(l);
            (l, alike.of_rooms(l, same))
        })
        .collect();
    let mut lists: HashMap<(u64, u64), (usize, Few)> = HashMap::new();
    for (i, (e, it)) in p.elements.iter().zip(&g.items).enumerate() {
        let own = weight(p, i, it, &mut out.unknown);
        if let Some(&k) = rank.get(&i) {
            load[k].own += own;
            alone[k] = own;
            out.total.own += own;
            continue;
        }
        let Some(b) = body(i, it) else {
            continue;
        };
        let slab = e.kind() == Kind::Slab;
        // a floor or a wall on the lowest level rests on the ground, not on a column
        if matches!(e.kind(), Kind::Space | Kind::Footing) {
            continue;
        }
        let foot_at = if slab { b.z1 } else { b.z0 };
        let whole: f64 = it.solids.iter().map(Prism::volume).sum();
        let here = || rafts.iter().filter(|r| r.1 == e.level);
        // one that lies on a raft presses the soil under it
        if here().next().is_some() && whole > 0.0 {
            let all = it.solids.iter().flat_map(|s| {
                let of = pieces(&s.profile).into_iter();
                of.map(move |(q, a)| (q, a, s.z1 - s.z0))
            });
            for (q, a, high) in all.filter(|x| grounded(foot_at) || earth.holds(x.0, foot_at)) {
                let under = |r: &&(usize, &str, &Prism)| away(q, &r.2.profile) <= 0.0;
                let Some(r) = here().find(under) else {
                    continue;
                };
                let l = of_floor(&e.level, q).1.filter(|_| slab);
                let (dead, live) = l.map_or((0.0, 0.0), |l| (l.dead, l.live));
                let w = Weight {
                    own: own * a * high / whole,
                    dead: dead * a / 1e6,
                    live: live * a / 1e6,
                };
                out.on_rafts.entry(r.0).or_default().add(w, 1.0);
            }
        }
        if grounded(foot_at) {
            continue;
        }
        // a roof that falls stands on what the load path says
        let roof = it.pitched.as_ref().and_then(|_| {
            let s = path.slabs.iter().find(|s| s.slab == i)?;
            let on = s.on.iter().filter_map(|x| match x {
                On::Element(o) => rank.get(o).copied(),
                On::Ground => None,
            });
            Some(on.collect::<Vec<_>>())
        });
        let seat = match e.kind() {
            Kind::Beam | Kind::Slab => 0.0,
            _ => SEAT,
        };
        let at = (b.z0.to_bits(), seat.to_bits());
        // nothing else is like a roof
        let (kind, few) = match &roof {
            Some(on) => (None, Rc::new(on.clone())),
            None => {
                let list = lists.entry(at).or_insert_with(|| {
                    let few = below(b.z0, seat);
                    (alike.of_posts(&posts, Rc::clone(&few)), few)
                });
                (Some(list.0), Rc::clone(&list.1))
            }
        };
        let mut own_finder = roof.map(|on| Near::new(&posts, on));
        let foot = match &mut own_finder {
            Some(f) => f,
            None => finders
                .entry(at)
                .or_insert_with(|| Near::new(&posts, below(b.z0, seat).to_vec())),
        };
        let mut asked = |plan: &Profile| -> Vec<Share> {
            let all = pieces(plan).into_iter();
            let all = all.filter(|(q, _)| !earth.holds(*q, foot_at));
            all.map(|(q, area)| {
                let (usage, rate) = match slab {
                    true => of_floor(&e.level, q),
                    false => (None, None),
                };
                let to = foot.place(q);
                Share {
                    area,
                    to,
                    usage,
                    rate,
                }
            })
            .collect()
        };
        let mut shares: BTreeMap<Option<usize>, Weight> = BTreeMap::new();
        for s in &it.solids {
            let shared = match kind {
                None => Rc::new(asked(&s.profile)),
                Some(list) => {
                    let high = match earth.reaches(foot_at) {
                        true => foot_at.to_bits(),
                        false => 0,
                    };
                    let rooms = slab.then(|| kinds.get(e.level.as_str()).copied());
                    let known = (alike.known)
                        .entry((list, rooms.flatten(), high, mark(&s.profile)))
                        .or_default();
                    match known.iter().find(|x| *x.0 == s.profile) {
                        Some(x) => Rc::clone(&x.1),
                        None => {
                            let all = Rc::new(asked(&s.profile));
                            known.push((&s.profile, Rc::clone(&all)));
                            all
                        }
                    }
                }
            };
            for x in shared.iter() {
                let a = x.area;
                let mut w = Weight {
                    own: own * a * (s.z1 - s.z0) / whole,
                    ..Weight::default()
                };
                let m2 = a / 1e6;
                if slab {
                    match x.rate {
                        Some(l) => (w.dead, w.live) = (l.dead * m2, l.live * m2),
                        None => *out.bare.entry(x.usage.unwrap_or("").into()).or_default() += m2,
                    }
                }
                out.total.add(w, 1.0);
                let to = x.to.map(|n| few[n]);
                shares.entry(to).or_default().add(w, 1.0);
                match to {
                    Some(k) => {
                        load[k].add(w, 1.0);
                        if slab {
                            area[k].0 += m2;
                            area[k].1 += m2;
                        }
                    }
                    None => out.lost.add(w, 1.0),
                }
            }
        }
        out.given.extend(shares.into_iter().map(|(k, load)| Given {
            element: i,
            to: k.map(|k| posts[k].i),
            load,
        }));
    }
    let is_beam = |i: &usize| p.elements[*i].kind() == Kind::Beam;
    let held: HashMap<usize, Vec<usize>> = path
        .columns
        .iter()
        .chain(&path.walls)
        .map(|(i, on)| {
            let on = on.iter().filter_map(|x| match x {
                On::Element(o) => Some(*o),
                On::Ground => None,
            });
            (*i, on.filter(is_beam).collect::<Vec<_>>())
        })
        .filter(|x| !x.1.is_empty())
        .collect();
    let beams = (!held.is_empty()).then(|| Beams::new(p, g, path));
    // from the top down: what stands on others hands everything on
    let mut order: Vec<usize> = (0..posts.len()).collect();
    order.sort_by(|a, b| posts[*b].z0.total_cmp(&posts[*a].z0));
    for k in order {
        let b = &posts[k].footed();
        if grounded(b.z0) || stands.contains(&b.i) {
            continue;
        }
        if let (Some(on), Some(beams)) = (held.get(&b.i), &beams) {
            let mut way = Way::default();
            if b.kind == Kind::Column {
                beams.stand(on, b.mid(), 1.0, &mut way);
            } else {
                let whole: f64 = b.plan.iter().map(|s| s.area()).sum();
                for (q, a) in b.plan.iter().flat_map(|s| pieces(s)) {
                    let far = |i: &usize| beams.body(*i).map_or(f64::MAX, |b| away_from(q, b));
                    let near = on.iter().min_by(|x, y| far(x).total_cmp(&far(y)));
                    if let Some(i) = near {
                        beams.follow(*i, q, a / whole, &mut way);
                    }
                }
            }
            if !way.feet.is_empty() {
                let (l, up) = (load[k], area[k].1);
                for (i, share) in way.feet {
                    if let Some(&o) = rank.get(&i) {
                        load[o].add(l, share);
                        area[o].1 += up * share;
                    }
                }
                for (beam, x, share) in way.on {
                    let mut part = Weight::default();
                    part.add(l, share);
                    out.on_beams.push(OnBeam {
                        beam,
                        x,
                        from: b.i,
                        load: part,
                    });
                }
                continue;
            }
        }
        let foot = below(b.z0, SEAT);
        // a column goes to the column under it before any wall beside it
        let alike: Vec<usize> = foot
            .iter()
            .copied()
            .filter(|&o| posts[o].kind == b.kind && reaches(b, &posts[o]))
            .collect();
        let mut own_finder = (!alike.is_empty()).then(|| Near::new(&posts, alike));
        let foot = match &mut own_finder {
            Some(f) => f,
            None => finders
                .entry((b.z0.to_bits(), SEAT.to_bits()))
                .or_insert_with(|| Near::new(&posts, foot.to_vec())),
        };
        let whole: f64 = b.plan.iter().map(|s| s.area()).sum();
        let (l, up) = (load[k], area[k].1);
        for s in &b.plan {
            for (q, a) in pieces(s) {
                match foot.find(q) {
                    Some(o) => {
                        load[o].add(l, a / whole);
                        area[o].1 += up * a / whole;
                    }
                    None => out.lost.add(l, a / whole),
                }
            }
        }
    }
    out.feet = posts
        .iter()
        .enumerate()
        .map(|(k, b)| Foot {
            element: b.i,
            area: area[k].0,
            area_above: area[k].1,
            load: load[k],
            own: alone[k],
            on_ground: grounded(b.z0) || stands.contains(&b.i),
        })
        .collect();
    out
}

/// The plans of two bodies have a common box.
fn reaches(a: &Body, b: &Body) -> bool {
    a.low.x < b.high.x && b.low.x < a.high.x && a.low.y < b.high.y && b.low.y < a.high.y
}

/// What an element weighs, in kN.
pub(crate) fn weight(p: &Project, i: usize, it: &Item, unknown: &mut BTreeSet<String>) -> f64 {
    let name = match &p.elements[i].data {
        ElementData::Wall(x) => &x.wall_type,
        ElementData::Slab(x) => &x.slab_type,
        ElementData::Column(x) => &x.column_type,
        ElementData::Beam(x) => &x.beam_type,
        ElementData::Footing(x) => &x.footing_type,
        ElementData::Space(_)
        | ElementData::Opening(_)
        | ElementData::Parking(_)
        | ElementData::Run(_)
        | ElementData::Drain(_) => return 0.0,
        // furniture is part of the live load; a tank full of water is not
        ElementData::Piece(x) => {
            let keeps = p.types.keeps(&x.piece_type);
            return keeps.map_or(0.0, |k| k.0 * G);
        }
        _ => "",
    };
    // a stair or ramp has no type and no material word: it is cast with the floors
    let word = match p.elements[i].kind() {
        Kind::Stair | Kind::Ramp if it.material.is_empty() => "concrete",
        _ => &it.material,
    };
    if let Some(d) = p.types.density.get(&(it.kind, name.to_string())) {
        let mm3 = match it.kind {
            Kind::Stair => it.parts.iter().map(bimowl_geom::Part::volume).sum(),
            _ => it.net_volume(),
        };
        return mm3 / 1e9 * d * G;
    }
    let mut of = |word: &str, mm3: f64| {
        let d = density(word).unwrap_or_else(|| {
            if mm3 > 0.0 {
                unknown.insert(word.to_string());
            }
            0.0
        });
        mm3 / 1e9 * d * G
    };
    // curtain walls, windows and doors are mostly air: count their bars and panes
    let layers = match it.kind {
        Kind::Wall => p.types.wall.get(name).map(|t| (&t.layers, t.thickness)),
        Kind::Slab => p.types.slab.get(name).map(|t| (&t.layers, t.thickness)),
        _ => None,
    };
    if let Some((layers, all)) = layers.filter(|l| !l.0.is_empty()) {
        let each = layers.iter().map(|l| {
            let mm3 = it.net_volume() * l.total() / all;
            let (own, part) = match l.studs() {
                Some((w, part)) => (of(w, mm3 * part), part),
                None => (of(&l.material, mm3), 0.0),
            };
            own + (l.fill.as_ref()).map_or(0.0, |w| of(w, mm3 * (1.0 - part)))
        });
        each.sum()
    } else if it.parts.is_empty() {
        of(word, it.net_volume())
    } else {
        it.parts
            .iter()
            .map(|x| {
                // panels of a curtain wall may be named by a look, which says nothing of weight
                let named =
                    density(&x.material).is_none() && p.types.looks.contains_key(&x.material);
                let word = if named { "glass" } else { &x.material };
                of(word, x.volume())
            })
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_add_up() {
        let q = |x: f64, y: f64| Point2::new(x, y);
        let outer = vec![
            q(0.0, 0.0),
            q(5000.0, 0.0),
            q(4000.0, 3000.0),
            q(700.0, 2100.0),
        ];
        let hole = |x: f64| {
            vec![
                q(x, 500.0),
                q(x + 600.0, 500.0),
                q(x + 600.0, 1100.0),
                q(x, 1300.0),
            ]
        };
        let plan = Profile::Polygon {
            outer,
            holes: vec![hole(1500.0), hole(2900.0)],
        };
        let sum: f64 = pieces(&plan).iter().map(|x| x.1).sum();
        assert!((sum - plan.area()).abs() < 1.0, "{sum} {}", plan.area());
    }
}
