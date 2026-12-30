// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Sheets for the electrician: a level with its lights, switches and sockets, each with the circuit it hangs on,
//! and every board as a diagram of one line. Made from what `bimowl circuits` finds; breakers and sizes
//! of cables are for an electrician.

use crate::fitters::{self, SIGN, STEP};
use crate::labels::{self, Field, Rect};
use crate::risers::{LINE, N, TALL, at, wide};
use crate::svg::Paper;
use crate::{Drawing, Shape, TEXT, len, outline, say, sub, tell};
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project};
use bimowl_geom::Geometry;
use bimowl_power::{Board, Circuit, Found, Sort, Way};

/// From a switch to its lights, dashed.
pub(crate) const SWITCHED: &str = "E-LITE-SWCH";
const POWER: &str = "E-POWR";

/// The middle of a text that begins at `x`, on the paper of a diagram.
fn from(x: Mm, t: &str) -> Mm {
    x + fitters::width(t) * TALL / 2.0
}

/// The words for a room under its home: `kitchen` of `villa.kitchen`.
fn short(p: &Project, name: &str) -> String {
    let last = name.rsplit('.').next().unwrap_or(name);
    match last.chars().all(|c| c.is_ascii_digit()) {
        true => say::name(p, name),
        false => say::name(p, last),
    }
}

/// Whether a level has points on circuits.
pub fn has(p: &Project, f: &Found, level: &str) -> bool {
    let on = |i: usize| p.elements[i].level == level;
    let circuits = f.boards.iter().flat_map(|b| &b.circuits);
    circuits.flat_map(|c| &c.rooms).any(|i| on(*i))
}

/// The levels with a sheet in a set: those with circuits, if a board is written somewhere.
pub fn levels(p: &Project, g: &Geometry) -> Vec<String> {
    let written = |e: &bimowl_core::model::Element| {
        let t = p.types.piece(e.type_name().unwrap_or(""));
        e.kind() == Kind::Piece && t.is_some_and(|t| t.shape == "fuseboard")
    };
    if !p.elements.iter().any(written) {
        return Vec::new();
    }
    let f = bimowl_power::circuits(p, g);
    let all = p.levels.iter().map(|l| l.name.clone());
    all.filter(|l| has(p, &f, l)).collect()
}

/// A sign on the plan and the circuit it hangs on.
struct Placed {
    at: Point2,
    sort: &'static str,
    room: usize,
    circuit: Option<String>,
}

/// The circuits a piece or a point of a level hangs on, with the sign of each.
fn placed(p: &Project, g: &Geometry, level: &str, n: f64, d: &mut Drawing) -> Vec<Placed> {
    let f = bimowl_power::circuits(p, g);
    let all = || f.boards.iter().flat_map(|b| &b.circuits);
    let mut out: Vec<Placed> = Vec::new();
    for (i, x) in f.points.iter().enumerate() {
        let mine = p.elements[x.room].level == level;
        if !mine || !["power", "socket", "switch", "light", "data"].contains(&x.sort) {
            continue;
        }
        let circuit = match x.sort {
            "switch" => all().find(|c| c.sort == Sort::Lights && c.rooms.contains(&x.room)),
            _ => all().find(|c| c.points.contains(&i)),
        };
        // before their walls, one behind the other where they are at one place
        let way = x.out.unwrap_or(Point2::new(0.0, 1.0));
        let u = Point2::new(way.y, -way.x);
        let begin = if x.out.is_some() { 1.7 } else { 0.0 };
        let spots = (0..8).map(|k| {
            let far = (begin + f64::from(k) * STEP) * n;
            Point2::new(x.at.x + way.x * far, x.at.y + way.y * far)
        });
        let spots: Vec<_> = spots
            .map(|q| (q, fitters::signs(x.sort, x.count, q, u, n)))
            .collect();
        let near = |a: Point2| {
            let mut all = out.iter();
            all.any(|o| len(sub(o.at, a)) < 2.0 * SIGN * n)
        };
        let free = spots.iter().find(|s| !s.1.iter().any(|s| near(s.0)));
        let (at, signs) = free.unwrap_or(&spots[0]);
        for (k, (own, shapes)) in signs.iter().enumerate() {
            for s in shapes {
                d.push(fitters::layer(x.sort), Some(&x.id), s.clone());
            }
            // sockets side by side say it once
            let name = circuit.filter(|_| k == 0).map(|c| c.name.clone());
            out.push(Placed {
                at: if k == 0 { *at } else { *own },
                sort: x.sort,
                room: x.room,
                circuit: name,
            });
        }
    }
    let middle = |i: usize| {
        let ring = outline(&g.items[i].solids.first()?.profile)?;
        let sum = ring.iter().fold((0.0, 0.0), |s, q| (s.0 + q.x, s.1 + q.y));
        let k = ring.len() as f64;
        Some(Point2::new(sum.0 / k, sum.1 / k))
    };
    // machines of which no point is known
    for c in all().filter(|c| c.points.is_empty()) {
        let Some(i) = c.of.filter(|i| p.elements[*i].level == level) else {
            continue;
        };
        if let (Some(at), Some(room)) = (middle(i), c.rooms.first()) {
            let id = p.elements[i].id().to_string();
            for s in fitters::sign("power", at, SIGN * n) {
                d.push(POWER, Some(&id), s);
            }
            out.push(Placed {
                at,
                sort: "power",
                room: *room,
                circuit: Some(c.name.clone()),
            });
        }
    }
    for i in f.boards.iter().filter_map(|b| b.at) {
        let e = &p.elements[i];
        let ring = g.items[i].solids.first().and_then(|s| outline(&s.profile));
        if let Some(ring) = ring.filter(|_| e.level == level) {
            let id = e.id().to_string();
            d.push(POWER, Some(&id), Shape::Polygon(ring.to_vec()));
            if let [a, _, b, ..] = ring {
                d.push(POWER, Some(&id), Shape::Line(*a, *b));
            }
        }
        if let (Some(at), true) = (middle(i), e.level == level) {
            out.push(Placed {
                at,
                sort: "power",
                room: usize::MAX,
                circuit: Some(say::word(&p.language, "board").to_string()),
            });
        }
    }
    out
}

/// Signs, the dashed lines from switches to lights, and the circuit beside each sign. Before the names of
/// the rooms, which then keep clear of them.
pub(crate) fn draw(p: &Project, g: &Geometry, level: &str, n: f64, d: &mut Drawing) {
    let all = placed(p, g, level, n, d);
    let mut rooms: Vec<usize> = all.iter().map(|x| x.room).collect();
    rooms.sort_unstable();
    rooms.dedup();
    for r in rooms {
        let of = |sort: &str| -> Vec<Point2> {
            let own = all.iter().filter(|x| x.room == r && x.sort == sort);
            own.map(|x| x.at).collect()
        };
        let (switches, mut left) = (of("switch"), of("light"));
        if switches.is_empty() || left.is_empty() {
            continue;
        }
        let nearest = |from: &[Point2], to: &[Point2]| {
            let pairs =
                (from.iter()).flat_map(|a| to.iter().enumerate().map(move |(k, b)| (a, k, b)));
            pairs
                .min_by(|x, y| len(sub(*x.0, *x.2)).total_cmp(&len(sub(*y.0, *y.2))))
                .map(|(a, k, b)| (*a, k, *b))
        };
        let mut link = |a: Point2, b: Point2| {
            // from the edge of one sign to that of the other
            let long = len(sub(b, a));
            if long > 2.4 * SIGN * n {
                let t = 1.1 * SIGN * n / long;
                let on = |t: f64| Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
                d.push(SWITCHED, None, Shape::Line(on(t), on(1.0 - t)));
            }
        };
        for s in &switches {
            if let Some((a, _, b)) = nearest(&[*s], &left) {
                link(a, b);
            }
        }
        // then from light to light
        let first = nearest(&switches[..1], &left).map_or(0, |x| x.1);
        let mut done = vec![left.remove(first)];
        while let Some((a, k, b)) = nearest(&done, &left) {
            link(a, b);
            left.remove(k);
            done.push(b);
        }
    }
    let mut field = Field::of(d);
    field.signs(d);
    let mut lines: Vec<(Point2, Point2)> = field.lines().collect();
    // a word on a wall belongs to neither room: that is worse than one on another line
    for x in d
        .prims
        .iter()
        .filter(|x| ["A-WALL", "S-COLS"].contains(&x.layer))
    {
        let own: Vec<(Point2, Point2)> = match &x.shape {
            Shape::Line(a, b) => vec![(*a, *b)],
            Shape::Polygon(v) => (0..v.len()).map(|i| (v[i], v[(i + 1) % v.len()])).collect(),
            _ => continue,
        };
        (0..3).for_each(|_| lines.extend(&own));
    }
    let mut taken = labels::taken(d, n);
    let round = |q: Point2| Rect::round(q, SIGN * n);
    taken.extend(all.iter().map(|x| round(x.at)));
    for x in &all {
        if let Some(name) = &x.circuit {
            let s = fitters::beside(x.at, name, None, &mut taken, &lines, n);
            d.push(fitters::layer(x.sort), None, s);
        }
    }
    legend(p, &all, n, d);
}

/// What the signs mean, in a row under the plan.
fn legend(p: &Project, all: &[Placed], n: f64, d: &mut Drawing) {
    let (mut x, y) = crate::foot(d);
    let y = y - 5.0 * n;
    let sorts = bimowl_core::model::POINTS.into_iter();
    for sort in sorts.filter(|s| all.iter().any(|x| x.sort == *s)) {
        let word = say::word(&p.language, fitters::word(sort));
        for s in fitters::sign(sort, Point2::new(x + SIGN * n, y), SIGN * n) {
            d.push(fitters::layer(sort), None, s);
        }
        let w = fitters::width(word) * crate::svg::text_size(0.8 * TEXT, n) * n;
        let c = Point2::new(x + 3.2 * n + w / 2.0, y);
        d.push("A-ANNO", None, Shape::Text(c, 0.8 * TEXT, word.into()));
        x += w + 9.0 * n;
    }
}

/// From one circuit of a diagram to the next, on paper as all below.
const PITCH: Mm = 7.5;
/// Over the first circuit: the name of the board and its feed.
const HEAD: Mm = 15.0;
/// From the bar to the sign, and to the words behind it.
const LONG: Mm = 30.0;
const WORDS: Mm = 35.0;
const GAP: Mm = 14.0;
/// Letters in a line of rooms.
const LETTERS: usize = 64;

/// A circuit as the diagram tells it.
#[derive(PartialEq)]
struct Row {
    name: String,
    sort: Sort,
    words: Vec<String>,
}

/// How many things hang on it, and where.
fn row(p: &Project, f: &Found, b: &Board, c: &Circuit, way: Option<&Way>) -> Row {
    let l = &p.language;
    let count: u32 = c.points.iter().map(|i| f.points[*i].count).sum();
    let places = c.points.len();
    let what = match (c.sort, count) {
        (Sort::Own, _) => match c.of.and_then(|i| p.elements[i].type_name()) {
            Some(t) => match p.types.piece(t).map(|t| t.shape) {
                Some("kitchen" | "corner-kitchen") => say::word(l, "hob").into(),
                Some("washer") => say::word(l, "washing machine").into(),
                Some("boiler") => say::word(l, "boiler").into(),
                _ => say::stuff(p, t),
            },
            None => say::word(l, "fixed connection").into(),
        },
        (Sort::Lights, 1) => say::word(l, "1 light").into(),
        (Sort::Sockets, 1) => say::word(l, "1 socket").into(),
        (Sort::Lights, n) => say::say(l, "{0} lights", &[&n.to_string()]),
        (Sort::Sockets, n) if n as usize > places => {
            let with = [&n.to_string()[..], &places.to_string()];
            say::say(l, "{0} sockets in {1} places", &with)
        }
        (Sort::Sockets, n) => say::say(l, "{0} sockets", &[&n.to_string()]),
    };
    let rooms = c.rooms.iter().map(|r| {
        let name = &p.elements[*r].name;
        if b.home {
            short(p, name)
        } else {
            say::name(p, name)
        }
    });
    let mut words = vec![format!("{what}: ")];
    for (k, r) in rooms.enumerate() {
        let next = if k + 1 < c.rooms.len() { ", " } else { "" };
        let last = words.len() - 1;
        if words[last].chars().count() + r.chars().count() > LETTERS && k > 0 {
            words.push(String::new());
        }
        let last = words.len() - 1;
        words[last] += &format!("{r}{next}");
    }
    // two lines have room; more rooms than that are counted
    if words.len() > 1 {
        let more = words.len() > 2;
        words.truncate(if way.is_some() { 1 } else { 2 });
        let last = words.len() - 1;
        let cut = words[last].trim_end_matches([',', ' ']).to_string();
        words[last] = if more || way.is_some() {
            cut + ", …"
        } else {
            cut
        };
    }
    if let Some(w) = way {
        let m = |x: Mm| format!("{:.0}", x / 1000.0);
        let with = [&m(w.length)[..], &m(w.far)];
        words.push(say::say(l, "{0} m of cable, farthest {1} m", &with));
    }
    Row {
        name: c.name.clone(),
        sort: c.sort,
        words,
    }
}

/// A board, or a part of a long one, with those that are the same.
struct Block {
    names: String,
    rows: Vec<Row>,
}

impl Block {
    fn wide(&self) -> Mm {
        let words = self.rows.iter().flat_map(|r| &r.words);
        let words = words.map(|w| WORDS + wide(w)).fold(0.0, Mm::max);
        words.max(wide(&self.names))
    }

    fn high(&self) -> Mm {
        HEAD + PITCH * self.rows.len() as f64
    }

    /// With its upper left corner at (x, y).
    fn draw(&self, p: &Project, (x, y): (Mm, Mm), d: &mut Drawing) {
        let text = |d: &mut Drawing, layer, x: Mm, y: Mm, t: &str| {
            let s = Shape::Text(at((from(x, t), y)), 100.0 * TALL, t.to_string());
            d.push(layer, None, s);
        };
        let line = |d: &mut Drawing, a, b| d.push(POWER, None, Shape::Line(at(a), at(b)));
        text(d, "A-ANNO", x, y - TALL, &self.names);
        let bar = x + 2.0;
        let last = y - HEAD - PITCH * (self.rows.len() as f64 - 1.0);
        line(d, (bar, y - 6.0), (bar, last));
        let ring = [(bar - 1.0, y - 7.5), (bar + 1.0, y - 7.5), (bar, y - 9.0)];
        d.push(POWER, None, Shape::Polygon(ring.map(at).to_vec()));
        text(
            d,
            "A-ANNO",
            bar + 3.0,
            y - 7.5,
            say::word(&p.language, "feed"),
        );
        for (k, r) in self.rows.iter().enumerate() {
            let y = y - HEAD - PITCH * k as f64;
            // what cuts it off
            let (a, b) = (bar + 5.0, bar + 8.0);
            line(d, (bar, y), (a, y));
            let cut = [(a, y - 1.0), (b, y - 1.0), (b, y + 1.0), (a, y + 1.0)];
            d.push(POWER, None, Shape::Polygon(cut.map(at).to_vec()));
            line(d, (a, y - 1.0), (b, y + 1.0));
            text(d, "A-ANNO", b + 3.0, y + 1.8, &r.name);
            let sort = match r.sort {
                Sort::Lights => "light",
                Sort::Sockets => "socket",
                Sort::Own => "power",
            };
            line(d, (b, y), (x + LONG - SIGN, y));
            for s in fitters::sign(sort, at((x + LONG, y)), SIGN * N) {
                d.push(fitters::layer(sort), None, s);
            }
            let up = LINE * (r.words.len() as f64 - 1.0) / 2.0;
            for (i, w) in r.words.iter().enumerate() {
                text(d, "A-ANNO", x + WORDS, y + up - LINE * i as f64, w);
            }
        }
    }
}

fn blocks(p: &Project, g: &Geometry, most: usize) -> Vec<Block> {
    let f = bimowl_power::circuits(p, g);
    let ways = bimowl_power::ways(p, g, &f);
    let mut all: Vec<(Vec<String>, Vec<Row>)> = Vec::new();
    for (b, ways) in f.boards.iter().zip(&ways) {
        let rows = b.circuits.iter().enumerate();
        let rows: Vec<Row> = rows.map(|(k, c)| row(p, &f, b, c, ways.get(k))).collect();
        let on = b.id.split('/').next().unwrap_or("");
        let name = match b.home {
            true => format!("{} ({on})", say::name(p, b.name())),
            false => format!("{} ({on})", say::word(&p.language, "common")),
        };
        match all.iter_mut().find(|x| x.1 == rows) {
            Some(x) => x.0.push(name),
            None => all.push((vec![name], rows)),
        }
    }
    let mut out = Vec::new();
    for (names, mut rows) in all {
        let shown = names[..names.len().min(3)].join(", ");
        let more = names.len().saturating_sub(3);
        let more = match more {
            0 => String::new(),
            n => format!(" + {n}"),
        };
        let mut names = say::say(&p.language, "Board {0}", &[&(shown + &more)]);
        while !rows.is_empty() {
            let rest = rows.split_off(rows.len().min(most));
            out.push(Block {
                names: names.clone(),
                rows,
            });
            names += if names.ends_with('…') { "" } else { " …" };
            rows = rest;
        }
    }
    out
}

/// The blocks of a sheet with their places.
type Page = Vec<((Mm, Mm), Block)>;

/// Every board as a diagram of one line, those with the same circuits once.
pub fn boards(p: &Project, g: &Geometry, largest: &Paper) -> Vec<(String, Drawing)> {
    let note = say::word(
        &p.language,
        "Not to scale. Boards that are the same are drawn once. Breakers and sizes of cables are for the electrician.",
    );
    let below = 3.0 * LINE;
    let mut best = None;
    for paper in Paper::ALL {
        if paper.size.0 > largest.size.0 {
            break;
        }
        let (w, h) = paper.room();
        let most = ((h - below - HEAD) / PITCH) as usize;
        let mut pages: Vec<Page> = Vec::new();
        let (mut x, mut y, mut column) = (Mm::MAX, 0.0, 0.0f64);
        for b in blocks(p, g, most.max(1)) {
            if y + b.high() > h - below || x == Mm::MAX {
                x = if x == Mm::MAX { x } else { x + column + GAP };
                (y, column) = (0.0, 0.0);
            }
            if x == Mm::MAX || x + b.wide() > w && x > 0.0 {
                pages.push(Vec::new());
                (x, y, column) = (0.0, 0.0, 0.0);
            }
            column = column.max(b.wide());
            let high = b.high();
            if let Some(page) = pages.last_mut() {
                page.push(((x, -y), b));
            }
            y += high + 4.0;
        }
        let fits = pages.len() <= 1;
        best = Some((paper, pages));
        if fits {
            break;
        }
    }
    let Some((paper, pages)) = best else {
        return Vec::new();
    };
    let title = say::say(&p.language, "{0} boards", &[&p.name]);
    let one = |(k, blocks): (usize, Page)| {
        let mut d = Drawing {
            title: title.clone(),
            language: p.language.clone(),
            paper,
            free: true,
            ..Drawing::default()
        };
        let mut low = 0.0f64;
        for (place, b) in &blocks {
            b.draw(p, *place, &mut d);
            low = low.min(place.1 - b.high());
        }
        let c = (from(0.0, note), low - LINE);
        let s = Shape::Text(at(c), 100.0 * TALL, note.to_string());
        d.push("A-ANNO", None, s);
        let (x0, y0, x1, y1) = d.bounds();
        let room = paper.room();
        if (x1 - x0) / N <= room.0 && (y1 - y0) / N <= room.1 {
            d.paper.scale = Some(N);
        }
        let name = match k {
            0 => "boards".to_string(),
            k => format!("boards-{}", k + 1),
        };
        (name, d)
    };
    pages.into_iter().enumerate().map(one).collect()
}

/// The plan of a level in words: what hangs on which circuit, room by room.
pub fn told(p: &Project, g: &Geometry, level: &str) -> Vec<String> {
    let f = bimowl_power::circuits(p, g);
    let mut rows: Vec<(usize, Vec<String>)> = Vec::new();
    for c in f.boards.iter().flat_map(|b| &b.circuits) {
        for r in c.rooms.iter().filter(|r| p.elements[**r].level == level) {
            let own = c.points.iter().map(|i| &f.points[*i]);
            let n: u32 = own.filter(|x| x.room == *r).map(|x| x.count).sum();
            let word = match (c.sort, n) {
                (Sort::Own, _) => c.of.and_then(|i| p.elements[i].type_name()),
                (Sort::Lights, 1) => Some("light"),
                (Sort::Lights, _) => Some("lights"),
                (Sort::Sockets, 1) => Some("socket"),
                (Sort::Sockets, _) => Some("sockets"),
            };
            let word = word.unwrap_or("fixed connection");
            let said = match c.sort {
                Sort::Own => format!("{} {word}", c.name),
                _ => format!("{} {n} {word}", c.name),
            };
            match rows.iter_mut().find(|x| x.0 == *r) {
                Some(x) => x.1.push(said),
                None => rows.push((*r, vec![said])),
            }
        }
    }
    for i in f.boards.iter().filter_map(|b| b.at) {
        let ElementData::Piece(x) = &p.elements[i].data else {
            continue;
        };
        let at = |r: &usize| p.elements[*r].name == x.room && p.elements[*r].level == level;
        if p.elements[i].level == level
            && let Some(x) = rows.iter_mut().find(|r| at(&r.0))
        {
            x.1.push("the board".into());
        }
    }
    if rows.is_empty() {
        return Vec::new();
    }
    rows.sort_by_key(|x| x.0);
    let mut out = vec![format!(
        "{level} power: {} rooms, dashed lines from switches to their lights",
        rows.len()
    )];
    let (count, most) = (rows.len(), tell::MOST - 1);
    let shown = if count > most { most - 1 } else { count };
    out.extend(
        rows[..shown]
            .iter()
            .map(|(r, all)| format!("{}: {}", p.elements[*r].name, tell::some(all))),
    );
    if shown < count {
        out.push(format!(
            "and {} more rooms: bimowl circuits <file|dir>",
            count - shown
        ));
    }
    out
}
