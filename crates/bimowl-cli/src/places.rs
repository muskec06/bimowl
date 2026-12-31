// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A place for a new shaft: for drains, where no layout of a wet room is enough (`search`), or for the
//! air of rooms without a window (`air`). Along the walls of the rooms, on either side of them, clear of all that stands on the levels it goes through. Each place is tried
//! as the lines that would be written, so that what is told is what the model then says.

use crate::shafts::{Best, best};
use bimowl_core::diag::Severity;
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project};
use bimowl_core::resolve::{self, FsLoader, Loader};
use bimowl_geom::{Geometry, Profile};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

/// The side of a shaft for drains: a pipe of 110 with its sockets, and room for a hand.
const SIDE: Mm = 300.0;
/// From one place along a wall to the next.
const STEP: Mm = 150.0;
/// Room for its casing, and between two shafts.
const CASED: Mm = 110.0;
const BETWEEN: Mm = 100.0;
/// What stays free before a door and before a window, and beside both.
const DOOR: Mm = 900.0;
const WINDOW: Mm = 400.0;
const BESIDE: Mm = 50.0;
/// The farthest two faces of one wall are apart.
const WALL: Mm = 450.0;
/// Layouts tried at every place, and those tried at the best of them.
const FEW: usize = 8;
const MANY: usize = 48;
/// The walls of a casing are named for them.
const SIDES: [&str; 4] = ["west", "south", "east", "north"];
/// So many places are looked at closely, and so many told.
const CLOSE: usize = 12;
const TOLD: usize = 3;
/// Places tried for a shaft for air, the nearest to all rooms.
const NEAR: usize = 64;

/// Lines that go and lines that come (after a line, from 1), by file.
#[derive(Debug, Clone, Default)]
pub struct Edit(BTreeMap<String, Lines>);

type Lines = (BTreeSet<usize>, BTreeMap<usize, Vec<String>>);

/// Where each element is written: file, line, column.
type Origins = Vec<(String, u32, u32)>;

impl Edit {
    pub fn remove(&mut self, file: &str, line: usize) {
        self.0.entry(file.into()).or_default().0.insert(line);
    }

    pub fn add(&mut self, file: &str, after: usize, lines: Vec<String>) {
        let at = &mut self.0.entry(file.into()).or_default().1;
        at.entry(after).or_default().extend(lines);
    }

    /// The files as they are then.
    pub fn texts(&self) -> Option<BTreeMap<String, String>> {
        let all = self.0.iter().map(|(file, (gone, at))| {
            let old = std::fs::read_to_string(file).ok()?;
            Some((file.clone(), crate::furnish::with(&old, at, gone)))
        });
        all.collect()
    }
}

/// Files that would be written, before those on the disk.
struct Over<'a>(&'a BTreeMap<String, String>);

impl Loader for Over<'_> {
    fn read(&self, path: &str) -> Result<String, String> {
        self.0
            .get(path)
            .map_or_else(|| FsLoader.read(path), |t| Ok(t.clone()))
    }

    fn bytes(&self, path: &str) -> Result<Vec<u8>, String> {
        FsLoader.bytes(path)
    }
}

pub struct Ask<'a> {
    pub path: &'a str,
    pub p: &'a Project,
    pub g: &'a Geometry,
    pub origins: &'a [(String, u32, u32)],
    pub rooms: &'a [usize],
    pub with: &'a [&'a str],
    /// Takes out what stands in the rooms.
    pub bare: &'a Edit,
}

/// A shaft that does, with the layout that goes with it.
pub struct Found {
    pub line: String,
    pub best: Best,
    /// The pieces of the room stay as they are.
    pub keeps: bool,
    /// Whether it stands free in a room, away from every wall.
    pub alone: bool,
    /// m² it takes, with its casing, of each room it goes through.
    pub takes: Vec<(String, f64)>,
}

/// A rectangle along the axes: west, south, east, north.
type Rect = [Mm; 4];

fn meets(a: &Rect, b: &Rect) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

fn wider(r: &Rect, dx: Mm, dy: Mm) -> Rect {
    [r[0] - dx, r[1] - dy, r[2] + dx, r[3] + dy]
}

fn around(ring: &[Point2]) -> Rect {
    let all = [Mm::MAX, Mm::MAX, Mm::MIN, Mm::MIN];
    ring.iter().fold(all, |r, q| {
        [r[0].min(q.x), r[1].min(q.y), r[2].max(q.x), r[3].max(q.y)]
    })
}

fn inside(ring: &[Point2], x: Mm, y: Mm) -> bool {
    bimowl_geom::poly::inside(Point2::new(x, y), ring)
}

fn middle(r: &Rect) -> (Mm, Mm) {
    ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0)
}

/// A wall of a room, seen from it: whether it runs along x, where its face is, from where to where,
/// and whether the room lies on the side of greater numbers.
struct Face {
    along_x: bool,
    at: Mm,
    from: Mm,
    to: Mm,
    up: bool,
}

fn faces(ring: &[Point2], side: Mm) -> Vec<Face> {
    let all = ring.iter().enumerate().filter_map(|(k, a)| {
        let b = ring[(k + 1) % ring.len()];
        let (dx, dy) = ((a.x - b.x).abs(), (a.y - b.y).abs());
        let along_x = dy < 1.0;
        if dx.max(dy) < side || !(along_x || dx < 1.0) {
            return None;
        }
        let (mx, my) = ((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
        let (at, from, to, up) = match along_x {
            true => (a.y, a.x.min(b.x), a.x.max(b.x), inside(ring, mx, my + 5.0)),
            false => (a.x, a.y.min(b.y), a.y.max(b.y), inside(ring, mx + 5.0, my)),
        };
        Some(Face {
            along_x,
            at,
            from,
            to,
            up,
        })
    });
    all.collect()
}

/// Places by the walls of the room, and behind them in the rooms next to it.
fn along(p: &Project, g: &Geometry, room: usize, side: Mm) -> Vec<Rect> {
    let clear = |i: usize| bimowl_geom::furniture::clear(p, &g.items, &g.items[i]);
    let own = faces(&clear(room), side);
    let level = &p.elements[room].level;
    let shafts = p.shafts.iter().filter(|s| s.levels.contains(level));
    let shafts: Vec<Rect> = shafts.map(|s| around(&s.outline(p))).collect();
    let mut out: Vec<Rect> = Vec::new();
    let mut slide = |f: &Face, ring: &[Point2], from: Mm, to: Mm| {
        if to - from < side {
            return;
        }
        let n = ((to - from - side) / STEP).floor() as usize;
        let steps = (0..=n).map(|k| from + STEP * k as f64);
        // and close by another shaft
        let by = shafts.iter().flat_map(|r| {
            let (a, b) = if f.along_x {
                (r[0], r[2])
            } else {
                (r[1], r[3])
            };
            [a - BETWEEN - side, b + BETWEEN]
        });
        let by = by.filter(|s| *s >= from && *s <= to - side);
        for s in steps.chain([to - side]).chain(by) {
            let near = if f.up { f.at } else { f.at - side };
            let r = match f.along_x {
                true => [s, near, s + side, near + side],
                false => [near, s, near + side, s + side],
            };
            let t = wider(&r, -2.0, -2.0);
            let holds = [(t[0], t[1]), (t[2], t[1]), (t[2], t[3]), (t[0], t[3])];
            if holds.iter().all(|q| inside(ring, q.0, q.1)) {
                out.push(r);
            }
        }
    };
    let ring = clear(room);
    for f in &own {
        slide(f, &ring, f.from, f.to);
    }
    for (i, e) in p.numbered_on(&p.elements[room].level) {
        if i == room || e.kind() != Kind::Space {
            continue;
        }
        let ring = clear(i);
        for f in faces(&ring, side) {
            for o in &own {
                let back = o.along_x == f.along_x && o.up != f.up && (o.at - f.at).abs() <= WALL;
                if back {
                    slide(&f, &ring, f.from.max(o.from), f.to.min(o.to));
                }
            }
        }
    }
    out
}

/// What a shaft cannot stand in, by level, with whether its casing may not either.
fn taken(p: &Project, g: &Geometry, rooms: &[usize]) -> BTreeMap<String, Vec<(Rect, bool)>> {
    let goes: Vec<usize> = rooms.iter().flat_map(|r| p.pieces_in(*r)).collect();
    let mut out: BTreeMap<String, Vec<(Rect, bool)>> = BTreeMap::new();
    for (i, e) in p.elements.iter().enumerate() {
        let flat = |t: &str| p.types.piece(t).is_some_and(|t| t.flat());
        let kind = e.kind();
        let skip = match kind {
            Kind::Slab | Kind::Space | Kind::Footing | Kind::Drain => true,
            Kind::Piece => goes.contains(&i) || flat(e.type_name().unwrap_or_default()),
            _ => false,
        };
        if skip {
            continue;
        }
        for s in &g.items[i].solids {
            let Profile::Polygon { outer, .. } = &s.profile else {
                continue;
            };
            let r = around(outer);
            let free = match kind {
                Kind::Door => Some(DOOR),
                Kind::Window | Kind::Opening => Some(WINDOW),
                _ => None,
            };
            let r = match free {
                Some(f) if r[2] - r[0] >= r[3] - r[1] => wider(&r, BESIDE, f),
                Some(f) => wider(&r, f, BESIDE),
                None if kind == Kind::Wall => wider(&r, -5.0, -5.0),
                None => r,
            };
            let casing = kind != Kind::Wall;
            out.entry(e.level.clone()).or_default().push((r, casing));
        }
    }
    for s in &p.shafts {
        let r = around(&s.outline(p));
        let r = wider(&r, BETWEEN - 5.0, BETWEEN - 5.0);
        for l in &s.levels {
            out.entry(l.clone()).or_default().push((r, false));
        }
    }
    out
}

/// The levels a shaft at that place goes through, from the lowest room to the highest; one for air from
/// the level of its room, and out over the roof. `None` where something is in its way.
fn levels(
    p: &Project,
    g: &Geometry,
    room: usize,
    r: &Rect,
    taken: &BTreeMap<String, Vec<(Rect, bool)>>,
    air: bool,
) -> Option<(usize, usize)> {
    let (x, y) = middle(r);
    let mut up: Vec<usize> = (0..p.levels.len()).collect();
    up.sort_by(|a, b| p.levels[*a].elevation.total_cmp(&p.levels[*b].elevation));
    let roomy = |l: &usize| {
        let mut on = p.numbered_on(&p.levels[*l].name);
        on.any(|(i, e)| {
            let mut all = g.items[i].solids.iter();
            e.kind() == Kind::Space
                && all.any(
                    |s| matches!(&s.profile, Profile::Polygon { outer, .. } if inside(outer, x, y)),
                )
        })
    };
    let own = (up.iter()).position(|l| p.levels[*l].name == p.elements[room].level)?;
    let down = (0..=own).rev().take_while(|k| roomy(&up[*k])).last()?;
    let first = if air { own } else { down };
    let mut last = (own..up.len()).take_while(|k| roomy(&up[*k])).last()?;
    // something lower that it would end over
    if !air && (0..first).any(|k| roomy(&up[k])) {
        return None;
    }
    let free = |k: usize| {
        let all = taken.get(&p.levels[up[k]].name);
        !all.into_iter().flatten().any(|(t, casing)| {
            let by = if *casing { CASED } else { 0.0 };
            meets(t, &wider(r, by, by))
        })
    };
    if !(first..=last).all(free) {
        return None;
    }
    // the slab over the last rooms is one it goes through, where there is one yet
    if last == first || (air && last + 1 < up.len()) {
        last += 1;
    }
    Some((up[first], *up.get(last)?))
}

/// Names that a place can be counted from: the corners of the region of the room, or the crossings
/// of the axes.
fn names(p: &Project, origins: &[(String, u32, u32)], room: usize) -> Vec<String> {
    let (file, line, _) = &origins[room];
    let text = std::fs::read_to_string(file).unwrap_or_default();
    let line = text.lines().nth(*line as usize - 1).unwrap_or("");
    let mut words = line.split_whitespace().skip_while(|w| *w != "within");
    let (region, next) = (words.nth(1), words.next());
    if let Some(r) = region.filter(|r| next != Some("..") && !r.contains(['.', '/', '+'])) {
        return ["sw", "se", "ne", "nw"].map(|c| format!("{r}.{c}")).into();
    }
    let grid = &p.grid;
    let all = (grid.x.iter()).flat_map(|x| grid.y.iter().map(move |y| (x, y)));
    all.map(|(x, y)| format!("{}/{}", x.name, y.name)).collect()
}

struct Tried {
    line: String,
    rect: Rect,
    best: Best,
    keeps: bool,
    /// Levels where no wall stands beside it, and sides that need a casing on all of them.
    alone: usize,
    open: usize,
}

/// Loads the model as it would be.
pub fn load(path: &str, e: &Edit) -> Option<(Project, Origins)> {
    let texts = e.texts()?;
    let l = resolve::load_with(
        &crate::load::entry(path),
        &Over(&texts),
        &crate::load::given(),
    );
    let bad = l.diags.iter().any(|d| d.severity == Severity::Error);
    l.project.filter(|_| !bad).map(|p| (p, l.origins))
}

/// The same rooms in the changed model.
fn same(a: &Ask, q: &Project) -> Option<Vec<usize>> {
    let of = |r: &usize| {
        let e = &a.p.elements[*r];
        let is = |x: &bimowl_core::model::Element| {
            x.level == e.level && x.name == e.name && x.kind() == Kind::Space
        };
        q.elements.iter().position(is)
    };
    a.rooms.iter().map(of).collect()
}

fn attempt(a: &Ask, e: &Edit, most: usize, name: &str) -> Option<(Best, usize, usize)> {
    let (q, _) = load(a.path, e)?;
    let rooms = same(a, &q)?;
    let b = best(&q, &bimowl_geom::build(&q), &rooms, a.with, most)?;
    let (alone, open) = stands(&q, name)?;
    Some((b, alone, open))
}

/// The same with the pieces of the rooms where they stand, if that is enough.
fn kept(a: &Ask, e: &Edit, name: &str) -> Option<(Best, usize, usize)> {
    let (q, _) = load(a.path, e)?;
    let b = crate::shafts::stands(&q, &bimowl_geom::build(&q));
    let (alone, open) = stands(&q, name)?;
    b.enough().then_some((b, alone, open))
}

/// `f` of each, on as many threads as there are, in the order of `all`.
pub fn each<'a, T: Sync, R: Send>(all: &'a [T], f: impl Fn(&'a T) -> R + Sync) -> Vec<R> {
    let n = std::thread::available_parallelism().map_or(1, |n| n.get());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut out: Vec<(usize, R)> = std::thread::scope(|s| {
        let work = || {
            let mut own = Vec::new();
            loop {
                let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                match all.get(k) {
                    Some(x) => own.push((k, f(x))),
                    None => return own,
                }
            }
        };
        let hands: Vec<_> = (0..n).map(|_| s.spawn(work)).collect();
        let done = hands.into_iter().filter_map(|h| h.join().ok());
        done.flatten().collect()
    });
    out.sort_by_key(|x| x.0);
    out.into_iter().map(|x| x.1).collect()
}

fn better(a: &Tried, b: &Tried) -> Ordering {
    // one that stands free in a room is a column nobody asked for
    let key = |t: &Tried| (!t.best.enough(), t.alone, !t.keeps, t.open);
    let by = a.best.worth.partial_cmp(&b.best.worth);
    key(a).cmp(&key(b)).then(by.unwrap_or(Ordering::Equal))
}

/// How often each warning is given.
fn counted(p: &Project, g: &Geometry, o: &[(String, u32, u32)]) -> BTreeMap<&'static str, usize> {
    let mut out = BTreeMap::new();
    for d in crate::lints(p, g, o) {
        if d.severity == Severity::Warning {
            *out.entry(d.code).or_default() += 1;
        }
    }
    out
}

/// A shaft that is looked for.
#[derive(Clone, Copy)]
struct Wanted<'a> {
    path: &'a str,
    p: &'a Project,
    origins: &'a [(String, u32, u32)],
    /// The room whose line it is counted from and written before.
    room: usize,
    side: Mm,
    medium: &'a str,
    bare: &'a Edit,
}

impl Wanted<'_> {
    /// Its name: that of the first for this medium, with the next free number.
    fn name(&self) -> String {
        let p = self.p;
        let of = |s: &&bimowl_core::model::Shaft| s.media.iter().any(|m| m == self.medium);
        let usual = if self.medium == bimowl_air::AIR {
            "vent"
        } else {
            "soil"
        };
        let first = p.shafts.iter().find(of);
        let stem = first.map_or(usual, |s| s.name.as_str());
        let known = |n: &str| p.shafts.iter().any(|s| s.name == n);
        if !known(stem) {
            return stem.to_string();
        }
        let mut next = (2..).map(|k| format!("{stem}-{k}"));
        next.find(|n| !known(n)).unwrap_or_default()
    }

    /// The model with that line in it.
    fn put(&self, line: &str) -> Edit {
        let mut e = self.bare.clone();
        let (file, n, _) = &self.origins[self.room];
        let text = std::fs::read_to_string(file).unwrap_or_default();
        e.add(file, top(&text, *n as usize), vec![line.to_string()]);
        e
    }

    /// Those places as lines.
    fn lines(&self, name: &str, free: &[(Rect, (usize, usize))]) -> Vec<(Rect, String)> {
        let p = self.p;
        let cased = match p.types.wall.is_empty() {
            true => String::new(),
            false => format!(" cased {}", bimowl_lint::thinnest(p)),
        };
        let written = |from: &str, d: [i64; 4], l: (usize, usize), cased: &str| {
            let [w, s, e, n] = d;
            let (a, b) = (&p.levels[l.0].name, &p.levels[l.1].name);
            let medium = self.medium;
            format!(
                "shaft {name} within {from}+({w},{s}) .. {from}+({e},{n}) levels {a}..{b} for {medium}{cased}"
            )
        };
        let Some(any) = free.first().map(|f| f.1) else {
            return Vec::new();
        };
        // where those names are, as the model has it
        let side = self.side as i64;
        let froms = names(p, self.origins, self.room);
        let froms = froms.into_iter().filter_map(|n| {
            let line = written(&n, [0, 0, side, side], any, "");
            let (q, _) = load(self.path, &self.put(&line))?;
            let s = q.shafts.iter().find(|s| s.name == name)?;
            let r = around(&s.outline(&q));
            let straight =
                (r[2] - r[0] - self.side).abs() < 1.0 && (r[3] - r[1] - self.side).abs() < 1.0;
            straight.then_some((n, r[0], r[1]))
        });
        let froms: Vec<(String, Mm, Mm)> = froms.collect();
        let places = free.iter().filter_map(|(r, l)| {
            let (x, y) = middle(r);
            let far = |f: &&(String, Mm, Mm)| (f.1 - x).abs() + (f.2 - y).abs();
            let f = froms.iter().min_by(|a, b| far(a).total_cmp(&far(b)))?;
            // in whole centimetres
            let tens = |v: Mm| (v / 10.0).round() as i64 * 10;
            let (w, s) = (tens(r[0] - f.1), tens(r[1] - f.2));
            let d = [w, s, w + side, s + side];
            Some((*r, written(&f.0, d, *l, &cased)))
        });
        places.collect()
    }
}

/// Levels of a shaft where no wall stands beside it, and sides that need a casing on all of them.
fn stands(q: &Project, name: &str) -> Option<(usize, usize)> {
    let shaft = q.shafts.iter().find(|s| s.name == name)?;
    let own = SIDES.map(|s| format!("{name}.{s}"));
    let open = |l: &String| q.elements_on(l).filter(|e| own.contains(&e.name)).count();
    let open: Vec<usize> = shaft.levels.iter().map(open).collect();
    let alone = open.iter().filter(|n| **n == SIDES.len()).count();
    Some((alone, open.iter().sum()))
}

/// Whether a warning is given more often than before.
fn worse(now: &BTreeMap<&'static str, usize>, before: &BTreeMap<&'static str, usize>) -> bool {
    let more = |(c, n): (&&str, &usize)| *n > before.get(*c).copied().unwrap_or(0);
    now.iter().any(more)
}

/// The best few shafts that let ceilings hide the waste of the room, and how many places were tried.
pub fn search(a: &Ask) -> (Vec<Found>, usize) {
    let Some(room) = a.rooms.first().copied() else {
        return (Vec::new(), 0);
    };
    let p = a.p;
    let want = Wanted {
        path: a.path,
        p,
        origins: a.origins,
        room,
        side: SIDE,
        medium: "drain",
        bare: a.bare,
    };
    let clear = taken(p, a.g, a.rooms);
    // where the pieces of the room stand in the way too
    let (nothing, full) = (Edit::default(), taken(p, a.g, &[]));
    let stay = Wanted {
        bare: &nothing,
        ..want
    };
    let mut free: Vec<(Rect, (usize, usize))> = Vec::new();
    for r in along(p, a.g, room, SIDE) {
        if let Some(l) = levels(p, a.g, room, &r, &clear, false)
            && !free.iter().any(|f| f.0 == r)
        {
            free.push((r, l));
        }
    }
    let name = want.name();
    let places = want.lines(&name, &free);
    let tried = each(&places, |(rect, line)| {
        let beside = levels(p, a.g, room, rect, &full, false).is_some();
        let now = beside.then(|| kept(a, &stay.put(line), &name)).flatten();
        let keeps = now.is_some();
        let (best, alone, open) = now.or_else(|| attempt(a, &want.put(line), FEW, &name))?;
        Some(Tried {
            line: line.clone(),
            rect: *rect,
            best,
            keeps,
            alone,
            open,
        })
    });
    let mut tried: Vec<Tried> = tried.into_iter().flatten().collect();
    tried.sort_by(better);
    // those that differ
    let mut close: Vec<Tried> = Vec::new();
    for t in tried {
        let apart = |o: &Tried| {
            let ((ax, ay), (bx, by)) = (middle(&o.rect), middle(&t.rect));
            (ax - bx).abs() + (ay - by).abs() > SIDE
        };
        if close.len() < CLOSE && close.iter().all(apart) {
            close.push(t);
        }
    }
    let before = counted(p, a.g, a.origins);
    let seen = each(&close, |t| {
        let mut e = if t.keeps { &stay } else { &want }.put(&t.line);
        let (best, alone, open) = match t.keeps {
            true => kept(a, &e, &name)?,
            false => attempt(a, &e, MANY, &name)?,
        };
        if !best.enough() {
            return None;
        }
        // with its layout, as it would be written
        if !t.keeps {
            crate::shafts::lines(&mut e, p, a.origins, room, &best.layout)?;
        }
        let (q, origins) = load(a.path, &e)?;
        let g = bimowl_geom::build(&q);
        let now = counted(&q, &g, &origins);
        if worse(&now, &before) {
            return None;
        }
        let t = Tried {
            line: t.line.clone(),
            rect: t.rect,
            best,
            keeps: t.keeps,
            alone,
            open,
        };
        let takes = takes(&q, &g, &name, &t.rect, SIDE);
        Some((t, takes))
    });
    let mut seen: Vec<(Tried, Vec<(String, f64)>)> = seen.into_iter().flatten().collect();
    seen.sort_by(|a, b| better(&a.0, &b.0));
    seen.truncate(TOLD);
    let found = seen.into_iter().map(|(t, takes)| Found {
        line: t.line,
        best: t.best,
        keeps: t.keeps,
        alone: t.alone > 0,
        takes,
    });
    (found.collect(), places.len())
}

/// A shaft for the air of rooms that have none.
pub struct Vent {
    pub line: String,
    /// Rooms that still have no air.
    pub left: usize,
    /// The longest way a room's air goes to it, and the deepest drop its ducts need.
    pub far: Mm,
    pub drop: Mm,
    pub alone: bool,
    pub takes: Vec<(String, f64)>,
    /// The model as it is with it.
    pub edit: Edit,
}

/// What a shaft for air comes to; the smaller the better, the first counting most: rooms left without
/// air or a way, rooms too low for its ducts, levels where it stands free and those where it stands in a
/// room that needs none, whether it is away from other shafts, sides to be cased, the drops and the way.
type Airs = (usize, usize, usize, usize, bool, usize, [Mm; 2]);

fn airs(q: &Project, g: &Geometry, name: &str) -> Option<(Airs, Mm, Mm, usize)> {
    let rooms = bimowl_air::rooms(q, g);
    let stale = rooms.iter().filter(|r| r.stale()).count();
    let ways = bimowl_air::ways(q, g);
    let own = |f: &&bimowl_air::Floor| q.shafts[f.shaft].name == name;
    let from = || ways.floors.iter().filter(own).flat_map(|f| &f.from);
    let lost = from().filter(|x| x.1.is_none()).count();
    // straight to it where no rule says how much air, and so no duct is found
    let to = rooms.iter().filter(|r| !r.aired() && r.duct.is_none());
    let to = to.filter_map(bimowl_air::Room::riser);
    let to = to.filter(|x| q.shafts[x.0].name == name).map(|x| x.1);
    let far = from().filter_map(|x| x.1).chain(to).fold(0.0, Mm::max);
    let over = bimowl_ceilings::over(q, g);
    let low = over.iter().filter(|o| o.low() && o.strip.is_none()).count();
    let deep = ways.floors.iter().filter(own);
    let deep = deep.flat_map(|f| bimowl_air::passed(q, g, &ways, f));
    let deep = deep.map(|x| x.needs).fold(0.0, Mm::max);
    let all: Mm = over.iter().map(|o| o.needs).sum();
    let (alone, open) = stands(q, name)?;
    let rect = |s: &bimowl_core::model::Shaft| around(&s.outline(q));
    let own = rect(q.shafts.iter().find(|s| s.name == name)?);
    let (x, y) = middle(&own);
    let through = q.shafts.iter().find(|s| s.name == name)?;
    let foreign = q.elements.iter().enumerate().filter(|(i, e)| {
        let needs = rooms.iter().any(|r| r.room == *i && !r.aired());
        let mut all = g.items[*i].solids.iter();
        e.kind() == Kind::Space
            && !needs
            && through.levels.contains(&e.level)
            && all.any(
                |s| matches!(&s.profile, Profile::Polygon { outer, .. } if inside(outer, x, y)),
            )
    });
    let foreign = foreign.count();
    let near = wider(&own, BETWEEN + 20.0, BETWEEN + 20.0);
    let others = q.shafts.iter().filter(|s| s.name != name);
    let beside = others.into_iter().any(|s| meets(&near, &rect(s)));
    let worth = (stale + lost, low, alone, foreign, !beside, open, [all, far]);
    Some((worth, far, deep, stale))
}

/// The best few places of a shaft for the air of all rooms that have none, how many rooms these are, and
/// how many places were tried.
pub fn air(
    path: &str,
    p: &Project,
    g: &Geometry,
    origins: &[(String, u32, u32)],
) -> (Vec<Vent>, usize, usize) {
    let rooms = bimowl_air::rooms(p, g);
    let stale: Vec<&bimowl_air::Room> = rooms.iter().filter(|r| r.stale()).collect();
    let z = |r: usize| p.level(&p.elements[r].level).map_or(0.0, |l| l.elevation);
    let lowest = stale.iter().map(|r| r.room);
    let Some(room) = lowest.min_by(|a, b| z(*a).total_cmp(&z(*b)).then(a.cmp(b))) else {
        return (Vec::new(), 0, 0);
    };
    // all of it goes up at the top
    let flow: f64 = stale.iter().filter_map(|r| r.extract).sum();
    let ways = bimowl_air::ways(p, g);
    let duct = ways.size(flow).unwrap_or(bimowl_air::ROUND[11]);
    let side = (((duct + 100.0) / 50.0).ceil() * 50.0).max(SIDE);
    let bare = Edit::default();
    let want = Wanted {
        path,
        p,
        origins,
        room,
        side,
        medium: bimowl_air::AIR,
        bare: &bare,
    };
    let taken = taken(p, g, &[]);
    let mut free: Vec<(Rect, (usize, usize))> = Vec::new();
    for r in stale.iter().flat_map(|r| along(p, g, r.room, side)) {
        if !free.iter().any(|f| f.0 == r)
            && let Some(l) = levels(p, g, room, &r, &taken, true)
        {
            free.push((r, l));
        }
    }
    let centres: Vec<(Mm, Mm)> = (stale.iter())
        .filter_map(|r| match &g.items[r.room].solids.first()?.profile {
            Profile::Polygon { outer, .. } => Some(middle(&around(outer))),
            _ => None,
        })
        .collect();
    let far = |r: &Rect| -> Mm {
        let (x, y) = middle(r);
        let all = centres.iter().map(|c| (c.0 - x).abs() + (c.1 - y).abs());
        all.sum()
    };
    free.sort_by(|a, b| far(&a.0).total_cmp(&far(&b.0)));
    free.truncate(NEAR);
    let name = want.name();
    let places = want.lines(&name, &free);
    let mut tried: Vec<(Airs, usize)> = each(&places, |(_, line)| {
        let (q, _) = load(path, &want.put(line))?;
        Some(airs(&q, &bimowl_geom::build(&q), &name)?.0)
    })
    .into_iter()
    .enumerate()
    .filter_map(|(i, w)| Some((w?, i)))
    .filter(|x| x.0.0 < stale.len())
    .collect();
    tried.sort_by(|a, b| {
        let by = a.0.partial_cmp(&b.0).unwrap_or(Ordering::Equal);
        by.then(a.1.cmp(&b.1))
    });
    let mut close: Vec<usize> = Vec::new();
    for (_, i) in &tried {
        let (x, y) = middle(&places[*i].0);
        let apart = |o: &usize| {
            let (a, b) = middle(&places[*o].0);
            (a - x).abs() + (b - y).abs() > side
        };
        if close.len() < CLOSE && close.iter().all(apart) {
            close.push(*i);
        }
    }
    let before = counted(p, g, origins);
    let seen = each(&close, |i| {
        let (rect, line) = &places[*i];
        let edit = want.put(line);
        let (q, origins) = load(path, &edit)?;
        let g = bimowl_geom::build(&q);
        if worse(&counted(&q, &g, &origins), &before) {
            return None;
        }
        let (worth, far, drop, left) = airs(&q, &g, &name)?;
        Some(Vent {
            line: line.clone(),
            left,
            far,
            drop,
            alone: worth.2 > 0,
            takes: takes(&q, &g, &name, rect, side),
            edit,
        })
    });
    let mut found: Vec<Vent> = seen.into_iter().flatten().collect();
    found.truncate(TOLD);
    (found, stale.len(), places.len())
}

/// What the shaft with its casing takes of each room.
fn takes(q: &Project, g: &Geometry, name: &str, r: &Rect, side: Mm) -> Vec<(String, f64)> {
    let (x, y) = middle(r);
    let Some(s) = q.shafts.iter().find(|s| s.name == name) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for l in &s.levels {
        let thick = |to: &str| {
            let id = format!("{name}.{to}");
            let mut on = q.elements_on(l);
            let w = on.find(|e| e.name == id).map(|e| match &e.data {
                ElementData::Wall(w) => q.types.wall.get(&w.wall_type).map_or(0.0, |t| t.thickness),
                _ => 0.0,
            });
            w.unwrap_or(0.0)
        };
        let m2 =
            (side + thick("west") + thick("east")) * (side + thick("south") + thick("north")) / 1e6;
        let of = |i: usize| {
            let mut all = g.items[i].solids.iter();
            all.any(|s| matches!(&s.profile, Profile::Polygon { outer, .. } if inside(outer, x, y)))
        };
        let mut on = q.numbered_on(l);
        if let Some((_, e)) = on.find(|(i, e)| e.kind() == Kind::Space && of(*i)) {
            out.push((e.id().to_string(), m2));
        }
    }
    out
}

/// After which line a shaft goes: the last of them, the last region, or before the block of line `n`.
pub fn top(text: &str, n: usize) -> usize {
    let lines: Vec<&str> = text.lines().collect();
    let last = |w: &str| lines.iter().rposition(|l| l.starts_with(w)).map(|i| i + 1);
    let block = || {
        let up = lines[..n.min(lines.len())].iter().rev();
        let own = up.take_while(|l| l.starts_with([' ', '\t', '#']) || l.trim().is_empty());
        n.saturating_sub(own.count() + 1)
    };
    last("shaft ")
        .or_else(|| last("region "))
        .unwrap_or_else(block)
}
