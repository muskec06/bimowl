// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Riser diagrams: heating, water and waste from their source to the last piece, storey by storey, with the
//! size and length of every piece of pipe. Floors stand over each other, but nothing is to scale. Made
//! from the nets of `bimowl heat --pipes`.

use crate::svg::Paper;
use crate::{Drawing, Shape, pipes, say};
use bimowl_core::model::{ElementData, Mm, Point2, Project};
use bimowl_geom::Geometry;
use bimowl_pipes::{Medium, Net, OnLevel, Source};
use std::collections::BTreeMap;

/// Units of the drawing for a mm of paper.
pub(crate) const N: f64 = 50.0;
/// Height of its texts, and from one line of them to the next, on paper as all below.
pub(crate) const TALL: Mm = 1.8;
pub(crate) const LINE: Mm = 2.6;
/// The least width of what hangs at one point.
const COLUMN: Mm = 13.0;
/// From one branch to the one that leaves it, and from there up to the pieces.
const STEP: Mm = 7.0;
const DROP: Mm = 10.0;
/// From a floor to the pipe over or under it.
const OVER: Mm = 9.0;
const UNDER: Mm = 10.0;
/// Free under the lowest pipe of a source.
const LOW: Mm = 11.0;
/// For the names of the levels, and between two sources.
const LEFT: Mm = 30.0;
const GAP: Mm = 10.0;
/// A storey with nothing of its own.
const BARE: Mm = 12.0;

pub(crate) fn wide(t: &str) -> Mm {
    0.6 * TALL * t.chars().count() as f64
}

/// The middle of a text that begins at `x`; most letters are narrower than the room kept for them.
pub(crate) fn from(x: Mm, t: &str) -> Mm {
    x + 0.47 * TALL * t.chars().count() as f64 / 2.0
}

/// A point where pipes part or end.
#[derive(Default)]
struct Knot {
    /// The load and length of the piece that leads to the next point.
    kids: Vec<(f64, Mm, usize)>,
    /// The piece at its end.
    end: Option<usize>,
    /// The size of the pipe that comes to it, however little it carries.
    size: usize,
}

/// The pipes of a level as a tree; its first point is where they begin.
struct Tree(Vec<Knot>);

impl Tree {
    fn of(on: &OnLevel, m: Medium) -> Tree {
        let mut all = vec![Knot::default()];
        let mut seen: Vec<(Point2, usize, bool)> = Vec::new();
        for b in &on.branches {
            let near = |q: &Point2, a: &Point2| (q.x - a.x).abs() + (q.y - a.y).abs() < 1.0;
            let from = b.legs.first().map(|l| l.a);
            let from = from.and_then(|a| seen.iter().find(|s| s.2 == b.apart && near(&s.0, &a)));
            let mut at = from.map_or(0, |s| s.1);
            for l in &b.legs {
                all.push(Knot {
                    size: l.size(m),
                    ..Knot::default()
                });
                let next = all.len() - 1;
                all[at].kids.push((l.watts, l.length(), next));
                seen.push((l.a, at, b.apart));
                seen.push((l.b, next, b.apart));
                at = next;
            }
            // two that end at one point each have an end of their own
            if all[at].end.is_some() || at == 0 {
                all.push(Knot {
                    size: b.legs.last().map_or(0, |l| l.size(m)),
                    ..Knot::default()
                });
                let next = all.len() - 1;
                let load = b.legs.last().map_or(0.0, |l| l.watts);
                all[at].kids.push((load, 0.0, next));
                at = next;
            }
            all[at].end = Some(b.to);
            let more = all.iter_mut().flat_map(|k| &mut k.kids);
            for k in more.filter(|k| k.2 == at) {
                k.1 += b.up;
            }
        }
        let mut t = Tree(all);
        t.joined(0);
        t
    }

    /// Corners are no points of their own.
    fn joined(&mut self, i: usize) {
        for k in 0..self.0[i].kids.len() {
            loop {
                let (load, long, next) = self.0[i].kids[k];
                match (&self.0[next].kids[..], self.0[next].end) {
                    ([one], None)
                        if (one.0 - load).abs() < 1e-6
                            && self.0[one.2].size == self.0[next].size =>
                    {
                        self.0[i].kids[k] = (load, long + one.1, one.2);
                    }
                    _ => break,
                }
            }
            self.joined(self.0[i].kids[k].2);
        }
    }

    fn has(&self, i: usize, end: usize) -> bool {
        self.0[i].end == Some(end) || self.0[i].kids.iter().any(|k| self.has(k.2, end))
    }

    /// The branches of a point in the order they are drawn: the one that goes on last, which is that to
    /// `to` or else the one that carries most.
    fn kids(&self, i: usize, to: Option<usize>) -> Vec<(f64, Mm, usize)> {
        let mut all = self.0[i].kids.clone();
        let on = |k: &(f64, Mm, usize)| to.is_some_and(|e| self.has(k.2, e));
        all.sort_by(|a, b| {
            let by = on(a).cmp(&on(b)).then(a.0.total_cmp(&b.0));
            by.then(a.1.total_cmp(&b.1))
        });
        all
    }

    /// How many branches leave one another.
    fn deep(&self, i: usize, to: Option<usize>) -> usize {
        let all = self.kids(i, to);
        let last = all.len().saturating_sub(1);
        let one = |(n, k): (usize, &(f64, Mm, usize))| {
            let leaf = self.0[k.2].kids.is_empty();
            self.deep(k.2, to) + usize::from(n < last && !leaf)
        };
        all.iter().enumerate().map(one).max().unwrap_or(0)
    }
}

/// What is drawn of one source on one level, its lower left corner at 0.
struct Picture {
    prims: Vec<(&'static str, Option<String>, Shape)>,
    texts: Vec<String>,
    wide: Mm,
    /// Where the pipe runs up to the levels over it, and how far it is over the lower edge.
    up: Mm,
    main: Mm,
    high: Mm,
}

impl Picture {
    /// Whether the source stands on this level: its box is about 0.
    fn here(&self) -> bool {
        let box_ = |s: &Shape| matches!(s, Shape::Polygon(v) if v[0].x < 0.0);
        self.prims.iter().any(|q| box_(&q.2))
    }
}

struct Pen<'a> {
    p: &'a Project,
    medium: Medium,
    tree: Tree,
    /// The point that is the riser.
    riser: Option<usize>,
    top: Mm,
    out: Picture,
    /// The next free place to the right.
    free: Mm,
}

impl Pen<'_> {
    fn layers(&self) -> &'static str {
        pipes::layer(self.medium)
    }

    fn line(&mut self, a: (Mm, Mm), b: (Mm, Mm)) {
        if a != b {
            let s = Shape::Line(at(a), at(b));
            self.out.prims.push((self.layers(), None, s));
        }
    }

    fn text(&mut self, layer: &'static str, c: (Mm, Mm), t: String) {
        self.out.texts.push(t.clone());
        let s = Shape::Text(at(c), 100.0 * TALL, t);
        self.out.prims.push((layer, None, s));
    }

    /// `16x2` over and `3.4 m` under a line, or both to the right of one that goes up.
    fn size(&mut self, next: usize, long: Mm, (x, y): (Mm, Mm), upright: bool) {
        if long < 50.0 {
            return;
        }
        let size = self.medium.name(self.tree.0[next].size);
        let long = say::decimal(&self.p.language, format!("{:.1} m", long / 1000.0));
        let right = |t: &str| if upright { from(1.5, t) } else { 0.0 };
        let (l, off) = (self.layers(), if upright { LINE / 2.0 } else { 1.7 });
        self.text(l, (x + right(&size), y + off), size);
        self.text(l, (x + right(&long), y - off), long);
    }

    /// The words over a piece, and the width they need.
    fn words(&self, i: usize, load: f64) -> Vec<String> {
        let p = self.p;
        let e = &p.elements[i];
        let ElementData::Piece(x) = &e.data else {
            // a stack that comes from the side
            return match self.medium {
                Medium::Waste => vec![say::decimal(&p.language, format!("{load:.1} DU"))],
                _ => Vec::new(),
            };
        };
        let mut room = say::name(p, x.room.rsplit('.').next().unwrap_or(&x.room));
        if room.chars().count() > 16 {
            room = room.chars().take(15).chain(['.']).collect();
        }
        let load = match self.medium {
            Medium::Heating => format!("{load:.0} W"),
            Medium::Waste | Medium::Stack => format!("{load:.1} DU"),
            _ => format!("{load:.2} l/s"),
        };
        let load = say::decimal(&p.language, load);
        if self.medium == Medium::Heating {
            return vec![room, load];
        }
        let t = e.type_name().unwrap_or_default();
        let shape = p.types.piece(t).map_or(t, |t| t.shape);
        vec![room, say::plain(p, shape), load]
    }

    fn column(&self, i: usize, load: f64) -> Mm {
        let words = self.words(i, load);
        let most = words.iter().map(|w| wide(w) + 1.5);
        most.fold(COLUMN, Mm::max)
    }

    /// The end of a pipe at `x`, which comes from `y`.
    fn end(&mut self, i: usize, load: f64, (x, y): (Mm, Mm)) {
        let top = self.top;
        self.line((x, y), (x, top));
        let id = Some(self.p.elements[i].id().to_string());
        let ring = |all: &[(Mm, Mm)]| Shape::Polygon(all.iter().map(|q| at(*q)).collect());
        let (shape, high) = match self.medium {
            Medium::Heating => (
                ring(&[
                    (x - 4.0, top),
                    (x + 4.0, top),
                    (x + 4.0, top + 3.0),
                    (x - 4.0, top + 3.0),
                ]),
                3.0,
            ),
            Medium::Waste | Medium::Stack => (
                ring(&[(x, top), (x + 1.6, top + 2.0), (x - 1.6, top + 2.0)]),
                2.0,
            ),
            _ => (Shape::Circle(at((x, top + 1.0)), N), 2.0),
        };
        self.out.prims.push((self.layers(), id, shape));
        let words = self.words(i, load);
        for (k, w) in words.into_iter().rev().enumerate() {
            let y = top + high + 0.8 + LINE * (k as f64 + 0.5);
            self.text("A-ANNO", (x, y), w);
        }
    }

    /// All that hangs behind the point `i`, which is at `(x, y)`. `taken` if a line already goes up there.
    fn behind(&mut self, i: usize, (mut x, y): (Mm, Mm), mut taken: bool) {
        let kids = self.tree.kids(i, self.riser);
        let last = kids.len().saturating_sub(1);
        for (n, (load, long, next)) in kids.into_iter().enumerate() {
            let leaf = self.tree.0[next]
                .end
                .filter(|_| self.tree.0[next].kids.is_empty());
            if n < last {
                if taken {
                    // beside what goes up there already
                    let half = leaf.map_or(3.0, |e| self.column(e, load) / 2.0);
                    self.line((x, y), (self.free + half, y));
                    x = self.free + half;
                }
                taken = true;
                if let Some(e) = leaf {
                    self.free = self.free.max(x + self.column(e, load) / 2.0);
                    self.end(e, load, (x, y));
                    self.size(next, long, (x, self.top - 3.4), true);
                    continue;
                }
                self.line((x, y), (x, y + STEP));
                self.free = self.free.max(x + 3.0);
                self.on((load, long, next), (x, y + STEP));
            } else {
                self.on((load, long, next), (x, y));
            }
        }
    }

    /// Along the row to the next point.
    fn on(&mut self, (load, long, next): (f64, Mm, usize), (x, y): (Mm, Mm)) {
        let end = self.tree.0[next].end;
        let riser = self.riser.is_some() && end == self.riser;
        let kids = self.tree.kids(next, self.riser);
        let first = kids.first().filter(|_| kids.len() > 1);
        let half = match (end, first) {
            (Some(_), _) if riser => 6.0,
            (Some(e), _) => self.column(e, load) / 2.0,
            (None, Some(k)) => match self.tree.0[k.2].end {
                Some(e) => self.column(e, k.0) / 2.0,
                None => 5.0,
            },
            _ => 5.0,
        };
        // room for the size over the line
        let to = (self.free + half).max(x + 10.0);
        self.line((x, y), (to, y));
        self.size(next, long, ((x + to) / 2.0, y), false);
        self.free = self.free.max(to);
        if riser {
            self.out.up = to;
            self.free += 8.0;
        } else if let Some(e) = end {
            // what flows on is not its own
            let more: f64 = self.tree.0[next].kids.iter().map(|k| k.0).sum();
            self.free = self.free.max(to + self.column(e, load) / 2.0);
            self.end(e, load - more, (to, y));
        }
        self.behind(next, (to, y), end.is_some());
    }
}

pub(crate) fn at((x, y): (Mm, Mm)) -> Point2 {
    Point2::new(x * N, y * N)
}

/// The nets drawn in one column: a shaft with all its homes, a boiler, or pipes of one name.
struct Column<'a> {
    source: String,
    /// The shaft that runs through its levels.
    shaft: Option<usize>,
    nets: Vec<&'a Net>,
    /// The pipe for waste in that shaft.
    stack: Option<&'a Net>,
    /// Whether to say whose pipes these are.
    homes: bool,
}

fn columns<'a>(p: &Project, nets: &[&'a Net]) -> Vec<Column<'a>> {
    let home = |n: &&Net| match &n.source {
        Source::Shaft(_, h) | Source::Run(_, h) => h.clone(),
        Source::Piece(_) => None,
    };
    let hang = nets.iter().filter(|n| n.medium != Medium::Stack);
    let homes: std::collections::BTreeSet<_> = hang.map(home).collect();
    let homes = homes.len() > 1;
    let mut keys: Vec<String> = Vec::new();
    let mut out: Vec<Column> = Vec::new();
    for n in nets.iter().filter(|n| n.medium != Medium::Stack) {
        let (key, source, shaft) = match &n.source {
            Source::Shaft(k, _) => {
                let word = say::name(p, &p.shafts[*k].name);
                (format!("shaft {k}"), word, Some(*k))
            }
            Source::Run(i, _) => (
                format!("run {}", p.elements[*i].name),
                p.elements[*i].name.clone(),
                None,
            ),
            Source::Piece(i) => {
                let e = &p.elements[*i];
                // one that feeds more levels stands alone
                let level = if n.risers.is_empty() { "" } else { &e.level };
                let word = e.name.rsplit('.').next().unwrap_or(&e.name);
                let key = format!("piece {level} {}", e.name);
                (key, say::plain(p, word), None)
            }
        };
        let key = format!("{:?} {key}", n.medium);
        match keys.iter().position(|k| *k == key) {
            Some(k) => out[k].nets.push(n),
            None => {
                keys.push(key);
                out.push(Column {
                    source,
                    shaft,
                    nets: vec![n],
                    stack: None,
                    homes,
                });
            }
        }
    }
    for c in out.iter_mut().filter(|c| c.medium() == Medium::Waste) {
        let its = |n: &&&'a Net| match n.source {
            Source::Shaft(k, _) => n.medium == Medium::Stack && c.shaft == Some(k),
            _ => false,
        };
        c.stack = nets.iter().find(its).copied();
    }
    out
}

impl Column<'_> {
    fn medium(&self) -> Medium {
        self.nets.first().map_or(Medium::Cold, |n| n.medium)
    }

    /// Every net on a level, from its riser or source, one over the other.
    fn on(&self, p: &Project, level: &str) -> Vec<Picture> {
        let its = |n: &&'_ &Net| n.levels.iter().any(|l| l.level == level);
        let all = self.nets.iter().filter(its);
        all.filter_map(|n| self.net(p, n, level)).collect()
    }

    fn net(&self, p: &Project, n: &Net, level: &str) -> Option<Picture> {
        let on = n.levels.iter().find(|l| l.level == level)?;
        let tree = Tree::of(on, n.medium);
        let own = |i: usize| p.elements.get(i).is_none_or(|e| e.level == level);
        let here = match n.source {
            Source::Piece(i) | Source::Run(i, _) => own(i),
            Source::Shaft(..) => false,
        };
        // the end that is no piece of the net but the shaft up
        let ends = tree.0.iter().filter_map(|k| k.end);
        let riser = ends
            .clone()
            .find(|e| *e == usize::MAX || n.source.piece() == Some(*e) && here);
        let main = if n.medium == Medium::Waste {
            UNDER
        } else {
            OVER
        };
        let deep = tree.deep(0, riser) as f64;
        let main = match n.medium {
            // all of it hangs under the floor, the pieces stand on it
            Medium::Waste => -main - STEP * deep,
            _ => main,
        };
        let top = main + STEP * deep + DROP;
        let home = match &n.source {
            Source::Shaft(_, h) | Source::Run(_, h) => h.clone(),
            Source::Piece(_) => None,
        };
        let home = home.filter(|h| self.homes && h != bimowl_homes::HOUSE);
        let home = home.map(|h| say::name(p, &h));
        let lead = home.as_ref().map_or(0.0, |h| wide(h) + 3.0);
        let mut pen = Pen {
            p,
            medium: n.medium,
            tree,
            riser,
            top,
            out: Picture {
                prims: Vec::new(),
                texts: Vec::new(),
                wide: 0.0,
                up: 0.0,
                main,
                high: top + 4.0 + 3.0 * LINE,
            },
            free: lead.max(4.0),
        };
        if let Some(h) = home {
            pen.text("A-ANNO", (from(1.5, &h), top - 1.0), h);
        }
        if here {
            let half = (wide(&self.source) / 2.0 + 1.5).max(5.0);
            let ring = [(-half, -2.5), (half, -2.5), (half, 2.5), (-half, 2.5)];
            let ring = ring.map(|(x, y)| at((x, y + main)));
            let id = match n.source {
                Source::Piece(i) | Source::Run(i, _) => Some(p.elements[i].id().to_string()),
                Source::Shaft(..) => None,
            };
            let ring = Shape::Polygon(ring.to_vec());
            pen.out.prims.push((pen.layers(), id, ring));
            pen.text("A-ANNO", (0.0, main), self.source.clone());
            let sum = match n.medium {
                Medium::Heating => format!("{:.1} kW", n.watts / 1000.0),
                Medium::Waste | Medium::Stack => format!("{:.1} DU", n.watts),
                _ => format!("{:.2} l/s", n.watts),
            };
            let sum = say::decimal(&p.language, sum);
            pen.text("A-ANNO", (0.0, main - 4.2), sum);
            pen.free = pen.free.max(half + 2.0);
            pen.behind(0, (half, main), true);
        } else {
            pen.behind(0, (0.0, main), true);
        }
        pen.out.wide = pen.free;
        Some(pen.out)
    }

    /// The size and height of the pipe that goes up from a level.
    fn rises(&self, p: &Project, from: &str, to: &str) -> Option<[String; 2]> {
        let mut all = self.nets.iter().flat_map(|n| &n.risers);
        let r = all.find(|r| r.from == from && r.to == to || r.from == to && r.to == from)?;
        let m = self.medium();
        let high = say::decimal(&p.language, format!("{:.1} m", r.height / 1000.0));
        Some([m.name(r.size(m)), high])
    }

    /// To the left of the riser for its sizes, and to the right for all that hangs at it.
    fn room(&self, p: &Project) -> (Mm, Mm) {
        let half = (wide(&self.source) / 2.0 + 1.5).max(10.0);
        let all = p.levels.iter().flat_map(|l| self.on(p, &l.name));
        let mut up = 0.0f64;
        let mut right = half;
        for n in &all.collect::<Vec<_>>() {
            up = up.max(n.up);
            right = right.max(n.wide);
        }
        // the levels over a shaft begin where it stands
        (half, right + up)
    }
}

/// A group of levels drawn once.
type Row = Vec<usize>;

/// A sheet: its columns and rows.
type Page = (Vec<usize>, Vec<Row>);

/// The sheets for heating, water, waste and extract, each with its name; none for a system the model has not.
pub fn sheets(p: &Project, g: &Geometry, largest: &Paper) -> Vec<(String, Drawing)> {
    let mut all = bimowl_pipes::nets(p, g);
    all.extend(bimowl_pipes::water(p, g));
    all.retain(|n| !n.levels.is_empty() || n.medium == Medium::Stack);
    let systems: [(&str, &str, &[Medium]); 3] = [
        ("heating", "{0} riser diagram: heating", &[Medium::Heating]),
        (
            "water",
            "{0} riser diagram: water",
            &[Medium::Cold, Medium::Hot],
        ),
        (
            "waste",
            "{0} riser diagram: waste water",
            &[Medium::Waste, Medium::Stack],
        ),
    ];
    let mut out = Vec::new();
    for (name, title, media) in systems {
        let nets: Vec<&Net> = all.iter().filter(|n| media.contains(&n.medium)).collect();
        if nets.is_empty() {
            continue;
        }
        let title = say::say(&p.language, title, &[&p.name]);
        let sheets = system(p, &title, &nets, largest);
        for (i, d) in sheets.into_iter().enumerate() {
            let name = match i {
                0 => name.to_string(),
                _ => format!("{name}-{}", i + 1),
            };
            out.push((name, d));
        }
    }
    out.extend(crate::airs::sheets(p, g, largest));
    out
}

fn system(p: &Project, title: &str, nets: &[&Net], largest: &Paper) -> Vec<Drawing> {
    let columns = columns(p, nets);
    let rooms: Vec<(Mm, Mm)> = columns.iter().map(|c| c.room(p)).collect();
    let notes = notes(p, nets);
    let mut best: Option<(Paper, Vec<Page>)> = None;
    for paper in Paper::ALL {
        if paper.size.0 > largest.size.0 {
            break;
        }
        let (w, h) = paper.room();
        // columns side by side, then levels over each other
        let mut groups: Vec<Vec<usize>> = Vec::new();
        let mut x = Mm::MAX;
        for (i, r) in rooms.iter().enumerate() {
            if x + r.0 + r.1 > w {
                groups.push(Vec::new());
                x = LEFT;
            }
            x += r.0 + r.1 + GAP;
            if let Some(g) = groups.last_mut() {
                g.push(i);
            }
        }
        // with room for a vent on top
        let below = LINE * 1.4 * (notes.len() + 1) as f64 + 8.0;
        let mut pages = Vec::new();
        for of in groups {
            let some: Vec<&Column> = of.iter().map(|i| &columns[*i]).collect();
            let mut rows: Vec<Row> = Vec::new();
            let mut y = 0.0;
            for r in self::rows(p, &some) {
                let (over, under) = height(p, &some, r[0]);
                if y + over + under + below > h && !rows.is_empty() {
                    pages.push((of.clone(), std::mem::take(&mut rows)));
                    y = 0.0;
                }
                y += over + under;
                rows.push(r);
            }
            pages.push((of, rows));
        }
        let fits = pages.len() == 1;
        best = Some((paper, pages));
        if fits {
            break;
        }
    }
    let Some((paper, pages)) = best else {
        return Vec::new();
    };
    let one = |(of, rows): &Page| {
        let some: Vec<(&Column, (Mm, Mm))> = of.iter().map(|i| (&columns[*i], rooms[*i])).collect();
        page(p, title, &some, rows, &notes, &paper)
    };
    pages.iter().map(one).collect()
}

/// Over and under the floor of a level.
fn height(p: &Project, all: &[&Column], level: usize) -> (Mm, Mm) {
    let mut most = (BARE, 0.0f64);
    for c in all {
        // a stack may end there
        let foot = if c.stack.is_some() { LOW } else { 0.0 };
        let (mut over, mut under) = (0.0, foot);
        for n in c.on(p, &p.levels[level].name) {
            let low = (LOW - n.main).max(0.0);
            // the next home stands on the one before it
            over += if over > 0.0 { low } else { 0.0 } + n.high;
            under = under.max(low);
        }
        most = (most.0.max(over), most.1.max(under));
    }
    most
}

/// The levels these columns reach, from the lowest one, those alike together.
fn rows(p: &Project, all: &[&Column]) -> Vec<Row> {
    let used = |l: usize| {
        let name = &p.levels[l].name;
        all.iter().any(|c| {
            let shaft = c.shaft.is_some_and(|k| p.shafts[k].levels.contains(name));
            let own = |n: &&Net| {
                let on = n.levels.iter().any(|x| x.level == *name);
                on || n.risers.iter().any(|r| r.from == *name || r.to == *name)
            };
            shaft || c.nets.iter().any(own)
        })
    };
    let of: Vec<usize> = (0..p.levels.len()).filter(|l| used(*l)).collect();
    let (Some(first), Some(last)) = (of.first(), of.last()) else {
        return Vec::new();
    };
    // a shaft ends in the roof, where nothing hangs any more
    let hangs = |l: &usize| {
        let name = &p.levels[*l].name;
        let on = |n: &Net| n.levels.iter().any(|x| x.level == *name);
        all.iter().any(|c| c.nets.iter().any(|n| on(n)))
    };
    let last = (*first..=*last).rev().find(hangs).unwrap_or(*last);
    let looks = |l: usize| {
        let name = &p.levels[l].name;
        let one = |c: &&Column| {
            let up = p.levels.get(l + 1).and_then(|u| c.rises(p, name, &u.name));
            let down = l.checked_sub(1).map(|d| &p.levels[d].name);
            let down = down.and_then(|d| c.rises(p, d, name));
            let on = c.on(p, name);
            let texts: Vec<_> = on.into_iter().map(|n| n.texts).collect();
            (texts, up, down)
        };
        all.iter().map(one).collect::<Vec<_>>()
    };
    let mut out: Vec<Row> = Vec::new();
    let mut before = None;
    for l in *first..=last {
        let now = looks(l);
        match out.last_mut() {
            Some(r) if before.as_ref() == Some(&now) => r.push(l),
            _ => out.push(vec![l]),
        }
        before = Some(now);
    }
    out
}

/// What all pipes of the system come to, and what the numbers mean.
fn notes(p: &Project, nets: &[&Net]) -> Vec<String> {
    let l = &p.language;
    let mut sums: BTreeMap<Medium, BTreeMap<usize, f64>> = BTreeMap::new();
    for n in nets {
        let of = sums.entry(n.medium).or_default();
        for (size, m) in n.metres(None) {
            *of.entry(size).or_insert(0.0) += m;
        }
    }
    let mut out = Vec::new();
    for (m, of) in &sums {
        let word = match m {
            Medium::Heating => "flow and return together",
            Medium::Cold => "cold water",
            Medium::Hot => "hot water",
            Medium::Waste => "waste water",
            Medium::Stack => "stacks and vents",
        };
        let of_size = |k: usize| m.name(k);
        let all = of.iter().map(|(k, m)| {
            let m1 = say::decimal(l, format!("{m:.1}"));
            m1 + " m " + &of_size(*k)
        });
        let all: Vec<String> = all.collect();
        out.push(format!("{}: {}", say::word(l, word), all.join("; ")));
    }
    out.push(
        say::word(
            l,
            "Not to scale. Levels that are alike are drawn once; the sums count each of them.",
        )
        .into(),
    );
    out
}

fn page(
    p: &Project,
    title: &str,
    all: &[(&Column, (Mm, Mm))],
    rows: &[Row],
    notes: &[String],
    paper: &Paper,
) -> Drawing {
    let mut d = Drawing {
        title: title.to_string(),
        language: p.language.clone(),
        paper: *paper,
        free: true,
        ..Drawing::default()
    };
    let text = |d: &mut Drawing, layer, c: (Mm, Mm), t: &str| {
        d.push(layer, None, Shape::Text(at(c), 100.0 * TALL, t.to_string()));
    };
    let right = LEFT + all.iter().map(|c| c.1.0 + c.1.1 + GAP).sum::<Mm>() - GAP;
    let columns: Vec<&Column> = all.iter().map(|c| c.0).collect();
    // the floors
    let mut floors = Vec::new();
    let mut y = 0.0;
    for r in rows {
        let (over, under) = height(p, &columns, r[0]);
        y += under;
        floors.push(y);
        let names: Vec<&str> = r.iter().map(|l| p.levels[*l].name.as_str()).collect();
        let line = Shape::Line(at((0.0, y)), at((right, y)));
        d.push("A-LEVEL", None, line);
        let low = say::height(&p.language, p.levels[r[0]].elevation);
        let to = r.last().filter(|_| r.len() > 1);
        let to = to.map(|l| say::height(&p.language, p.levels[*l].elevation));
        let words = [
            Some(p.level_ranges(&names)),
            Some(low),
            to.map(|t| format!(".. {t}")),
        ];
        for (k, w) in words.iter().flatten().rev().enumerate() {
            let c = (from(0.0, w), y + 2.0 + LINE * k as f64);
            text(&mut d, "A-LEVEL", c, w);
        }
        y += over;
    }
    let mut x = LEFT;
    for (c, (before, wide_)) in all {
        x += before;
        column(p, c, x, rows, &floors, &mut d);
        x += wide_ + GAP;
    }
    for (k, n) in notes.iter().enumerate() {
        let c = (from(0.0, n), -LINE * 1.4 * (k + 1) as f64);
        text(&mut d, "A-ANNO", c, n);
    }
    // small sheets need no more than their paper
    let (x0, y0, x1, y1) = d.bounds();
    let room = paper.room();
    if (x1 - x0) / N <= room.0 && (y1 - y0) / N <= room.1 {
        d.paper.scale = Some(N);
    }
    d
}

/// A source with its riser and all that hangs at it; the riser is at `x`.
fn column(p: &Project, c: &Column, x: Mm, rows: &[Row], floors: &[Mm], d: &mut Drawing) {
    let layer = pipes::layer(c.medium());
    // where the riser stands beside the source
    let on: Vec<Vec<Picture>> = rows.iter().map(|r| c.on(p, &p.levels[r[0]].name)).collect();
    let up = on.iter().flatten().map(|n| n.up).fold(0.0, Mm::max);
    let mut joins: Vec<Option<(Mm, Mm)>> = Vec::new();
    let mut top = 0.0;
    for (all, floor) in on.iter().zip(floors) {
        let mut y = *floor;
        let mut join: Option<(Mm, Mm)> = None;
        for (k, n) in all.iter().enumerate() {
            if k > 0 {
                y += (LOW - n.main).max(0.0);
            }
            let left = if n.here() { x } else { x + up };
            for (layer, id, s) in &n.prims {
                d.push(layer, id.as_deref(), moved(s, at((left, y))));
            }
            let main = y + n.main;
            join = Some(join.map_or((main, main), |j| (j.0.min(main), j.1.max(main))));
            y += n.high;
        }
        joins.push(join);
        top = y.max(top);
    }
    let shaft = |r: &Row| {
        let of = c.shaft.map(|k| &p.shafts[k].levels);
        of.is_some_and(|l| l.contains(&p.levels[r[0]].name))
    };
    let line = |d: &mut Drawing, a: Mm, b: Mm| {
        if b > a {
            d.push(layer, None, Shape::Line(at((x + up, a)), at((x + up, b))));
        }
    };
    if c.shaft.is_some() {
        // from the lowest level it opens to the last branch
        let low = rows.iter().zip(floors).find(|r| shaft(r.0)).map(|r| *r.1);
        let high = joins.iter().flatten().map(|j| j.1).fold(Mm::MIN, Mm::max);
        let least = joins.iter().flatten().map(|j| j.0).fold(Mm::MAX, Mm::min);
        let waste = c.medium() == Medium::Waste;
        let low = low.unwrap_or(least).min(least) - if waste { 4.0 } else { 0.0 };
        let low = if waste { low } else { low.min(least - 3.0) };
        line(d, low, high);
        let way = if waste { "to below" } else { "from below" };
        let t = match c.stack.and_then(|n| n.onto) {
            Some(k) => format!("{} > {}", c.source, p.shafts[k].name),
            None => format!("{} · {}", c.source, say::word(&p.language, way)),
        };
        let (flat, tip) = if waste {
            (low, low - 2.0)
        } else {
            (low, low + 2.0)
        };
        let ring = [(x - 1.0, flat), (x + 1.0, flat), (x, tip)];
        d.push(layer, None, Shape::Polygon(ring.map(at).to_vec()));
        let beside = if waste { low - 1.5 } else { low + 1.8 };
        let s = Shape::Text(at((from(x + 4.0, &t), beside)), 100.0 * TALL, t);
        d.push("A-ANNO", None, s);
        if let Some(n) = c.stack {
            let most = n.risers.iter().map(|r| r.size(n.medium)).max();
            let tall = n.risers.iter().map(|r| r.height).sum::<f64>() / 1000.0;
            let size = n.medium.name(most.unwrap_or(0));
            let t = format!("{size} · {tall:.1} m · {:.1} DU", n.watts);
            let t = say::decimal(&p.language, t);
            let s = Shape::Text(at((from(x + 4.0, &t), beside - LINE)), 100.0 * TALL, t);
            d.push("A-ANNO", None, s);
            // over the roof, if nothing hangs at it above this sheet
            let last = rows.last().and_then(|r| r.last()).copied().unwrap_or(0);
            let above = |l: &OnLevel| p.levels[last + 1..].iter().any(|x| x.name == l.level);
            if !c.nets.iter().flat_map(|n| &n.levels).any(above) {
                line(d, high, top + 4.0);
                for side in [-1.0, 1.0] {
                    let s = Shape::Line(at((x, top + 4.0)), at((x + side, top + 5.5)));
                    d.push(layer, None, s);
                }
                let t = say::word(&p.language, "vent");
                let s = Shape::Text(at((from(x + 4.0, t), top + 4.0)), 100.0 * TALL, t.into());
                d.push("A-ANNO", None, s);
            }
        }
    }
    // the risers of a boiler with their sizes
    let runs = c.nets.iter().any(|n| !n.risers.is_empty());
    if runs {
        // it leaves the box of its source over or under the middle
        let edge = |n: &[Picture]| {
            if up == 0.0 && n.iter().any(Picture::here) {
                2.5
            } else {
                0.0
            }
        };
        let all: Vec<(Mm, Mm, Mm)> = (joins.iter().zip(&on))
            .filter_map(|(j, n)| j.map(|j| (j.0, j.1, edge(n))))
            .collect();
        for w in all.windows(2) {
            line(d, w[0].1 + w[0].2, w[1].0 - w[1].2);
        }
        for (k, r) in rows.iter().enumerate() {
            let last = r[r.len() - 1];
            let above = p.levels.get(last + 1);
            let size = above.and_then(|a| c.rises(p, &p.levels[last].name, &a.name));
            let Some(size) = size else { continue };
            let Some(next) = floors.get(k + 1) else {
                continue;
            };
            for (i, t) in size.into_iter().enumerate() {
                let c = (x + up - 1.0 - wide(&t) / 2.0, next - 2.0 - LINE * i as f64);
                d.push(layer, None, Shape::Text(at(c), 100.0 * TALL, t));
            }
        }
    }
}

fn moved(s: &Shape, by: Point2) -> Shape {
    let m = |q: &Point2| Point2::new(q.x + by.x, q.y + by.y);
    match s {
        Shape::Line(a, b) => Shape::Line(m(a), m(b)),
        Shape::Polygon(v) => Shape::Polygon(v.iter().map(m).collect()),
        Shape::Circle(c, r) => Shape::Circle(m(c), *r),
        Shape::Text(c, h, t) => Shape::Text(m(c), *h, t.clone()),
        other => other.clone(),
    }
}
