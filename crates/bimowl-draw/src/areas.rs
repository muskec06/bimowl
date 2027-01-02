// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The sheet of areas: each storey once with its parts numbered, what is built level by level and by use,
//! what counts for the floor ratio, and what one can own. The numbers are those of `areas`.

use crate::lists::{GAP, List, PAPER, ROW, Sheet, height, long, wide};
use crate::{Drawing, Paper, Shape, say, svg};
use bimowl_areas::ratio::{Counted, counted};
use bimowl_areas::sums::{self, Count};
use bimowl_areas::units::{Unit, Units, units};
use bimowl_areas::{Level, Part, What, areas, uses};
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Mm, Most, Point2, Project, room_group};
use bimowl_geom::poly::inside;
use bimowl_geom::{Geometry, Profile};
use bimowl_homes::{Home, Size, homes, measure};

/// A storey is drawn no larger than this on paper, in mm.
const STOREY: (Mm, Mm) = (185.0, 105.0);
/// Under a heading, and rows that stay with the head of a table.
const HEADING: Mm = 7.0;
const TOGETHER: usize = 4;

/// Whether a set has the sheet: the model says what counts, what one can own, how the pit is dug, or how many cars
/// and trees are asked.
pub fn asked(p: &Project) -> bool {
    let sums = p.site.pit.is_some() || !p.quotas.is_empty();
    sums || !p.ratio.is_empty() || !p.units.is_empty() || p.shares.is_some()
}

/// `None` where nothing is built.
pub fn list(p: &Project, g: &Geometry) -> Option<List> {
    let homes = homes(p, g);
    let sizes = measure(p, g, &homes);
    let levels = areas(p, g, &homes);
    if levels.is_empty() {
        return None;
    }
    let homes: Vec<(Home, Size)> = homes.into_iter().zip(sizes).collect();
    let storeys = alike(&levels);
    let drawn: Vec<Storey> = (storeys.iter().filter(|s| !s[0].parts.is_empty()))
        .map(|s| Storey::of(p, g, s))
        .collect();
    let fits = |n: &f64| {
        let small = |s: &Storey| s.wide() / n <= STOREY.0 && s.high() / n <= STOREY.1;
        drawn.iter().all(small)
    };
    let last = svg::SCALES[svg::SCALES.len() - 1];
    let n = svg::SCALES.into_iter().find(fits).unwrap_or(last);
    let mut f = Flow {
        p,
        n,
        sheet: Sheet::new(p, "areas", n),
        done: Vec::new(),
        x: 0.0,
        y: 0.0,
        wide: 0.0,
    };
    for s in &drawn {
        f.storey(s);
    }
    f.table("Built, by level", &by_level(p, &storeys));
    f.table("Built, by use", &by_use(p, &levels));
    if let Some(c) = counted(p, &levels, &homes) {
        f.table("Floor ratio", &by_ratio(p, &c));
    }
    let three = by_sums(p, g, &levels, &homes);
    if three.len() > 1 {
        f.table("Earth, cars and trees", &three);
    }
    let u = units(p, g, &levels, &homes);
    if !u.list.is_empty() {
        f.table("What one can own", &by_unit(p, &u));
        if let Some((of, by)) = p.shares {
            let by = say::word(&p.language, by.word());
            let t = "Shares {0} by {1}: a proposal by area.";
            f.line(&say::say(&p.language, t, &[&of.to_string(), by]));
        }
    }
    f.line(say::word(
        &p.language,
        "m2 to the outside of outer walls and to the middle of walls between two.",
    ));
    Some(List {
        name: "areas".into(),
        sheets: f.end(),
        csv: String::new(),
    })
}

/// Levels next to each other that are the same.
fn alike(levels: &[Level]) -> Vec<Vec<&Level>> {
    let same = |a: &Level, b: &Level| {
        let near = |x: f64, y: f64| (x - y).abs() < 0.05;
        let part = |(x, y): (&Part, &Part)| {
            (x.what, &x.name, &x.usage, &x.outlines) == (y.what, &y.name, &y.usage, &y.outlines)
                && near(x.gross, y.gross)
        };
        near(a.roofed, b.roofed)
            && near(a.open, b.open)
            && a.parts.len() == b.parts.len()
            && a.parts.iter().zip(&b.parts).all(part)
    };
    let mut out: Vec<Vec<&Level>> = Vec::new();
    for l in levels {
        match out.last_mut() {
            Some(v) if same(v[0], l) => v.push(l),
            _ => out.push(vec![l]),
        }
    }
    out
}

fn names(p: &Project, of: &[&Level]) -> String {
    let all: Vec<&str> = of.iter().map(|l| l.name.as_str()).collect();
    p.level_ranges(&all)
}

pub(crate) fn number(p: &Project, v: f64, digits: usize) -> String {
    // the sum of nothing is -0
    say::decimal(&p.language, format!("{:.digits$}", v + 0.0))
}

fn m2(p: &Project, v: f64) -> String {
    number(p, v, 1)
}

/// The use of a part, and `balconies` or `no name` as rows call them.
fn called(p: &Project, usage: &str) -> String {
    match usage {
        "home" => say::word(&p.language, "homes").to_string(),
        "shaft" => say::word(&p.language, "shaft").to_string(),
        "ramp" => say::word(&p.language, "ramp").to_string(),
        "balcony" => say::word(&p.language, "balconies").to_string(),
        w => say::usage(p, w),
    }
}

/// How far to the right the middle of a text stands that begins at the edge.
pub(crate) fn half(t: &str) -> Mm {
    wide(t) / 2.0
}

/// Rows of a table, the first one its head.
type Rows = Vec<Vec<String>>;

fn head(p: &Project, all: &[&'static str]) -> Vec<String> {
    all.iter()
        .map(|w| say::word(&p.language, w).to_string())
        .collect()
}

fn by_level(p: &Project, storeys: &[Vec<&Level>]) -> Rows {
    let of = ["level", "number", "m2 each", "under a roof", "balconies"];
    let mut rows = vec![head(p, &of)];
    for s in storeys {
        let l = s[0];
        rows.push(vec![
            names(p, s),
            s.len().to_string(),
            m2(p, l.built()),
            m2(p, l.roofed),
            m2(p, l.open),
        ]);
    }
    let sum =
        |f: fn(&Level) -> f64| -> String { m2(p, storeys.iter().flatten().map(|l| f(l)).sum()) };
    rows.push(vec![
        say::word(&p.language, "in all").into(),
        storeys.iter().map(Vec::len).sum::<usize>().to_string(),
        sum(Level::built),
        sum(|l| l.roofed),
        sum(|l| l.open),
    ]);
    rows
}

fn by_use(p: &Project, levels: &[Level]) -> Rows {
    let mut rows = vec![head(p, &["use", "number", "m2"])];
    for (w, a, n) in uses(levels) {
        rows.push(vec![called(p, w), n.to_string(), m2(p, a)]);
    }
    let sum = |f: fn(&Level) -> f64| -> f64 { levels.iter().map(f).sum() };
    for (w, a) in [
        ("balconies", sum(|l| l.open)),
        ("no name", sum(Level::nameless)),
    ] {
        if a >= 0.05 {
            let w = say::word(&p.language, w).to_string();
            rows.push(vec![w, String::new(), m2(p, a)]);
        }
    }
    let all = say::word(&p.language, "in all").to_string();
    rows.push(vec![all, String::new(), m2(p, sum(Level::built))]);
    rows
}

fn by_ratio(p: &Project, c: &Counted) -> Rows {
    let word = |w: &'static str| say::word(&p.language, w).to_string();
    let mut rows = vec![head(p, &["what", "m2", "rule"])];
    rows.push(vec![
        word("all that is built"),
        m2(p, c.built),
        String::new(),
    ]);
    for x in &c.left {
        let r = &p.ratio[x.line];
        let what: Vec<String> = r.what.iter().map(|w| called(p, w)).collect();
        // of a long list only the first
        let mut said = what[..what.len().min(4)].join(", ");
        if what.len() > 4 {
            said += " …";
        }
        if r.below {
            said = say::say(&p.language, "{0} below ground", &[&said]);
        }
        let most = match r.most {
            Some(Most::Area(a)) => Some(say::say(
                &p.language,
                "{0}, at most {1} m2",
                &[&said, &a.to_string()],
            )),
            Some(Most::Share(a)) => Some(say::say(
                &p.language,
                "{0}, at most {1}% of a home",
                &[&said, &a.to_string()],
            )),
            None => None,
        };
        let by = r.by.clone().unwrap_or_default();
        let out = format!("-{}", m2(p, x.out));
        rows.push(vec![most.unwrap_or(said), out, by]);
    }
    if let Some(m) = c.most.filter(|_| c.over() > 0.05) {
        let line = p.ratio.iter().find(|r| r.what.is_empty());
        let by = line.and_then(|r| r.by.clone()).unwrap_or_default();
        let t = say::say(&p.language, "more than {0} in all", &[&m2(p, m)]);
        rows.push(vec![t, m2(p, c.over()), by]);
    }
    rows.push(vec![word("counts"), m2(p, c.counts), String::new()]);
    if let Some((a, b)) = p.plot() {
        let plot = (b.x - a.x) * (b.y - a.y) / 1e6;
        rows.push(vec![word("plot"), m2(p, plot), String::new()]);
        let ratio = number(p, c.counts / plot, 2);
        rows.push(vec![word("floor ratio"), ratio, String::new()]);
    }
    rows
}

/// Only its head where no line of the model asks for one of them.
fn by_sums(p: &Project, g: &Geometry, levels: &[Level], homes: &[(Home, Size)]) -> Rows {
    let mut rows = vec![head(p, &["what", "how much", "rule"])];
    let mut put = |what: &'static str, n: String, by: Option<&String>| {
        let what = say::word(&p.language, what).to_string();
        rows.push(vec![what, n, by.cloned().unwrap_or_default()]);
    };
    if let Some(x) = sums::dug(p, g) {
        let m3 = |v: f64| format!("{} m3", number(p, v, 1));
        put("earth dug", m3(x.cut), None);
        put("filled back", m3(x.back), None);
        put("carried away", m3(x.away()), None);
    }
    let by = |c: &Count| (c.lines.iter()).find_map(|l| p.quotas[l.0].by.as_ref());
    if let Some(c) = sums::cars(p, g, levels, homes) {
        put("cars asked", c.asked().to_string(), by(&c));
        put("bays", c.there.to_string(), None);
    }
    if let Some(c) = sums::trees(p, g) {
        put("trees asked", c.asked().to_string(), by(&c));
        put("trees", c.there.to_string(), None);
    }
    rows
}

fn by_unit(p: &Project, u: &Units) -> Rows {
    let with = u.list.iter().any(|x| x.with.1 > 0.0);
    let mut of = vec!["unit", "use", "net", "gross", "balconies"];
    if with {
        of.push("goes with it");
    }
    of.extend(["part of the common", "in all"]);
    let mut rows = vec![head(p, &of)];
    if let Some((n, _)) = p.shares {
        let t = say::say(&p.language, "share of {0}", &[&n.to_string()]);
        rows[0].push(t);
    }
    let mut put = |first: [String; 2], x: &Unit, all: f64, share: u32| {
        let mut r = first.to_vec();
        r.extend([x.net, x.gross, x.open].map(|a| m2(p, a)));
        if with {
            r.push(m2(p, x.with.1));
        }
        r.extend([x.common, all].map(|a| m2(p, a)));
        r.extend(p.shares.map(|_| share.to_string()));
        rows.push(r);
    };
    let mut sum = Unit::default();
    for x in &u.list {
        let usage = match x.usage.as_str() {
            "home" => say::word(&p.language, "home").to_string(),
            w => say::usage(p, w),
        };
        put([x.id.clone(), usage], x, x.all(), x.share);
        sum.net += x.net;
        sum.gross += x.gross;
        sum.open += x.open;
        sum.with.1 += x.with.1;
        sum.common += x.common;
        sum.share += x.share;
    }
    let first = [say::word(&p.language, "in all").into(), String::new()];
    put(first, &sum, sum.all(), sum.share);
    rows
}

/// A storey to draw.
struct Storey<'a> {
    title: String,
    parts: &'a [Part],
    /// Walls and columns, and balconies.
    solid: Vec<Shape>,
    open: Vec<Vec<Point2>>,
    /// The box round all of it.
    low: Point2,
    top: Point2,
}

impl<'a> Storey<'a> {
    fn of(p: &Project, g: &Geometry, levels: &[&'a Level]) -> Storey<'a> {
        let (mut solid, mut open) = (Vec::new(), Vec::new());
        for (i, e) in p.numbered_on(&levels[0].name) {
            let airy = match &e.data {
                ElementData::Wall(_) | ElementData::Column(_) => false,
                ElementData::Slab(s) if s.balcony => true,
                ElementData::Space(s) if room_group(&s.usage) == Some("out") => {
                    if bimowl_geom::furniture::in_garden(p, &g.items, i).is_some() {
                        continue;
                    }
                    true
                }
                _ => continue,
            };
            for s in &g.items[i].solids {
                match &s.profile {
                    Profile::Polygon { outer, .. } if airy => open.push(outer.clone()),
                    Profile::Polygon { outer, .. } => solid.push(Shape::Polygon(outer.clone())),
                    Profile::Circle { center, radius } => {
                        solid.push(Shape::Circle(*center, *radius));
                    }
                }
            }
        }
        let mut s = Storey {
            title: names(p, levels),
            parts: &levels[0].parts,
            solid,
            open,
            low: Point2::new(f64::MAX, f64::MAX),
            top: Point2::new(f64::MIN, f64::MIN),
        };
        let rings = s.solid.iter().filter_map(|x| match x {
            Shape::Polygon(v) => Some(v),
            _ => None,
        });
        let rings = rings.chain(&s.open);
        for q in (rings.chain(s.parts.iter().flat_map(|x| &x.outlines))).flatten() {
            s.low = Point2::new(s.low.x.min(q.x), s.low.y.min(q.y));
            s.top = Point2::new(s.top.x.max(q.x), s.top.y.max(q.y));
        }
        s
    }

    fn wide(&self) -> Mm {
        self.top.x - self.low.x
    }

    fn high(&self) -> Mm {
        self.top.y - self.low.y
    }
}

fn area(v: &[Point2]) -> f64 {
    let two: f64 = (0..v.len())
        .map(|i| (v[i], v[(i + 1) % v.len()]))
        .map(|(a, b)| a.x * b.y - b.x * a.y)
        .sum();
    two.abs() / 2.0
}

/// Whether a line comes into the box round `q` that reaches `w` and `h` to each side.
fn touches((a, b): (Point2, Point2), q: Point2, (w, h): (Mm, Mm)) -> bool {
    // cut the line to the box, side by side
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    let d = (b.x - a.x, b.y - a.y);
    for (s, v, r) in [(a.x - q.x, d.0, w), (a.y - q.y, d.1, h)] {
        if v.abs() < 1e-9 {
            if s.abs() >= r {
                return false;
            }
            continue;
        }
        let (x, y) = ((-r - s) / v, (r - s) / v);
        from = from.max(x.min(y));
        to = to.min(x.max(y));
    }
    from < to
}

/// The place in `ring` for a text so large, farthest from the lines of all parts and walls; `None` if there is none.
fn place(
    ring: &[Point2],
    (all, walls): (&[&[Point2]], &[&[Point2]]),
    (w, h): (Mm, Mm),
) -> Option<Point2> {
    const STEPS: usize = 24;
    let xs = ring.iter().map(|q| q.x);
    let ys = ring.iter().map(|q| q.y);
    let (x0, x1) = (
        xs.clone().fold(f64::MAX, f64::min),
        xs.fold(f64::MIN, f64::max),
    );
    let (y0, y1) = (
        ys.clone().fold(f64::MAX, f64::min),
        ys.fold(f64::MIN, f64::max),
    );
    let edges = |v: &'_ [Point2]| -> Vec<(Point2, Point2)> {
        (0..v.len()).map(|i| (v[i], v[(i + 1) % v.len()])).collect()
    };
    let lines: Vec<(Point2, Point2)> = all.iter().chain(walls).flat_map(|v| edges(v)).collect();
    let size = area(ring);
    let smaller: Vec<&&[Point2]> = all.iter().filter(|v| area(v) < size - 1.0).collect();
    let mut best: Option<(f64, Point2)> = None;
    for i in 1..STEPS {
        for k in 1..STEPS {
            let part = |a: Mm, b: Mm, i: usize| a + (b - a) * i as f64 / STEPS as f64;
            let q = Point2::new(part(x0, x1, i), part(y0, y1, k));
            if !inside(q, ring) || smaller.iter().any(|v| inside(q, v)) {
                continue;
            }
            // how much larger the text could be; near the middle where that is the same
            let free = |by: f64| !lines.iter().any(|l| touches(*l, q, (w * by, h * by)));
            let by = [1.0, 1.5, 2.0, 3.0, 4.0]
                .into_iter()
                .take_while(|by| free(*by));
            let Some(by) = by.last() else { continue };
            let off = (q.x - (x0 + x1) / 2.0).hypotenuse(q.y - (y0 + y1) / 2.0);
            let good = by - off / (x1 - x0 + y1 - y0);
            if best.is_none_or(|b| good > b.0 + 1e-9) {
                best = Some((good, q));
            }
        }
    }
    best.map(|b| b.1)
}

/// Blocks one under another, then beside each other, then on the next sheet.
struct Flow<'a> {
    p: &'a Project,
    n: f64,
    sheet: Sheet,
    done: Vec<Drawing>,
    /// The upper left corner of what is free in the column, and how wide the column is.
    x: Mm,
    y: Mm,
    wide: Mm,
}

impl Flow<'_> {
    fn left(&self) -> Mm {
        PAPER.1 + self.y
    }

    /// Makes room for a block and says where its upper left corner is.
    fn room(&mut self, (w, h): (Mm, Mm)) -> (Mm, Mm) {
        if self.y < 0.0 && h > self.left() {
            (self.x, self.y, self.wide) = (self.x + self.wide + GAP, 0.0, 0.0);
        }
        if self.x > 0.0 && self.x + w > PAPER.0 {
            let new = Sheet::new(self.p, "areas", self.n);
            let old = std::mem::replace(&mut self.sheet, new);
            self.done.push(old.d);
            (self.x, self.y, self.wide) = (0.0, 0.0, 0.0);
        }
        self.wide = self.wide.max(w);
        let at = (self.x, self.y);
        self.y -= h;
        at
    }

    fn end(mut self) -> Vec<Drawing> {
        self.done.push(self.sheet.d);
        for d in &mut self.done {
            d.paper = Paper {
                scale: Some(self.n),
                ..Paper::default()
            };
        }
        self.done
    }

    /// A text of its own under what is there.
    fn line(&mut self, t: &str) {
        let (x, y) = self.room((long(t), ROW));
        self.sheet.text((x + half(t), y), t);
    }

    /// A table under its heading, in pieces where it is too long.
    fn table(&mut self, title: &'static str, rows: &Rows) {
        let title = say::word(&self.p.language, title);
        self.rows(title, rows);
    }

    fn rows(&mut self, title: &str, rows: &Rows) {
        let columns = rows[0].len();
        let widths: Vec<Mm> = (0..columns)
            .map(|i| rows.iter().map(|r| long(&r[i])).fold(0.0, Mm::max) + 4.0)
            .collect();
        let wide = widths.iter().sum::<Mm>().max(long(title));
        let cells =
            |r: &Vec<String>| -> Vec<Vec<String>> { r.iter().map(|c| vec![c.clone()]).collect() };
        let mut rest = &rows[1..];
        while !rest.is_empty() {
            let first = HEADING + ROW * (1 + rest.len().min(TOGETHER)) as f64;
            let free = match self.y < 0.0 && first > self.left() {
                true => PAPER.1,
                false => self.left(),
            };
            let n = (((free - HEADING) / ROW) as usize - 1).min(rest.len());
            let mut part = vec![cells(&rows[0])];
            part.extend(rest[..n].iter().map(cells));
            let high: Mm = HEADING + part.iter().map(|r| height(r)).sum::<Mm>();
            let (x, y) = self.room((wide, high));
            self.sheet.text((x + half(title), y - 3.0), title);
            self.sheet.table((x, y - HEADING), &widths, &part);
            self.y -= GAP;
            rest = &rest[n..];
        }
    }

    /// The storey with its numbers, and the table that says what they are.
    fn storey(&mut self, s: &Storey) {
        let n = self.n;
        let (w, h) = (s.wide() / n, s.high() / n);
        let (x, y) = self.room((w.max(long(&s.title)), HEADING + h));
        self.sheet.text((x + half(&s.title), y - 3.0), &s.title);
        let foot = y - HEADING - h;
        let to = |q: &Point2| Point2::new(q.x - s.low.x + x * n, q.y - s.low.y + foot * n);
        let ring = |v: &[Point2]| Shape::Polygon(v.iter().map(to).collect());
        let d = &mut self.sheet.d;
        for v in &s.open {
            d.push("A-OPNG", None, ring(v));
        }
        for v in &s.solid {
            let v = match v {
                Shape::Polygon(v) => ring(v),
                Shape::Circle(c, r) => Shape::Circle(to(c), *r),
                _ => continue,
            };
            d.push("A-WALL-PRJ", None, v);
        }
        let all: Vec<&[Point2]> = (s.parts.iter())
            .flat_map(|x| x.outlines.iter().map(Vec::as_slice))
            .collect();
        for v in &all {
            d.push("A-AREA", None, ring(v));
        }
        let walls: Vec<&[Point2]> = (s.solid.iter())
            .filter_map(|x| match x {
                Shape::Polygon(v) => Some(v.as_slice()),
                _ => None,
            })
            .collect();
        // off the walls where there is room
        let free = |v: &[Point2], size| {
            place(v, (&all, &walls), size).or_else(|| place(v, (&all, &[]), size))
        };
        let mut rows = vec![head(self.p, &["no.", "name", "use", "m2"])];
        for (i, part) in s.parts.iter().enumerate() {
            let no = (i + 1).to_string();
            let size = m2(self.p, part.gross);
            let label = say::say(&self.p.language, "{0} m2", &[&size]);
            // a stair is called as its use is
            let name = match part.what {
                What::Home | What::Room | What::Lift | What::Shaft => say::name(self.p, &part.name),
                What::Stairs | What::Ramp => String::new(),
            };
            let usage = match part.what {
                What::Home => say::word(&self.p.language, "home").to_string(),
                _ => called(self.p, &part.usage),
            };
            rows.push(vec![no.clone(), name, usage, size]);
            let Some(v) = part
                .outlines
                .iter()
                .max_by(|a, b| area(a).total_cmp(&area(b)))
            else {
                continue;
            };
            let both = (long(&label) / 2.0 * n, 0.9 * ROW * n);
            let one = (long(&no) / 2.0 * n, ROW / 3.0 * n);
            if let Some(q) = free(v, both) {
                let q = to(&q);
                let by = 0.4 * ROW;
                self.sheet.text((q.x / n, q.y / n + by), &no);
                self.sheet.text((q.x / n, q.y / n - by), &label);
                continue;
            }
            // too small for a text: over its lines
            let q = to(&free(v, one).unwrap_or_else(|| {
                let sum = v.iter().fold((0.0, 0.0), |s, q| (s.0 + q.x, s.1 + q.y));
                Point2::new(sum.0 / v.len() as f64, sum.1 / v.len() as f64)
            }));
            self.sheet.text((q.x / n, q.y / n), &no);
        }
        self.y -= GAP / 2.0;
        self.rows(&s.title, &rows);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lists::TALL;
    use bimowl_core::resolve::{FsLoader, load_sources};

    /// What the sheets say, and where.
    fn texts(model: &str) -> Vec<Vec<(Point2, String)>> {
        let path = format!(
            "{}/../../examples/{model}/main.bimowl",
            env!("CARGO_MANIFEST_DIR")
        );
        let p = load_sources(&path, &FsLoader).project.expect("an example");
        let g = bimowl_geom::build(&p);
        let of = |d: &Drawing| -> Vec<(Point2, String)> {
            let all = d.prims.iter().filter_map(|x| match &x.shape {
                Shape::Text(q, _, t) => Some((
                    Point2::new(q.x / svg::scale(d), q.y / svg::scale(d)),
                    t.clone(),
                )),
                _ => None,
            });
            all.collect()
        };
        list(&p, &g)
            .expect("something built")
            .sheets
            .iter()
            .map(of)
            .collect()
    }

    #[test]
    fn texts_do_not_run_into_each_other() {
        for model in ["residential-6", "tower-30", "villa"] {
            for sheet in texts(model) {
                for (i, a) in sheet.iter().enumerate() {
                    for b in &sheet[..i] {
                        let wide = 0.23 * TALL * (a.1.chars().count() + b.1.chars().count()) as f64;
                        let (x, y) = ((a.0.x - b.0.x).abs(), (a.0.y - b.0.y).abs());
                        assert!(x >= wide || y >= TALL, "{model}: {a:?} {b:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn numbers_are_those_of_areas() {
        let all: Vec<String> = texts("residential-6")
            .into_iter()
            .flatten()
            .map(|t| t.1)
            .collect();
        let has = |t: &str| all.iter().any(|x| x == t);
        for t in [
            "2163.3",
            "1965.5",
            "2.24",
            "73.5 m2",
            "L01..L05",
            "share of 1000",
            "1000",
        ] {
            assert!(has(t), "{t}");
        }
    }
}
