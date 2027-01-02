// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The room as the search sees it, and the search.

use crate::Line;
use bimowl_core::lang::ast::{Name, PieceItem, PlacePat, Span};
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Look, Mm, Piece, PieceType, Point2, Project};
use bimowl_geom::Geometry;
use bimowl_geom::furniture::{self, Frame};
use bimowl_geom::poly::inside;
use bimowl_lint::{Gap, Trial, overlap};

/// From here on (mm) a piece takes the light of a window it stands before.
const TALL: Mm = 1200.0;
/// Free beside a toilet (mm): IRC R307.1 wants 15 in from its middle.
const BESIDE: Mm = 190.0;
/// Whole layouts looked at for one room; one set needs up to about 130, two or three some more.
const LOOKS: u32 = 150;
/// Good places tried for one group before the next, by its turn.
const TRIES: [usize; 4] = [10, 5, 3, 2];
/// The same, how many of them on one wall, and full looks where one wants many layouts to choose from.
const MANY: ([usize; 4], usize, u32) = ([24, 12, 6, 3], 6, 6000);

/// What looks lost without a wall behind it.
const BACKED: [&str; 7] = [
    "lowboard",
    "shelf",
    "wardrobe",
    "open-wardrobe",
    "kitchen",
    "corner-kitchen",
    "washer",
];

/// m² from which fewer of them are looked at.
const LARGE: f64 = 5.0;

/// Where one piece is and what it is.
pub type Stand = (Frame, PieceType);

pub struct Room {
    trial: Trial,
    name: String,
    pub ring: Vec<Point2>,
    /// m² between the walls.
    pub area: f64,
    /// Whether it is a room of a home.
    pub home: bool,
    /// One eats in a room it is open to.
    pub meals: bool,
    gaps: Vec<Gap>,
    /// Types of the sets that the model has not declared.
    own: Vec<(String, PieceType)>,
    /// Full looks at a room that are still allowed.
    looks: u32,
    /// Every whole layout found, where many are wanted, each with how much of it is less than one would like.
    many: Option<Vec<(usize, Vec<Line>)>>,
}

/// One way to furnish a part of a room, with what speaks against it; smaller is better.
pub struct Try {
    pub line: Line,
    pub cost: f64,
}

/// Pieces that belong together: from what one would like to what will do.
pub struct Group {
    pub weight: f64,
    pub forms: Vec<Form>,
    /// Said if not even the last form has a place.
    pub what: String,
}

pub struct Form {
    /// What is missing from the first form, in words.
    pub less: Option<String>,
    pub places: Vec<Line>,
    /// What speaks against new pieces beside those that stand; `None`: not there.
    pub judge: fn(&Room, &[Stand], &[Stand]) -> Option<f64>,
}

pub fn item(piece: &str, place: PlacePat) -> PieceItem {
    PieceItem {
        piece: name(piece),
        count: None,
        place,
        gap: None,
        name: None,
    }
}

pub fn name(text: &str) -> Name {
    Name {
        text: text.to_string(),
        span: Span::default(),
    }
}

/// The two ends of a wall: `from west 300`.
fn ends(side: Look) -> [Look; 2] {
    match side {
        Look::North | Look::South => [Look::West, Look::East],
        Look::East | Look::West => [Look::South, Look::North],
    }
}

fn middle(ring: &[Point2]) -> Point2 {
    let n = ring.len().max(1) as f64;
    let sum = ring.iter().fold((0.0, 0.0), |s, q| (s.0 + q.x, s.1 + q.y));
    Point2::new(sum.0 / n, sum.1 / n)
}

/// How far a place is from the edge of a ring.
fn off(ring: &[Point2], q: Point2) -> Mm {
    let each = ring.iter().zip(ring.iter().cycle().skip(1)).map(|(a, b)| {
        let (u, d) = (
            Point2::new(b.x - a.x, b.y - a.y),
            Point2::new(q.x - a.x, q.y - a.y),
        );
        let t = (dot(u, d) / dot(u, u).max(1.0)).clamp(0.0, 1.0);
        (d.x - t * u.x).hypotenuse(d.y - t * u.y)
    });
    each.fold(Mm::MAX, Mm::min)
}

fn dot(a: Point2, b: Point2) -> f64 {
    a.x * b.x + a.y * b.y
}

fn rect(f: &Frame, wider: Mm, y: (Mm, Mm)) -> Vec<Point2> {
    let w = f.width / 2.0 + wider;
    vec![f.at(-w, y.0), f.at(w, y.0), f.at(w, y.1), f.at(-w, y.1)]
}

/// Whether a room is open to one with a table for meals: no wall between the two.
fn meals(p: &Project, g: &Geometry, room: usize) -> bool {
    let ring = |i: usize| match g.items[i].solids.first().map(|s| &s.profile) {
        Some(bimowl_geom::Profile::Polygon { outer, .. }) => outer.as_slice(),
        _ => &[],
    };
    let edges = |r: &[Point2]| -> Vec<(Point2, Point2)> {
        let next = r.iter().cycle().skip(1);
        r.iter().copied().zip(next.copied()).collect()
    };
    let own = edges(ring(room));
    let level = &p.elements[room].level;
    p.elements.iter().enumerate().any(|(i, e)| {
        let ElementData::Space(s) = &e.data else {
            return false;
        };
        if i == room || e.level != *level {
            return false;
        }
        let set = |x: &bimowl_core::model::Element| match &x.data {
            ElementData::Piece(f) => {
                f.room == e.name
                    && p.types
                        .piece(&f.piece_type)
                        .is_some_and(|t| ["table", "round-table"].contains(&t.shape))
            }
            _ => false,
        };
        if s.usage != "dining" && !p.elements.iter().any(set) {
            return false;
        }
        edges(ring(i)).iter().any(|(a, b)| {
            own.iter().any(|(c, d)| {
                let (u, v) = (
                    Point2::new(b.x - a.x, b.y - a.y),
                    Point2::new(d.x - c.x, d.y - c.y),
                );
                let long = u.x.hypotenuse(u.y);
                if long < 1.0 || (u.x * v.y - u.y * v.x).abs() > 1.0 * long {
                    return false;
                }
                let on = |q: &Point2| dot(Point2::new(q.x - a.x, q.y - a.y), u) / long;
                let off = ((c.x - a.x) * u.y - (c.y - a.y) * u.x).abs() / long;
                let (s, e) = (on(c).min(on(d)).max(0.0), on(c).max(on(d)).min(long));
                off < 50.0 && e - s > 1000.0
            })
        })
    })
}

impl Room {
    pub fn new(p: &Project, g: &Geometry, room: usize) -> Room {
        let trial = Trial::heated(p, g, room);
        let ring = trial.clear();
        Room {
            name: p.elements[room].name.clone(),
            area: crate::area(&ring),
            home: match &p.elements[room].data {
                ElementData::Space(s) => {
                    bimowl_homes::home_of(&p.elements[room].name, &s.usage).is_some()
                }
                _ => false,
            },
            meals: meals(p, g, room),
            gaps: trial.gaps(),
            trial,
            ring,
            own: Vec::new(),
            looks: LOOKS,
            many: None,
        }
    }

    /// Looks for many whole layouts, and not for the best alone.
    pub fn want_many(&mut self) {
        self.many = Some(Vec::new());
        // a look at a large room takes longer, and it has more pieces to look at
        let large = (self.area / LARGE).max(1.0);
        self.looks = (f64::from(MANY.2) / (large * large)).max(f64::from(LOOKS)) as u32;
    }

    /// Those that make do with the least.
    pub fn found(&mut self) -> Vec<Vec<Line>> {
        let all = self.many.take().unwrap_or_default();
        let least = all.iter().map(|x| x.0).min();
        let good = all.into_iter().filter(|x| Some(x.0) == least);
        good.map(|x| x.1).collect()
    }

    /// A type of the sets, unless the model has one of that name.
    pub fn declare(&mut self, name: &str, shape: &str, size: [Mm; 3]) {
        if self.trial.piece_type(name).is_some() {
            return;
        }
        let Some(base) = PieceType::built_in(shape) else {
            return;
        };
        let [width, depth, height] = size;
        let t = PieceType {
            width,
            depth,
            height,
            ..base
        };
        self.trial.declare(name, t);
        self.own.push((name.to_string(), t));
    }

    /// Those of them that a layout needs.
    pub fn types_used(&self, lines: &[Line]) -> Vec<(String, PieceType)> {
        let used = |n: &str| lines.iter().flatten().any(|x| x.piece.text == n);
        self.own.iter().filter(|t| used(&t.0)).cloned().collect()
    }

    pub fn size(&self, piece: &str) -> [Mm; 2] {
        let t = self.trial.piece_type(piece);
        t.map_or([0.0; 2], |t| [t.width, t.depth])
    }

    /// Whether one still walks by a piece, along the wall or the stair across from it.
    pub fn passes(&self, s: &Stand) -> bool {
        self.trial.passes(&s.0)
    }

    /// The length of the wall to that side.
    pub fn length(&self, side: Look) -> Mm {
        furniture::wall(&self.ring, side).map_or(0.0, |w| w.2)
    }

    /// How far it is from the wall on that side to the one across.
    pub fn across(&self, side: Look) -> Mm {
        let at = |s: Look| furniture::wall(&self.ring, s).map(|w| dot(w.0, side.dir()));
        at(side).zip(at(opposite(side))).map_or(0.0, |(a, b)| a - b)
    }

    /// Whether one walks through that wall.
    pub fn has_door(&self, side: Look) -> bool {
        self.has(side, true)
    }

    /// The middles of the doors through which one comes in from outside; of a room that has none, of all its doors.
    pub fn entrances(&self) -> Vec<Point2> {
        let of = |out: bool| -> Vec<Point2> {
            let own = self.gaps.iter().filter(|g| g.way && (g.out || !out));
            own.map(|g| middle(&g.ring))
                .filter(|q| off(&self.ring, *q) < 600.0)
                .collect()
        };
        let first = of(true);
        if first.is_empty() { of(false) } else { first }
    }

    pub fn has_window(&self, side: Look) -> bool {
        self.has(side, false)
    }

    /// How high the lowest part of the wall to that side is under a slope; `None`: no slope there.
    pub fn low(&self, side: Look) -> Option<Mm> {
        let (mid, u, l) = furniture::wall(&self.ring, side)?;
        let part = |k: f64| {
            // 100 before the wall, near its ends and in the middle
            let (d, inn) = (l * k, Point2::new(-u.y * 100.0, u.x * 100.0));
            self.trial.over(Point2::new(
                mid.x + u.x * d + inn.x,
                mid.y + u.y * d + inn.y,
            ))
        };
        [-0.45, 0.0, 0.45]
            .into_iter()
            .filter_map(part)
            .reduce(Mm::min)
    }

    fn has(&self, side: Look, way: bool) -> bool {
        let Some((mid, u, l)) = furniture::wall(&self.ring, side) else {
            return false;
        };
        let f = Frame {
            back: mid,
            front: Point2::new(-u.y, u.x),
            width: l,
            depth: 0.0,
            left: false,
        };
        let strip = rect(&f, 0.0, (-150.0, 0.0));
        let mut ways = self.gaps.iter().filter(|g| g.way == way);
        ways.any(|g| overlap(&strip, &g.ring))
    }

    /// Whether there is a window in the wall behind a piece, and whether it covers it.
    pub fn window(&self, s: &Stand) -> (bool, bool) {
        let strip = rect(&s.0, 0.0, (-150.0, 0.0));
        let seen = self.gaps.iter().filter(|g| !g.way);
        let mut seen = seen.filter(|g| overlap(&strip, &g.ring)).peekable();
        let any = seen.peek().is_some();
        (any, any && seen.any(|g| g.bottom < s.1.height - 1.0))
    }

    /// The places of a piece along that wall, from its corners inwards `step` apart, and in the
    /// middle.
    pub fn along(&self, piece: &str, side: Look, first: Mm, step: Mm) -> Vec<PlacePat> {
        let most = (self.length(side) - self.size(piece)[0]) / 2.0;
        let mut out = vec![PlacePat::On(side, None)];
        let mut d = first;
        while d <= most {
            out.extend(ends(side).map(|e| PlacePat::On(side, Some((e, d)))));
            d += step;
        }
        out
    }

    /// The same from its western or southern end only, over the whole wall.
    pub fn row(side: Look, d: Mm) -> PlacePat {
        PlacePat::On(side, Some((ends(side)[0], d)))
    }

    fn put(&mut self, lines: &[&Line]) -> Option<Vec<Stand>> {
        let all = lines.iter().flat_map(|l| l.iter());
        let all: Vec<(String, Piece)> = PieceItem::all(&self.name, all);
        self.trial.put(&all)
    }

    /// Whether these lines alone do.
    pub fn sound(&mut self, lines: &[&Line]) -> bool {
        self.put(lines).is_some() && self.trial.sound(false) && self.trial.sound(true)
    }

    /// Whether no tall piece stands before a window; curtains and lamps on cords may.
    pub fn airy(&mut self, lines: &[&Line]) -> bool {
        let Some(all) = self.put(lines) else {
            return false;
        };
        let tall = |s: &&Stand| !s.1.flat() && s.1.height >= TALL;
        !all.iter().filter(tall).any(|s| self.window(s).1)
    }

    /// Whether these pieces are in the room and clear of the others, without a closer look.
    pub fn loose(&mut self, line: &Line, stand: &[Stand]) -> Option<Vec<Stand>> {
        let new = self.put(&[line])?;
        let ok = new.iter().all(|s| {
            let r = rect(&s.0, -5.0, (5.0, s.0.depth - 5.0));
            r.iter().all(|q| inside(*q, &self.ring))
                && !stand
                    .iter()
                    .any(|o| overlap(&r, &rect(&o.0, 0.0, (0.0, o.0.depth))))
        });
        ok.then_some(new)
    }

    /// What speaks against a place whatever it is: a tall piece before a window, a toilet
    /// against a wall or a basin.
    fn plain(&self, all: &[Stand], new: usize) -> Option<f64> {
        let mut cost = 0.0;
        for (k, s) in all.iter().enumerate() {
            if k >= new && s.1.shape != "rug" && self.window(s).1 {
                // a lowboard stays there too (W0574)
                if s.1.height >= TALL || s.1.shape == "lowboard" {
                    return None;
                }
                cost += 3.0;
            }
            // a side open to the next room has no wall for what stands with its back to one
            if k >= new && BACKED.contains(&s.1.shape) && !self.trial.backed(&s.0) {
                return None;
            }
            // nor does anything reach into a doorway, even one whose leaf opens the other way
            if k >= new && !s.1.flat() {
                let strip = rect(&s.0, -20.0, (-150.0, 0.0));
                let mut ways = self.gaps.iter().filter(|g| g.way);
                cost += if ways.any(|g| overlap(&strip, &g.ring)) {
                    4.0
                } else {
                    0.0
                };
            }
            if s.1.shape == "toilet" {
                let r = rect(&s.0, BESIDE, (5.0, s.0.depth));
                let hit = |o: &Stand| overlap(&r, &rect(&o.0, 0.0, (0.0, o.0.depth)));
                let others = all.iter().enumerate().filter(|o| o.0 != k);
                if r.iter().any(|q| !inside(*q, &self.ring)) || others.clone().any(|o| hit(o.1)) {
                    return None;
                }
            }
        }
        // nor does one sit at a table between the sofa and what it looks at
        let of = |w: &str| all.iter().position(|s| s.1.shape == w);
        if let (Some(a), Some(b)) = (of("sofa"), of("lowboard")) {
            let (sofa, low) = (&all[a].0, &all[b].0);
            let way = Point2::new(sofa.back.x - low.back.x, sofa.back.y - low.back.y);
            let long = dot(way, low.front) - sofa.depth;
            if faces(sofa, low) && long > low.depth {
                let r = rect(low, 0.0, (low.depth, long));
                let on = all.iter().enumerate().any(|(j, s)| {
                    j.max(a).max(b) >= new
                        && ["table", "chair"].contains(&s.1.shape)
                        && overlap(&r, &rect(&s.0, 0.0, (0.0, s.0.depth)))
                });
                cost += if on { 8.0 } else { 0.0 };
            }
        }
        // one eats or receives beside the rug of the sofa, not half on it
        let rugs = all.iter().enumerate().filter(|s| s.1.1.shape == "rug");
        for (k, rug) in rugs {
            let r = rect(&rug.0, -50.0, (50.0, rug.0.depth - 50.0));
            let on = all.iter().enumerate().any(|(j, s)| {
                j.max(k) >= new
                    && ["table", "chair", "desk"].contains(&s.1.shape)
                    && overlap(&r, &rect(&s.0, 0.0, (0.0, s.0.depth)))
            });
            cost += if on { 4.0 } else { 0.0 };
        }
        Some(cost)
    }

    /// The middle of the room, by the box around it.
    pub fn middle(&self) -> Point2 {
        let by = |f: fn(&Point2) -> Mm| {
            let each = self.ring.iter().map(f);
            let (a, b) = each.fold((Mm::MAX, Mm::MIN), |(a, b), v| (a.min(v), b.max(v)));
            (a + b) / 2.0
        };
        Point2::new(by(|q| q.x), by(|q| q.y))
    }

    /// All places of a form that could do, the best first. Those as good stay in their order.
    fn tries(&mut self, form: &Form, done: &[Line]) -> Vec<Try> {
        let done: Vec<&Line> = done.iter().collect();
        let mut out = Vec::new();
        for line in &form.places {
            let mut all = done.clone();
            all.push(line);
            let Some(stand) = self.put(&all) else {
                continue;
            };
            let count = |l: &Line| {
                l.iter()
                    .map(|x| x.count.unwrap_or(1) as usize)
                    .sum::<usize>()
            };
            let new = done.iter().map(|l| count(l)).sum::<usize>();
            let Some(cost) = self.plain(&stand, new) else {
                continue;
            };
            let Some(more) = (form.judge)(self, &stand[..new], &stand[new..]) else {
                continue;
            };
            if self.trial.sound(false) {
                out.push(Try {
                    line: line.clone(),
                    cost: cost + more,
                });
            }
        }
        out.sort_by(|a, b| a.cost.total_cmp(&b.cost));
        out
    }

    /// Places every group beside what is `done` if it can, else the most of them, big ones first.
    /// The lines are those of both.
    pub fn solve(&mut self, done: &[Line], groups: &[Group]) -> (Vec<Line>, Vec<String>) {
        let mut best = Best {
            worth: -1.0,
            lines: done.to_vec(),
            left: Vec::new(),
        };
        let whole = groups.iter().map(|g| g.weight).sum();
        self.next(
            groups,
            whole,
            0,
            &mut done.to_vec(),
            &mut Vec::new(),
            0.0,
            &mut best,
        );
        let gone = groups.iter().filter(|g| best.left.contains(&g.what));
        let why: Vec<(String, String)> = gone
            .map(|g| (g.what.clone(), self.why(g, &best.lines)))
            .collect();
        for w in &mut best.left {
            if let Some((_, y)) = why.iter().find(|x| x.0 == *w) {
                *w = format!("{w}: {y}");
            }
        }
        (best.lines, best.left)
    }

    /// Why a group has no place beside `lines`: what is in its way, or the room itself.
    fn why(&mut self, g: &Group, lines: &[Line]) -> String {
        let Some(form) = g.forms.last() else {
            return "nothing of it fits".into();
        };
        // where it would stand if the room were empty
        let alone: Vec<Line> = self.tries(form, &[]).into_iter().map(|t| t.line).collect();
        if alone.is_empty() {
            let slope = form
                .places
                .iter()
                .any(|l| self.put(&[l]).is_some() && self.trial.low());
            return match slope {
                true => "the slope is too low for it".into(),
                false => "no wall is long enough and free of doors and windows".into(),
            };
        }
        for k in (0..lines.len()).rev() {
            let rest: Vec<&Line> = (lines.iter().enumerate())
                .filter(|x| x.0 != k)
                .map(|x| x.1)
                .collect();
            let fits = alone.iter().take(TRIES[0]).any(|l| {
                let all: Vec<&Line> = rest.iter().copied().chain([l]).collect();
                self.put(&all).is_some() && self.trial.sound(false) && self.trial.sound(true)
            });
            if fits && let Some(x) = lines[k].first() {
                let name = &x.name.as_ref().unwrap_or(&x.piece).text;
                return format!("it fits without {name}");
            }
        }
        "the others leave no place or no way to it".into()
    }

    #[expect(clippy::too_many_arguments, reason = "one step of a recursion")]
    fn next(
        &mut self,
        groups: &[Group],
        whole: f64,
        k: usize,
        lines: &mut Vec<Line>,
        left: &mut Vec<String>,
        worth: f64,
        best: &mut Best,
    ) {
        let Some(g) = groups.get(k) else {
            if let Some(all) = &mut self.many {
                all.push((left.len(), lines.clone()));
                return;
            }
            if worth > best.worth + 1e-9 {
                *best = Best {
                    worth,
                    lines: lines.clone(),
                    left: left.clone(),
                };
            }
            return;
        };
        let to_come: f64 = groups[k + 1..].iter().map(|g| g.weight).sum();
        let mut tried = 0;
        let many = self.many.is_some();
        let (tries, on_wall) = match many {
            true => (MANY.0, MANY.1),
            false => (TRIES, 2),
        };
        for (n, f) in g.forms.iter().enumerate() {
            let own = g.weight * (1.0 - 0.15 * n as f64).max(0.2);
            if worth + own + to_come <= best.worth + 1e-9 {
                break;
            }
            // two on a wall are enough to see whether the rest fits
            let mut on: Vec<Option<Look>> = Vec::new();
            for t in self.tries(f, lines) {
                if tried == tries[k.min(tries.len() - 1)] {
                    break;
                }
                let side = match t.line[0].place {
                    PlacePat::On(s, _) | PlacePat::Along(s) => Some(s),
                    _ => None,
                };
                if on.iter().filter(|s| **s == side).count() == on_wall {
                    continue;
                }
                let mut all: Vec<&Line> = lines.iter().collect();
                all.push(&t.line);
                // many sets in one small room have more orders than one can wait for
                if self.looks == 0 {
                    return;
                }
                self.looks -= 1;
                if self.put(&all).is_none() || !self.trial.sound(true) {
                    continue;
                }
                on.push(side);
                tried += 1;
                lines.push(t.line);
                let more = f.less.is_some();
                left.extend(f.less.clone());
                self.next(groups, whole, k + 1, lines, left, worth + own, best);
                lines.pop();
                if more {
                    left.pop();
                }
                if best.worth >= whole - 1e-9 {
                    return;
                }
            }
        }
        if !many && worth + to_come > best.worth + 1e-9 {
            left.push(g.what.clone());
            self.next(groups, whole, k + 1, lines, left, worth, best);
            left.pop();
        }
    }
}

struct Best {
    worth: f64,
    lines: Vec<Line>,
    left: Vec<String>,
}

pub fn opposite(side: Look) -> Look {
    match side {
        Look::North => Look::South,
        Look::South => Look::North,
        Look::East => Look::West,
        Look::West => Look::East,
    }
}

/// Whether two look at each other.
pub fn faces(a: &Frame, b: &Frame) -> bool {
    dot(a.front, b.front) < -0.9
}

/// A piece that looks the other way.
pub fn opposed(a: &Frame) -> Frame {
    Frame {
        front: Point2::new(-a.front.x, -a.front.y),
        ..*a
    }
}

/// How far `q` is before `a`, from the wall at its back.
pub fn before(a: &Frame, q: Point2) -> Mm {
    dot(Point2::new(q.x - a.back.x, q.y - a.back.y), a.front)
}

/// The angle (cosine) under which who looks along `-a.front` from the front of `a` sees `q`: the other way
/// round for who stands across from it.
pub fn across(a: &Frame, q: Point2) -> f64 {
    let seat = Point2::new(
        a.back.x + a.front.x * a.depth,
        a.back.y + a.front.y * a.depth,
    );
    let d = Point2::new(q.x - seat.x, q.y - seat.y);
    -dot(d, a.front) / d.x.hypotenuse(d.y).max(1.0)
}

/// Whether `x` stands on the way from a door at `q` to those who stand across from `a`.
pub fn between(a: &Frame, q: Point2, x: &Frame) -> bool {
    let body = rect(x, 300.0, (-300.0, x.depth + 300.0));
    let to = a.at(0.0, -600.0);
    (0..=40).any(|k| {
        let t = f64::from(k) / 40.0;
        inside(
            Point2::new(q.x + (to.x - q.x) * t, q.y + (to.y - q.y) * t),
            &body,
        )
    })
}

/// How far the middle of `b` is from the line on which `a` looks.
pub fn beside_line(a: &Frame, b: &Frame) -> Mm {
    let d = Point2::new(b.back.x - a.back.x, b.back.y - a.back.y);
    dot(d, a.right()).abs()
}

/// The wall a room's piece has its back to.
pub fn side_of(f: &Frame) -> Look {
    let far = |s: &Look| -dot(s.dir(), f.front);
    let each = Look::ALL.into_iter();
    each.max_by(|a, b| far(a).total_cmp(&far(b)))
        .unwrap_or(Look::South)
}

/// How far the middle of a piece is from the middle of its wall.
pub fn off_middle(r: &Room, f: &Frame) -> Mm {
    let wall = furniture::wall(&r.ring, side_of(f));
    wall.map_or(0.0, |(mid, u, _)| {
        dot(Point2::new(f.back.x - mid.x, f.back.y - mid.y), u).abs()
    })
}

pub fn far(a: Point2, b: Point2) -> Mm {
    (a.x - b.x).hypotenuse(a.y - b.y)
}
