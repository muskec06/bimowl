// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Coloured plans for a brochure: floors by use or by finish, soft shadows, furniture seen from
//! above, names and areas where nothing stands, a legend. An SVG sheet of its own; the technical
//! plan ([`crate::plan`]) gives walls, doors and windows, so both show the same building.

use crate::svg::{SCALES, SHEET, esc, f};
use crate::{CUT, Drawing, Shape, area, circle_points, outline, outside, plan, sales, symbols};
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Finish, Kind, LANGUAGES, Mm, Point2, Project};
use bimowl_geom::poly::{covers, inside};
use bimowl_geom::site::{Body, WATER};
use bimowl_geom::{Geometry, Item, Profile, doors, furniture};
use bimowl_homes::{Home, Size};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

const PALETTES: &str = include_str!("../../../assets/palettes.txt");
const ROOMS: &str = include_str!("../../../assets/rooms.txt");

/// Paper (mm): the edge, and the column of title and legend on the right.
pub(crate) const EDGE: f64 = 14.0;
pub(crate) const SIDE: f64 = 70.0;
/// Names and areas in paper mm, and what a letter takes of its height.
const NAME: f64 = 3.6;
/// Tints of homes in a palette.
const TINTS: usize = 8;
const SMALL: f64 = 0.76;
const LETTER: f64 = 0.56;
/// Free paper round a text.
const CLEAR: f64 = 1.3;
/// Where shadows fall, in model mm.
const FALL: (Mm, Mm) = (70.0, -90.0);

/// Colours of one palette, as `rrggbb`.
#[derive(Debug, Clone, PartialEq)]
pub struct Palette {
    pub name: &'static str,
    colours: BTreeMap<(&'static str, &'static str), &'static str>,
}

impl Palette {
    fn get(&self, sort: &str, word: &str) -> &'static str {
        let find = |k: (&str, &str)| {
            let mut all = self.colours.iter();
            all.find(|(x, _)| **x == k).map(|x| *x.1)
        };
        let other = || find((sort, "other"));
        find((sort, word)).or_else(other).unwrap_or("cccccc")
    }

    pub fn sheet(&self, word: &str) -> &'static str {
        self.get("", word)
    }
}

/// The palettes of assets/palettes.txt, the first one is the usual one.
pub fn palettes() -> Vec<Palette> {
    let mut out: Vec<Palette> = Vec::new();
    for l in PALETTES.lines().filter(|l| !l.starts_with('#')) {
        let w: Vec<&'static str> = l.split_whitespace().collect();
        match (w[..].first(), out.last_mut()) {
            (Some(&"palette"), _) => out.push(Palette {
                name: w[1],
                colours: BTreeMap::new(),
            }),
            (Some(_), Some(p)) => {
                let key = if w.len() == 3 {
                    (w[0], w[1])
                } else {
                    ("", w[0])
                };
                p.colours.insert(key, w[w.len() - 1]);
            }
            _ => {}
        }
    }
    out
}

/// What colours the floors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum By {
    Use,
    Finish,
    /// Each home in a tint of its own.
    Home,
}

/// Group and name of a word of assets/rooms.txt.
pub(crate) fn word(key: &str, language: &str) -> Option<(&'static str, &'static str)> {
    let col = LANGUAGES.iter().position(|l| *l == language).unwrap_or(0);
    let mut rows = ROOMS.lines().filter(|l| !l.starts_with('#'));
    rows.find_map(|l| {
        let mut w = l.split('|').map(str::trim);
        (w.next()? == key).then_some(())?;
        let group = w.next()?;
        Some((group, w.nth(col)?))
    })
}

/// The colour of a use: that of its group, a little darker for each other use of the project in the
/// group, so that a hall is not a corridor and every level shows the same.
fn shade(p: &Project, pal: &Palette, usage: &str) -> String {
    let group = |u: &str| word(u, "").map_or("other", |w| w.0);
    let own = group(usage);
    let uses = p.elements.iter().filter_map(|e| match &e.data {
        ElementData::Space(s) => Some(s.usage.as_str()),
        _ => None,
    });
    let uses: BTreeSet<&str> = uses.filter(|u| group(u) == own).collect();
    let k = uses.iter().position(|u| *u == usage).unwrap_or(0).min(4);
    let part = |c: &str, i: usize| f64::from(u8::from_str_radix(&c[i..i + 2], 16).unwrap_or(0));
    let (a, b) = (pal.get("room", own), pal.sheet("line"));
    let mix = |i: usize| part(a, i) + (part(b, i) - part(a, i)) * 0.14 * k as f64;
    hex([0, 2, 4].map(|i| mix(i).round() as u8))
}

/// What a plan calls a word that nobody translated.
fn plain(w: &str) -> String {
    let w = w.replace('-', " ");
    let mut c = w.chars();
    let first = c.next().map(|x| x.to_uppercase().to_string());
    first.unwrap_or_default() + c.as_str()
}

/// What the author calls a use, or its name in the language of the project.
pub fn called(p: &Project, usage: &str) -> String {
    let own = p.labels.iter().find(|l| l.0 == usage).map(|l| l.1.clone());
    let known = || word(usage, &p.language).map(|w| w.1.to_string());
    own.or_else(known).unwrap_or_else(|| plain(usage))
}

/// m2 with one decimal, as the language writes it.
/// A word of the sheets, such as `@net`, in the language of the model.
pub fn called_in(p: &Project, key: &str) -> String {
    word(key, &p.language).map_or(key, |x| x.1).to_string()
}

pub(crate) fn square(p: &Project, mm2: f64) -> String {
    let s = format!("{:.1}", mm2 / 1e6);
    let s = s.strip_suffix(".0").map_or(s.clone(), str::to_string);
    match p.language.as_str() {
        "tr" | "de" => format!("{} m²", s.replace('.', ",")),
        _ => format!("{s} m²"),
    }
}

struct Room<'a> {
    /// Its place in `Project::elements`.
    at: usize,
    id: String,
    usage: &'a str,
    /// Number behind its name, when a level has several of a use.
    number: String,
    ring: &'a [Point2],
    /// Of the rooms that stand in it.
    holes: &'a [Vec<Point2>],
    /// Between its walls, in mm².
    net: f64,
    /// Holds other rooms: a flat.
    whole: bool,
}

impl Room<'_> {
    fn area(&self) -> f64 {
        area(self.ring).abs()
    }
}

fn rooms<'a>(p: &'a Project, on: &[(usize, &'a Item)]) -> Vec<Room<'a>> {
    let of = on.iter().filter_map(|(i, it)| {
        let e = &p.elements[*i];
        let ElementData::Space(s) = &e.data else {
            return None;
        };
        let ring = outline(&it.solids.first()?.profile)?;
        let end = e.name.rsplit(['-', '.']).next().unwrap_or_default();
        let digits = !end.is_empty() && end.chars().all(|c| c.is_ascii_digit());
        // `A-1.C-2` is a place, not a number
        let own = !crate::auto_name(&e.name) && end != e.name;
        Some(Room {
            at: *i,
            id: it.id.to_string(),
            usage: &s.usage,
            number: if digits && own {
                end.to_string()
            } else {
                String::new()
            },
            ring,
            holes: bimowl_geom::hollow::holes(it),
            net: it.solids.first()?.profile.area(),
            whole: false,
        })
    });
    let mut out: Vec<Room> = of.collect();
    for i in 0..out.len() {
        let a = &out[i];
        let whole = out.iter().enumerate().any(|(j, b)| {
            // one that stands in a larger room does not make that a sum of rooms
            let stands = a.holes.iter().any(|h| h[..] == *b.ring);
            j != i && !stands && b.area() < a.area() * 0.999 && covers(a.ring, b.ring)
        });
        let alone = out.iter().filter(|b| b.usage == a.usage).count() == 1;
        out[i].whole = whole;
        if alone {
            out[i].number.clear();
        }
    }
    out
}

/// Two convex outlines are at least `m` apart.
fn apart(a: &[Point2], b: &[Point2], m: Mm) -> bool {
    let split = |a: &[Point2], b: &[Point2]| {
        (0..a.len()).any(|i| {
            let (p, q) = (a[i], a[(i + 1) % a.len()]);
            let l = (q.x - p.x).hypotenuse(q.y - p.y);
            if l < 1e-6 {
                return false;
            }
            let n = Point2::new((q.y - p.y) / l, (p.x - q.x) / l);
            let to = |r: &[Point2]| {
                let d = r.iter().map(|c| c.x * n.x + c.y * n.y);
                d.fold((Mm::MAX, Mm::MIN), |(x, y), v| (x.min(v), y.max(v)))
            };
            let (s, t) = (to(a), to(b));
            t.0 - s.1 >= m || s.0 - t.1 >= m
        })
    };
    split(a, b) || split(b, a)
}

fn boxed(c: Point2, w: Mm, h: Mm) -> Vec<Point2> {
    [(-w, -h), (w, -h), (w, h), (-w, h)]
        .map(|(x, y)| Point2::new(c.x + x / 2.0, c.y + y / 2.0))
        .to_vec()
}

/// A name with its area below, on the plan.
struct Label {
    at: Point2,
    lines: Vec<(String, f64)>,
}

fn line_height(h: f64) -> f64 {
    h * 1.45
}

/// Paper size of some lines of text.
fn paper(lines: &[(String, f64)]) -> (f64, f64) {
    let w = lines
        .iter()
        .map(|(t, h)| t.chars().count() as f64 * h * LETTER);
    let h: f64 = lines.iter().map(|l| line_height(l.1)).sum();
    (w.fold(0.0, f64::max), h)
}

/// The place for a room's name nearest its middle where nothing stands; the text shrinks before it
/// covers something. `None`: no room for it at all.
fn place(
    p: &Project,
    r: &Room,
    (busy, rugs): (&[Vec<Point2>], &[Vec<Point2>]),
    n: f64,
) -> Option<Label> {
    let name = match r.number.is_empty() {
        true => called(p, r.usage),
        false => format!("{} {}", called(p, r.usage), r.number),
    };
    let size = square(p, r.net);
    let ways = [1.0, 0.85, 0.7, 0.58].map(|k| {
        let two = vec![(name.clone(), NAME * k), (size.clone(), NAME * SMALL * k)];
        let one = vec![(format!("{name}  {size}"), NAME * SMALL * k)];
        [two, one]
    });
    seat(r.ring, ways.as_flattened(), (busy, rugs), n)
}

/// The place nearest the middle of a room for the first of some texts that fits.
fn seat(
    ring: &[Point2],
    ways: &[Vec<(String, f64)>],
    (busy, rugs): (&[Vec<Point2>], &[Vec<Point2>]),
    n: f64,
) -> Option<Label> {
    let c = crate::centroid(ring);
    let (mut lo, mut hi) = (c, c);
    for q in ring {
        lo = Point2::new(lo.x.min(q.x), lo.y.min(q.y));
        hi = Point2::new(hi.x.max(q.x), hi.y.max(q.y));
    }
    let step = ((hi.x - lo.x).max(hi.y - lo.y) / 60.0).max(50.0);
    let near = |b: &&Vec<Point2>| {
        let x = b.iter().map(|q| q.x);
        let y = b.iter().map(|q| q.y);
        x.clone().fold(Mm::MIN, Mm::max) > lo.x
            && x.fold(Mm::MAX, Mm::min) < hi.x
            && y.clone().fold(Mm::MIN, Mm::max) > lo.y
            && y.fold(Mm::MAX, Mm::min) < hi.y
    };
    let busy: Vec<&Vec<Point2>> = busy.iter().filter(near).collect();
    let rugs: Vec<&Vec<Point2>> = rugs.iter().filter(near).collect();
    let mut spots = vec![c];
    let (nx, ny) = (((hi.x - lo.x) / step) as i32, ((hi.y - lo.y) / step) as i32);
    for i in 0..=nx {
        for j in 0..=ny {
            let at = (lo.x + f64::from(i) * step, lo.y + f64::from(j) * step);
            spots.push(Point2::new(at.0, at.1));
        }
    }
    let far = |q: &Point2| (q.x - c.x).hypotenuse(q.y - c.y);
    spots.sort_by(|a, b| far(a).total_cmp(&far(b)));
    for lines in ways {
        // on a rug only where nothing else is free
        for rugs in [&rugs[..], &[]] {
            let (w, h) = paper(lines);
            let free = |q: &&Point2| {
                let b = boxed(**q, w * n, h * n);
                let wide = boxed(**q, (w + 2.0 * CLEAR) * n, (h + 2.0 * CLEAR) * n);
                wide.iter().all(|x| inside(*x, ring))
                    && busy.iter().chain(rugs).all(|o| apart(&b, o, CLEAR * n))
            };
            if let Some(at) = spots.iter().find(free) {
                let lines = lines.clone();
                return Some(Label { at: *at, lines });
            }
        }
    }
    None
}

/// What stands on the paper beside and over the plan; lengths in paper mm, y down.
#[derive(Debug, Clone, PartialEq)]
pub enum Mark {
    Area {
        ring: Vec<(f64, f64)>,
        colour: String,
        /// How much of it covers what lies below.
        cover: f64,
        edge: Option<(String, f64)>,
    },
    Line {
        points: Vec<(f64, f64)>,
        colour: String,
        width: f64,
    },
    /// `at` is the middle of its height, and its left end, middle (0.5) or right end (1).
    Text {
        text: String,
        at: (f64, f64),
        side: f64,
        height: f64,
        bold: bool,
        /// Degrees clockwise about `at`.
        turn: f64,
        colour: String,
    },
}

impl Mark {
    pub(crate) fn svg(&self) -> String {
        let trace = |v: &[(f64, f64)]| {
            let mut d = String::new();
            for (i, (x, y)) in v.iter().enumerate() {
                let _ = write!(d, "{}{},{}", if i == 0 { "M" } else { "L" }, f(*x), f(*y));
            }
            d
        };
        match self {
            Mark::Area {
                ring,
                colour,
                cover,
                edge,
            } => {
                let mut more = String::new();
                if *cover < 1.0 {
                    let _ = write!(more, " fill-opacity=\"{cover}\"");
                }
                if let Some((c, w)) = edge {
                    let _ = write!(more, " stroke=\"#{c}\" stroke-width=\"{w}\"");
                }
                format!("<path d=\"{}Z\" fill=\"#{colour}\"{more}/>\n", trace(ring))
            }
            Mark::Line {
                points,
                colour,
                width,
            } => format!(
                "<path d=\"{}\" fill=\"none\" stroke=\"#{colour}\" stroke-width=\"{width}\"/>\n",
                trace(points)
            ),
            Mark::Text {
                text,
                at: (x, y),
                side,
                height,
                bold,
                turn,
                colour: _,
            } => {
                let class = match (*side, *bold) {
                    (0.0, false) => "",
                    (0.0, true) => " class=\"b\"",
                    (1.0, false) => " class=\"end\"",
                    (1.0, true) => " class=\"end b\"",
                    (_, false) => " class=\"mid\"",
                    (_, true) => " class=\"mid b\"",
                };
                let (x, y) = (f(*x), f(*y));
                let turn = match *turn == 0.0 {
                    true => String::new(),
                    false => format!(" transform=\"rotate({} {x} {y})\"", f(*turn)),
                };
                format!(
                    "<text x=\"{x}\" y=\"{y}\" font-size=\"{}\"{class}{turn}>{}</text>\n",
                    f(*height),
                    esc(text)
                )
            }
        }
    }
}

/// A floor to render: a colour or a material of the model, above (or below) the level.
#[derive(Debug, Clone, PartialEq)]
pub struct Floor {
    pub ring: Vec<Point2>,
    pub holes: Vec<Vec<Point2>>,
    pub colour: String,
    pub stuff: Option<String>,
    pub above: Mm,
}

/// What a rendered plan needs beside the model: floors, the tops of what is cut, and the marks of
/// the sheet round and over the picture.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    /// Scale of the sheet, 1 to this.
    pub scale: f64,
    /// The part of the paper the picture fills, in whole mm: left, top, width, height.
    pub place: [u32; 4],
    /// South-west and north-east corner of the same in the model.
    pub corners: (Point2, Point2),
    /// Heights of the level and of the cut.
    pub floor: Mm,
    pub cut: Mm,
    pub floors: Vec<Floor>,
    /// Outlines of walls and columns at the cut and their colours.
    pub tops: Vec<(Vec<Point2>, String)>,
    pub paper: String,
    pub marks: Vec<Mark>,
    head: String,
}

impl Picture {
    /// The sheet with the picture (a PNG) in it; lines and texts stay sharp at any size.
    pub fn svg(&self, png: &[u8]) -> String {
        let [x, y, w, h] = self.place;
        let mut s = self.head.clone();
        let _ = writeln!(
            s,
            "<image x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" href=\"data:image/png;base64,{}\"/>",
            base64(png)
        );
        s.extend(self.marks.iter().map(Mark::svg));
        s + "</svg>\n"
    }
}

pub fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let at = |i: usize| u32::from(c.get(i).copied().unwrap_or(0));
        let v = at(0) << 16 | at(1) << 8 | at(2);
        for i in 0..4 {
            let letter = LETTERS[(v >> (18 - 6 * i) & 63) as usize];
            out.push(if i > c.len() { '=' } else { char::from(letter) });
        }
    }
    out
}

/// The sheet of a plan.
pub(crate) struct Sheet<'a> {
    pub s: String,
    /// Drawings and floors that are used by name: what they are, and their text.
    defs: Vec<(String, String)>,
    marks: Vec<Mark>,
    floors: Vec<Floor>,
    pub pal: &'a Palette,
    /// Model to paper.
    pub n: f64,
    ox: f64,
    oy: f64,
}

impl<'a> Sheet<'a> {
    fn new(pal: &'a Palette, n: f64) -> Sheet<'a> {
        Sheet {
            s: String::new(),
            defs: Vec::new(),
            marks: Vec::new(),
            floors: Vec::new(),
            pal,
            n,
            ox: 0.0,
            oy: 0.0,
        }
    }

    /// A sheet without a plan: paper and texts, no floors to be laid.
    pub(crate) fn blank(pal: &'a Palette, title: &str, language: &str) -> Sheet<'a> {
        let mut o = Sheet::new(pal, 1.0);
        head(&mut o, title, language);
        if let (Some(a), Some(b)) = (o.s.find("<defs>"), o.s.find("</defs>\n")) {
            o.s.replace_range(a..b + 8, "");
        }
        o
    }

    pub(crate) fn done(self) -> String {
        self.s + "</svg>\n"
    }

    /// The number of a page in the corner.
    pub(crate) fn page(&mut self, number: usize) {
        let at = (SHEET.0 - EDGE, SHEET.1 - 7.0);
        self.text(at, 2.6, (1.0, false), &number.to_string());
    }

    /// Whose sheets these are, above `bottom`; gives back what is left above it.
    pub(crate) fn office(
        &mut self,
        p: &Project,
        logo: Option<&str>,
        (x, end): (f64, f64),
        bottom: f64,
    ) -> f64 {
        let Some(who) = &p.office else {
            return bottom;
        };
        let bottom = bottom - 14.0;
        let mut from = x;
        if let Some(svg) = logo {
            let _ = writeln!(
                self.s,
                "<image x=\"{x}\" y=\"{}\" width=\"11\" height=\"11\" href=\"data:image/svg+xml;base64,{}\"/>",
                f(bottom - 1.0),
                base64(svg.as_bytes())
            );
            from += 14.0;
        }
        let long = who.name.chars().count().max(1) as f64;
        let h = 4.0_f64.min((end - from) / (long * LETTER));
        self.text((from, bottom + 4.5), h, (0.0, true), &who.name);
        bottom
    }

    pub(crate) fn xy(&self, q: &Point2) -> (f64, f64) {
        (self.ox + q.x / self.n, self.oy - q.y / self.n)
    }

    fn path(&self, rings: &[&[Point2]]) -> String {
        let mut d = String::new();
        for r in rings {
            for (i, q) in r.iter().enumerate() {
                let (x, y) = self.xy(q);
                let _ = write!(d, "{}{},{}", if i == 0 { "M" } else { "L" }, f(x), f(y));
            }
            d.push('Z');
        }
        d
    }

    fn fill(&mut self, rings: &[&[Point2]], more: &str) {
        let d = self.path(rings);
        let _ = writeln!(self.s, "<path d=\"{d}\"{more}/>");
    }

    /// The name of a definition that `make` writes with it the first time.
    fn define(&mut self, letter: char, key: String, make: impl FnOnce(&str) -> String) -> String {
        if let Some(k) = self.defs.iter().position(|d| d.0 == key) {
            return format!("{letter}{k}");
        }
        let name = format!("{letter}{}", self.defs.len());
        let text = make(&name);
        self.defs.push((key, text));
        name
    }

    /// A pattern turned with a room and laid from one of its corners.
    fn lay(&mut self, pattern: &str, ring: &[Point2]) -> String {
        let (turn, from) = laid(ring);
        let (x, y) = self.xy(&from);
        let how = format!("translate({} {}) rotate({})", f(x), f(y), f(turn));
        self.define('f', format!("{pattern} {how}"), |id| {
            format!("<pattern id=\"{id}\" href=\"#{pattern}\" patternTransform=\"{how}\"/>")
        })
    }

    pub(crate) fn mark(&mut self, m: Mark) {
        self.s += &m.svg();
        self.marks.push(m);
    }

    pub(crate) fn text(&mut self, at: (f64, f64), height: f64, (side, bold): (f64, bool), t: &str) {
        self.mark(Mark::Text {
            text: t.to_string(),
            at,
            side,
            height,
            bold,
            turn: 0.0,
            colour: self.pal.sheet("text").to_string(),
        });
    }

    pub(crate) fn area(&mut self, ring: Vec<(f64, f64)>, colour: &str, edge: Option<(&str, f64)>) {
        self.mark(Mark::Area {
            ring,
            colour: colour.to_string(),
            cover: 1.0,
            edge: edge.map(|(c, w)| (c.to_string(), w)),
        });
    }

    /// A floor of the drawing, which the picture shows too.
    fn floor(&mut self, rings: &[Vec<Point2>], colour: &str, stuff: Option<&str>, above: Mm) {
        self.floors.push(Floor {
            ring: rings[0].clone(),
            holes: rings[1..].to_vec(),
            colour: colour.to_string(),
            stuff: stuff.map(str::to_string),
            above,
        });
    }

    fn open(&mut self, class: &str) {
        let _ = writeln!(self.s, "<g class=\"{class}\">");
    }

    fn close(&mut self) {
        self.s.push_str("</g>\n");
    }

    /// Lines of the technical plan on some layers.
    fn lines(&mut self, d: &Drawing, layers: &[&str]) {
        for x in d.prims.iter().filter(|x| layers.contains(&x.layer)) {
            match &x.shape {
                Shape::Line(a, b) => {
                    let (a, b) = (self.xy(a), self.xy(b));
                    let _ = writeln!(
                        self.s,
                        "<path d=\"M{},{}L{},{}\"/>",
                        f(a.0),
                        f(a.1),
                        f(b.0),
                        f(b.1)
                    );
                }
                Shape::Polygon(r) => self.fill(&[r], ""),
                Shape::Circle(c, r) => {
                    let ring = circle_points(*c, *r);
                    self.fill(&[&ring], "");
                }
                Shape::Arc(c, r, a, b) => {
                    let at = |t: f64| {
                        let (s, k) = t.to_radians().sine_cosine();
                        self.xy(&Point2::new(c.x + r * k, c.y + r * s))
                    };
                    let (from, to) = (at(*a), at(*b));
                    let large = u8::from(b - a > 180.0);
                    let r = f(r / self.n);
                    let _ = writeln!(
                        self.s,
                        "<path d=\"M{},{}A{r},{r} 0 {large} 0 {},{}\"/>",
                        f(from.0),
                        f(from.1),
                        f(to.0),
                        f(to.1)
                    );
                }
                _ => {}
            }
        }
    }
}

fn rings(profile: &Profile) -> Vec<Vec<Point2>> {
    match profile {
        Profile::Polygon { outer, holes } => std::iter::once(outer.clone())
            .chain(holes.iter().cloned())
            .collect(),
        Profile::Circle { center, radius } => vec![circle_points(*center, *radius)],
    }
}

fn hex(c: [u8; 3]) -> String {
    format!("{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

/// A colour so far on its way to white.
fn paler(c: [u8; 3], k: f64) -> String {
    hex(c.map(|c| (f64::from(c) + (255.0 - f64::from(c)) * k).round() as u8))
}

/// A lighter shade: floors are seen from above in full light.
fn light(x: Finish) -> String {
    paler(x.colour, 0.5)
}

/// What marks a floor of some stuff: its look says boards, else its name does.
fn pattern(p: &Project, stuff: Option<&str>) -> Option<&'static str> {
    let w = stuff?;
    let has = |all: &[&str]| all.iter().any(|x| w.contains(x));
    let wood = p.types.finish(w).texture == Some("wood");
    Some(if has(&["deck", "decking"]) {
        "deck"
    } else if wood || has(&["wood", "timber", "parquet", "boards", "laminate"]) {
        "planks"
    } else if has(&["carpet"]) {
        "pile"
    } else if has(&["paving"]) {
        "slabs"
    } else if has(&["stone", "marble", "travertine", "granite", "slate"]) {
        "stones"
    } else if has(&["tile", "ceramic"]) {
        "tiles"
    } else {
        return None;
    })
}

/// The way the longest side of a room runs, in whole degrees of the paper from 0 to 179, and
/// where that side starts: boards and tiles are laid from there.
fn laid(ring: &[Point2]) -> (f64, Point2) {
    let mut best = (0.0, Point2::new(0.0, 0.0), 0.0);
    for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let l = dx.hypotenuse(dy);
        if l > best.2 + 1.0 {
            best = ((-dy).arctangent2(dx).to_degrees(), *a, l);
        }
    }
    let turn = (best.0 * 10.0).round() / 10.0;
    (turn.rem_euclid(180.0), best.1)
}

/// What carries, by the layer, stuff and element of a hatch: columns and bearing walls by their core; brick
/// from 190 mm where the level has no frame.
fn heavy(p: &Project, level: &str) -> impl Fn(&str, &str, &str) -> bool {
    let frame = p.elements.iter().any(|e| {
        let t = e.type_name().and_then(|t| p.types.wall.get(t));
        let concrete = e.kind() == Kind::Wall && t.is_some_and(|t| t.material == "concrete");
        e.level == level && (e.kind() == Kind::Column || concrete)
    });
    let mut walls: BTreeMap<String, String> = BTreeMap::new();
    for i in bimowl_structure::bearing_walls(p) {
        let e = &p.elements[i];
        let t = e.type_name().and_then(|t| p.types.wall.get(t));
        if let Some(t) = t.filter(|_| e.level == level)
            && (t.material != "masonry" || !frame && t.thickness >= 190.0)
        {
            walls.insert(e.id().to_string(), t.material.clone());
        }
    }
    move |layer, stuff, id| {
        let carries = stuff == "concrete" || walls.get(id).is_some_and(|m| m == stuff);
        layer == "S-COLS-HATCH" || carries
    }
}

/// The coloured plan of a level; `None` if there is no such level or nothing on it.
pub fn plan_svg(p: &Project, g: &Geometry, level: &str, pal: &Palette, by: By) -> Option<String> {
    sheet(p, g, level, pal, by, false, None).map(|x| x.0)
}

/// The sales plan of a home, a sheet for each of its levels: the home alone, its rooms numbered
/// from the entrance. `logo` is the text of the SVG file of the office.
pub fn home_svg(
    p: &Project,
    g: &Geometry,
    (home, size): (&Home, &Size),
    pal: &Palette,
    by: By,
    logo: Option<&str>,
) -> Vec<(String, String)> {
    drawn_home(p, g, (home, size), pal, by, logo, None)
}

/// Plans of floors that are drawn already, by level.
pub type Plans = BTreeMap<String, crate::Drawing>;

/// The same for a home that stands for all of its type.
pub(crate) fn home_sheets(
    p: &Project,
    g: &Geometry,
    one: (&Home, &Size),
    pal: &Palette,
    by: By,
    logo: Option<&str>,
    (series, plans): (&sales::Series, &Plans),
) -> Vec<(String, String)> {
    drawn_home(p, g, one, pal, by, logo, Some((series, plans)))
}

/// One level of a home for another sheet, with its rooms there by number.
pub(crate) fn home_alone(
    p: &Project,
    g: &Geometry,
    one: (&Home, &Size),
    level: &str,
    pal: &Palette,
    by: By,
    plans: Option<&Plans>,
) -> Option<(String, Picture, Vec<String>)> {
    let cut = sales::cut(p, g, one, level);
    let only = Only {
        cut: &cut,
        logo: None,
        series: None,
        plan: plans.and_then(|v| v.get(level)),
    };
    let (svg, seen) = sheet(p, g, level, pal, by, false, Some(&only))?;
    let mut rooms: Vec<(usize, String)> = (one.0.rooms.iter())
        .filter(|i| p.elements[**i].level == level)
        .filter_map(|i| {
            let ElementData::Space(s) = &p.elements[*i].data else {
                return None;
            };
            Some((cut.number(*i)?, called(p, &s.usage)))
        })
        .collect();
    rooms.sort();
    let rooms = rooms.into_iter().map(|(k, t)| format!("{k} {t}"));
    Some((svg, seen, rooms.collect()))
}

fn drawn_home(
    p: &Project,
    g: &Geometry,
    one: (&Home, &Size),
    pal: &Palette,
    by: By,
    logo: Option<&str>,
    series: Option<(&sales::Series, &Plans)>,
) -> Vec<(String, String)> {
    let sheet = |(k, level): (usize, &String)| {
        let cut = sales::cut(p, g, one, level);
        let only = Only {
            cut: &cut,
            logo,
            series: series.map(|(s, _)| (s, s.page + k)),
            plan: series.and_then(|(_, plans)| plans.get(level)),
        };
        let sheet = sheet(p, g, level, pal, by, false, Some(&only))?;
        Some((level.clone(), sheet.0))
    };
    one.0.levels.iter().enumerate().filter_map(sheet).collect()
}

/// A sheet about one home.
pub(crate) struct Only<'a> {
    cut: &'a sales::Cut<'a>,
    logo: Option<&'a str>,
    /// What it stands for in a catalogue, and the page.
    series: Option<(&'a sales::Series, usize)>,
    /// The plan of the floor, if it is drawn already.
    plan: Option<&'a crate::Drawing>,
}

/// The same plan for a renderer: names, doors and legend apart from what is seen.
pub fn picture(p: &Project, g: &Geometry, level: &str, pal: &Palette, by: By) -> Option<Picture> {
    sheet(p, g, level, pal, by, true, None).map(|x| x.1)
}

/// The drawing, and what a picture needs; with `seen` the marks are those over a picture.
pub(crate) fn sheet(
    p: &Project,
    g: &Geometry,
    level: &str,
    pal: &Palette,
    by: By,
    seen: bool,
    only: Option<&Only>,
) -> Option<(String, Picture)> {
    let lv = p.levels.iter().find(|l| l.name == level)?;
    let mut d = match only.and_then(|x| x.plan) {
        Some(d) => d.clone(),
        None => plan(p, g, level, CUT)?,
    };
    let mut on: Vec<(usize, &Item)> = (g.items.iter().enumerate())
        .filter(|(i, _)| p.elements[*i].level == level)
        .collect();
    // the garden, round a whole floor and round a home that is the only one
    let sole = only.is_none() || bimowl_homes::homes(p, g).len() == 1;
    let site = match !seen && sole {
        true => outside::around(p, g, level),
        false => Vec::new(),
    };
    let overhead: Vec<crate::Prim> = (d.prims.iter())
        .filter(|x| x.layer == "A-OVHD" && !site.is_empty())
        .cloned()
        .collect();
    let (office, only) = (only, only.map(|x| x.cut));
    // what carries is black, what only divides is grey, on all that is made to sell
    let sale = only.is_some() || by == By::Home;
    let heavy = heavy(p, level);
    // the whole floor in small, beside the home
    let floor_of = |x: &crate::Prim| match &x.shape {
        Shape::Hatch(r, _) => Some(r.clone()),
        _ => None,
    };
    let whole: Vec<Vec<Point2>> = d.prims.iter().filter_map(floor_of).collect();
    let all_rooms: Vec<(usize, Vec<Point2>)> = (on.iter())
        .filter(|(_, it)| it.kind == Kind::Space)
        .filter_map(|(i, it)| Some((*i, outline(&it.solids.first()?.profile)?.to_vec())))
        .collect();
    // stairs from the storey below, in the wells of this one
    let stairs = outside::below(p, g, level, CUT);
    let under: BTreeSet<String> = stairs
        .iter()
        .map(|b| p.elements[b.at].id().to_string())
        .collect();
    if let Some(c) = only {
        on.retain(|(i, _)| c.keep.contains(i));
        let ids: BTreeSet<String> = on.iter().map(|(_, it)| it.id.to_string()).collect();
        d.prims.retain(|x| {
            x.id.as_ref()
                .is_some_and(|i| ids.contains(i) || under.contains(i))
        });
    }
    let homes = match by {
        By::Home => bimowl_homes::homes(p, g),
        _ => Vec::new(),
    };
    let homes: Vec<Home> = (homes.into_iter())
        .filter(|h| h.levels.iter().any(|l| l == level))
        .collect();
    let sizes = bimowl_homes::measure(p, g, &homes);
    let nets = bimowl_homes::nets(p, g, Some(level));
    let mut rooms = rooms(p, &on);
    for r in &mut rooms {
        r.net = nets.get(&r.at).map_or(r.net, |n| n * 1e6);
    }
    let cut = |x: &&crate::Prim| ["A-WALL-HATCH", "S-COLS-HATCH"].contains(&x.layer);
    let cut: Vec<(&Vec<Point2>, &str, bool)> = (d.prims.iter().filter(cut))
        .filter_map(|x| match &x.shape {
            Shape::Hatch(r, stuff) => {
                let id = x.id.as_deref().unwrap_or_default();
                Some((r, stuff.as_str(), heavy(x.layer, stuff, id)))
            }
            _ => None,
        })
        .collect();
    let slabs = || on.iter().filter(|(_, it)| it.kind == Kind::Slab);
    let mut b = [Mm::MAX, Mm::MAX, Mm::MIN, Mm::MIN];
    let floors = slabs()
        .flat_map(|(_, it)| &it.solids)
        .filter_map(|s| outline(&s.profile));
    let all = cut.iter().map(|c| c.0.as_slice()).chain(floors);
    let all = all.chain(rooms.iter().map(|r| r.ring));
    let all: Vec<&[Point2]> = match only {
        Some(c) => c.rings.iter().map(Vec::as_slice).collect(),
        None => all.collect(),
    };
    for q in all.into_iter().flatten() {
        b = [b[0].min(q.x), b[1].min(q.y), b[2].max(q.x), b[3].max(q.y)];
    }
    if b[0] > b[2] {
        return None;
    }
    // the paper to the left of the legend
    let (w, h) = (SHEET.0 - SIDE - 2.0 * EDGE, SHEET.1 - 2.0 * EDGE);
    let steps: Vec<f64> = [50.0, 75.0, 100.0, 125.0, 150.0].into_iter().collect();
    let steps: Vec<f64> = (steps.into_iter())
        .chain(SCALES.into_iter().filter(|n| *n > 150.0))
        .collect();
    let scale = |b: &[Mm; 4]| {
        let fits = |n: &&f64| (b[2] - b[0]) / **n <= w && (b[3] - b[1]) / **n <= h;
        *steps.iter().find(fits).unwrap_or(&steps[steps.len() - 1])
    };
    let mut n = scale(&b);
    let garden = outside::garden(p, &site, b, |b| (scale(b), (w, h)));
    // a board shows less of the garden
    let mut near = b;
    if let Some(x) = garden {
        (b, near, n) = x;
    }
    let mut o = Sheet::new(pal, n);
    o.ox = EDGE + w / 2.0 - (b[0] + b[2]) / 2.0 / n;
    o.oy = EDGE + h / 2.0 + (b[1] + b[3]) / 2.0 / n;
    let say = |w: &'static str| word(w, &p.language).map_or(w, |x| x.1);
    let title = format!("{} · {} {level}", p.name, say("@level"));
    head(&mut o, &title, &p.language);
    let front = o.s.clone();

    if garden.is_some() {
        grounds(&mut o, p, &site, b, lv.elevation);
    }
    if let Some(c) = only {
        let d: String = c.rings.iter().map(|r| o.path(&[r])).collect();
        let _ = writeln!(
            o.s,
            "<clipPath id=\"home\"><path d=\"{d}\"/></clipPath>\n<g clip-path=\"url(#home)\">"
        );
    }
    // floors: the slab, flats, rooms
    o.open("floor");
    let ground = cut.iter().map(|c| c.0.as_slice());
    let mut under: Vec<Vec<Point2>> = ground.map(<[Point2]>::to_vec).collect();
    for (_, it) in slabs() {
        for s in &it.solids {
            let r = rings(&s.profile);
            under.push(r[0].clone());
            let r: Vec<&[Point2]> = r.iter().map(Vec::as_slice).collect();
            let out = it.id.name().starts_with("balcony");
            let c = o.pal.sheet(if out { "outside" } else { "floor" });
            o.floor(&rings(&s.profile), c, None, 2.0);
            o.fill(
                &r,
                &format!(
                    " fill=\"#{c}\" fill-rule=\"evenodd\" data-id=\"{}\"",
                    esc(&it.id.to_string())
                ),
            );
        }
    }
    // under the doors, and ramps, whole as their lines are
    let below = |it: &Item| match it.kind {
        Kind::Wall => lv.elevation + 50.0,
        Kind::Ramp => Mm::MAX,
        _ => Mm::MIN,
    };
    for (_, it) in &on {
        for s in it.solids.iter().filter(|s| s.z0 < below(it)) {
            let c = o.pal.sheet("floor");
            if let Some(r) = outline(&s.profile) {
                if it.kind == Kind::Wall {
                    o.floor(&[r.to_vec()], c, None, 1.0);
                }
                o.fill(
                    &[r],
                    &format!(" fill=\"#{c}\" stroke=\"#{c}\" stroke-width=\".05\""),
                );
            }
        }
    }
    let stuff = |r: &Room| {
        let f = p.types.finishes.get(r.usage);
        f.and_then(|f| f.floor.as_deref())
    };
    let home = |r: &Room| {
        let own = |h: &Home| {
            let mut all = h.rooms.iter().chain(&h.open);
            all.any(|i| r.at == *i)
        };
        homes.iter().position(own)
    };
    let colour = |r: &Room| match (by, stuff(r)) {
        (By::Home, _) => match home(r) {
            Some(k) => pal.get("tint", &(k % TINTS + 1).to_string()).to_string(),
            None => pal.sheet("floor").to_string(),
        },
        (By::Use, _) => shade(p, pal, r.usage),
        (By::Finish, Some(m)) if seen => hex(p.types.finish(m).colour),
        (By::Finish, Some(m)) => light(p.types.finish(m)),
        (By::Finish, None) => pal.sheet("floor").to_string(),
    };
    let order = rooms
        .iter()
        .filter(|r| r.whole)
        .chain(rooms.iter().filter(|r| !r.whole));
    let outdoors = match garden {
        Some(_) => bimowl_geom::furniture::garden(p, &g.items),
        None => Default::default(),
    };
    for r in order {
        // its paving is its floor
        if outdoors.contains(&r.at) {
            let id = esc(&r.id);
            o.fill(&[r.ring], &format!(" fill=\"none\" data-id=\"{id}\""));
            continue;
        }
        let c = if r.whole {
            pal.sheet("floor").to_string()
        } else {
            colour(r)
        };
        let shown = stuff(r).filter(|_| by == By::Finish && !r.whole);
        o.floor(
            &[&[r.ring.to_vec()], r.holes].concat(),
            &c,
            shown,
            if r.whole { 3.0 } else { 4.0 },
        );
        let all: Vec<&[Point2]> = (std::iter::once(r.ring))
            .chain(r.holes.iter().map(Vec::as_slice))
            .collect();
        let rule = match r.holes {
            [] => "",
            _ => " fill-rule=\"evenodd\"",
        };
        o.fill(
            &all,
            &format!(" fill=\"#{c}\"{rule} data-id=\"{}\"", esc(&r.id)),
        );
        if let Some(x) = pattern(p, stuff(r)).filter(|_| !r.whole && by != By::Home) {
            let x = o.lay(x, r.ring);
            o.fill(&all, &format!(" fill=\"url(#{x})\"{rule}"));
        }
    }
    // a stair well or lift is open
    for s in slabs().flat_map(|(_, it)| &it.solids) {
        for hole in rings(&s.profile).iter().skip(1) {
            let c = o.pal.sheet("outside");
            o.fill(&[hole], &format!(" fill=\"#{c}\""));
            o.floor(std::slice::from_ref(hole), c, None, -900.0);
        }
    }
    let shafts: Vec<Vec<Point2>> = match only {
        Some(c) => c.shafts.clone(),
        None if by == By::Home => sales::shafts(p, level),
        None => Vec::new(),
    };
    for r in &shafts {
        let (c, edge) = (pal.sheet("shaft"), pal.sheet("line"));
        o.fill(&[r], &format!(" fill=\"#{c}\""));
        let q: Vec<(f64, f64)> = r.iter().map(|q| o.xy(q)).collect();
        let n = q.len();
        for (a, b) in [(q[0], q[n / 2]), (q[n / 4], q[n / 4 + n / 2])] {
            let d = format!("M{},{}L{},{}", f(a.0), f(a.1), f(b.0), f(b.1));
            let _ = writeln!(
                o.s,
                "<path d=\"{d}\" fill=\"none\" stroke=\"#{edge}\" stroke-width=\".13\"/>"
            );
        }
    }
    o.close();
    o.open("thin");
    o.lines(&d, &["A-STAIR", "A-LIFT", "A-PRKG", "A-HRAL", "P-STRM"]);
    o.close();

    // furniture, from the floor up; rugs lie flat
    let mut pieces: Vec<&Item> = on
        .iter()
        .filter(|(_, it)| it.kind == Kind::Piece && !it.parts.is_empty())
        .map(|x| x.1)
        .collect();
    let flat = |it: &Item| it.solids.iter().all(|s| s.z1 - s.z0 < 50.0);
    // a rug lies under all, a lamp hangs over all
    let base = |it: &Item| it.solids.iter().map(|s| s.z0).fold(Mm::MAX, Mm::min);
    pieces.sort_by(|a, b| {
        let key = |it: &Item| (!flat(it), base(it) - lv.elevation > 1000.0);
        key(a).cmp(&key(b))
    });
    let drawn: Vec<Drawn> = drawn(&mut o, p, g, &pieces, by);
    o.open("piece");
    for (it, x) in pieces.iter().zip(&drawn).filter(|(it, _)| flat(it)) {
        piece(&mut o, p, it, x, by);
    }
    o.close();
    // shadows of walls and pieces on what lies below
    let moved = |r: &[Point2]| -> Vec<Point2> {
        let to = |q: &Point2| Point2::new(q.x + FALL.0, q.y + FALL.1);
        r.iter().map(to).collect()
    };
    o.open("shade");
    for (r, m, _) in &cut {
        if *m != "glass" {
            o.fill(&[&moved(r)], "");
        }
    }
    let fall = (FALL.0 / n, -FALL.1 / n);
    for (it, x) in pieces.iter().zip(&drawn).filter(|(it, _)| !flat(it)) {
        match x {
            Some((name, at)) => {
                let shadow = o.defs.iter().any(|d| d.0 == format!("shadow {name}"));
                if shadow {
                    let at = placed(at, fall);
                    let _ = writeln!(o.s, "<use href=\"#{name}s\" transform=\"{at}\"/>");
                }
            }
            None => {
                for r in it.solids.iter().filter_map(|s| outline(&s.profile)) {
                    o.fill(&[&moved(r)], "");
                }
            }
        }
    }
    o.close();
    o.open("piece");
    for (it, x) in pieces.iter().zip(&drawn).filter(|(it, _)| !flat(it)) {
        piece(&mut o, p, it, x, by);
    }
    o.close();

    // walls, windows, doors
    o.open("low");
    o.lines(&d, &["A-WALL-PRJ"]);
    o.close();
    o.open("wall");
    // what carries lies over what only stands beside it
    for black in [false, true] {
        for (r, m, _) in cut.iter().filter(|c| c.2 == black) {
            let more = match (*m, sale, black) {
                ("glass", ..) => " class=\"glass\"",
                (_, true, true) => " class=\"heavy\"",
                (_, true, false) => " class=\"slight\"",
                _ => "",
            };
            o.fill(&[r], more);
        }
    }
    o.close();
    o.open("window");
    for (i, it) in on.iter().filter(|(_, it)| it.kind == Kind::Window) {
        let z = lv.elevation + CUT;
        let ElementData::Window(_) = &p.elements[*i].data else {
            continue;
        };
        for s in it.solids.iter().filter(|s| s.z0 <= z && s.z1 > z) {
            if let Some(r) = outline(&s.profile) {
                o.fill(&[r], "");
            }
        }
    }
    o.lines(&d, &["A-GLAZ"]);
    o.close();
    if only.is_some() {
        o.close();
    }
    if !overhead.is_empty() {
        o.open("thin swing");
        let prims = overhead;
        let lines = Drawing {
            prims,
            ..Drawing::default()
        };
        o.lines(&lines, &["A-OVHD"]);
        o.close();
    }
    let (bows, leaves): (Vec<_>, Vec<_>) = (d.prims.iter())
        .filter(|x| x.layer == "A-DOOR")
        .cloned()
        .partition(|x| sale && matches!(x.shape, Shape::Arc(..)));
    for (class, prims) in [("thin", leaves), ("thin swing", bows)] {
        if !prims.is_empty() {
            o.open(class);
            let doors = Drawing {
                prims,
                ..Drawing::default()
            };
            o.lines(&doors, &["A-DOOR"]);
            o.close();
        }
    }
    if seen {
        swings(&mut o, &d);
    }

    // names and areas
    let mut rugs: Vec<Vec<Point2>> = Vec::new();
    let mut busy: Vec<Vec<Point2>> = cut.iter().map(|c| c.0.clone()).collect();
    busy.extend(stairs.iter().flat_map(|b| b.steps.iter().cloned()));
    for (i, it) in &on {
        let solids = it.solids.iter().filter_map(|s| outline(&s.profile));
        match &p.elements[*i].data {
            ElementData::Piece(_) if flat(it) => rugs.extend(solids.map(<[Point2]>::to_vec)),
            ElementData::Piece(_) => busy.extend(solids.map(<[Point2]>::to_vec)),
            ElementData::Stair(_) => busy.extend(solids.map(<[Point2]>::to_vec)),
            ElementData::Door(x) => {
                busy.extend(doors::leaves(&p.types, x, it).iter().map(|l| l.sweep(0.0)));
            }
            _ => {}
        }
    }
    o.open("name");
    let mut left_out = 0;
    let free = busy;
    for r in rooms.iter().filter(|r| !r.whole) {
        // not in a room that stands in it
        let busy = [&free[..], r.holes].concat();
        if let Some(k) = only.and_then(|c| c.number(r.at)) {
            let disc = [vec![("00".to_string(), 3.6)], vec![("00".to_string(), 2.6)]];
            let l = seat(r.ring, &disc, (&busy, &rugs), n);
            let (at, size) = match &l {
                Some(l) => (l.at, l.lines[0].1),
                None => (crate::centroid(r.ring), 2.6),
            };
            let at = o.xy(&at);
            sales::chip(&mut o, at, size * 0.72, k);
            continue;
        }
        let l = match home(r) {
            // a home is named once, in its largest room
            Some(k) => {
                let h = &homes[k];
                let most = (rooms.iter()).filter(|x| home(x) == Some(k));
                let most = most.max_by(|a, b| a.area().total_cmp(&b.area()));
                if most.is_none_or(|x| x.at != r.at) {
                    continue;
                }
                let name = sales::name(p, h);
                let all = sizes[k].net * 1e6;
                let small = match sales::kind(p, h) {
                    k if k.is_empty() => square(p, all),
                    k => format!("{k} · {}", square(p, all)),
                };
                let lines = |k: f64| {
                    let small = (small.clone(), NAME * SMALL * k);
                    vec![(name.clone(), NAME * 1.3 * k), small]
                };
                let ways = [1.0, 0.85, 0.7, 0.55].map(lines);
                seat(r.ring, &ways, (&busy, &rugs), n)
            }
            None => place(p, r, (&busy, &rugs), n),
        };
        let Some(l) = l else {
            left_out += 1;
            continue;
        };
        let (x, y) = o.xy(&l.at);
        let total = paper(&l.lines).1;
        let mut top = y - total / 2.0;
        let _ = writeln!(o.s, "<g data-id=\"{}\">", esc(&r.id));
        if seen {
            // a name must be read on wood and stone too
            let (w, h) = paper(&l.lines);
            let (w, h) = (w / 2.0 + CLEAR, h / 2.0 + 0.3);
            o.mark(Mark::Area {
                ring: round((x - w, y - h, 2.0 * w, 2.0 * h), 1.2),
                colour: pal.sheet("paper").to_string(),
                cover: 0.82,
                edge: None,
            });
        }
        for (k, (t, h)) in l.lines.iter().enumerate() {
            o.text((x, top + line_height(*h) / 2.0), *h, (0.5, k == 0), t);
            top += line_height(*h);
        }
        o.s.push_str("</g>\n");
    }
    o.close();

    // legend: what the colours are, largest first
    let mut sums: Vec<(String, String, Option<&str>, f64)> = Vec::new();
    for r in rooms.iter().filter(|r| !r.whole) {
        let t = match by {
            By::Home => match home(r) {
                Some(k) => sales::name(p, &homes[k]),
                None => say("@rest").to_string(),
            },
            By::Use => called(p, r.usage),
            By::Finish => match stuff(r) {
                Some(m) => {
                    let own = p.labels.iter().find(|l| l.0 == m).map(|l| l.1.clone());
                    let known = || word(&format!("={m}"), &p.language).map(|w| w.1.to_string());
                    own.or_else(known).unwrap_or_else(|| plain(m))
                }
                None => say("@none").to_string(),
            },
        };
        // a home counts once, with its net area on all its levels
        let own = home(r);
        let a = own.map_or(r.net, |k| sizes[k].net * 1e6);
        match sums.iter_mut().find(|s| s.0 == t) {
            Some(_) if own.is_some() => {}
            Some(s) => s.3 += a,
            None => {
                let stuff = stuff(r).filter(|_| !seen && by != By::Home);
                sums.push((t, colour(r), stuff, a));
            }
        }
    }
    sums.sort_by(|a, b| b.3.total_cmp(&a.3).then_with(|| a.0.cmp(&b.0)));
    if let (Some(c), Some(office)) = (only, office) {
        let (x, end) = (SHEET.0 - EDGE - SIDE + 8.0, SHEET.0 - EDGE);
        let bottom = o.office(p, office.logo, (x, end), SHEET.1 - EDGE - 12.0);
        let series = office.series.map(|s| s.0);
        let floor = (&whole[..], &all_rooms[..]);
        sales::beside(&mut o, p, (x, end, bottom), c, level, floor, series);
        if let Some(way) = c.entrance {
            sales::arrow(&mut o, way, c.out);
        }
        foot(&mut o, p, (x, end));
        if let Some((_, page)) = office.series {
            o.page(page);
        }
    } else {
        side(&mut o, p, lv, &sums, say);
    }
    if left_out > 0 {
        let _ = writeln!(o.s, "<!-- {left_out} rooms too small for a name -->");
    }
    o.s.push_str("</svg>\n");
    if !o.defs.is_empty() {
        let all: Vec<&str> = o.defs.iter().map(|d| d.1.as_str()).collect();
        o.s =
            o.s.replacen("</defs>", &format!("\n{}</defs>", all.join("\n")), 1);
    }
    // whole mm of paper round the building, so that its pixels are those of the sheet
    let (x0, y0) = o.xy(&Point2::new(near[0], near[3]));
    let (x1, y1) = o.xy(&Point2::new(near[2], near[1]));
    let (x0, y0) = ((x0 - 3.0).floor().max(0.0), (y0 - 3.0).floor().max(0.0));
    let (x1, y1) = ((x1 + 4.0).ceil(), (y1 + 4.0).ceil().min(SHEET.1));
    let model = |x: f64, y: f64| Point2::new((x - o.ox) * n, (o.oy - y) * n);
    let picture = Picture {
        scale: n,
        place: [x0, y0, x1 - x0, y1 - y0].map(|v| v as u32),
        corners: (model(x0, y1), model(x1, y0)),
        floor: lv.elevation,
        cut: lv.elevation + CUT,
        floors: o.floors,
        tops: (cut.iter())
            .map(|(r, m, _)| {
                let c = if *m == "glass" { "glass" } else { "wall" };
                ((*r).clone(), pal.sheet(c).to_string())
            })
            .collect(),
        paper: pal.sheet("paper").to_string(),
        marks: o.marks,
        head: front,
    };
    Some((o.s, picture))
}

/// Grass, street, paving, water and trees inside the box `b`.
fn grounds(o: &mut Sheet, p: &Project, all: &[Body], b: [Mm; 4], z: Mm) {
    let edge = [(0, 1), (2, 1), (2, 3), (0, 3)].map(|(x, y)| Point2::new(b[x], b[y]));
    let d = o.path(&[&edge]);
    let _ = writeln!(
        o.s,
        "<clipPath id=\"garden\"><path d=\"{d}\"/></clipPath>\n<g clip-path=\"url(#garden)\">"
    );
    let shade = |look: &str| light(p.types.finish(look));
    for x in all {
        let kind = x.name.split('.').next().unwrap_or_default();
        let under = x.name.ends_with("basin");
        let shown = [
            "ground",
            "street",
            "neighbour",
            "pool",
            "paving",
            "terrace",
            "steps",
            "drive",
            "ramp",
            "hedge",
            "bed",
            "fence",
        ];
        if under || !shown.contains(&kind) {
            continue;
        }
        let r = rings(&x.solid.profile);
        let parts = outside::parts(x, &r[0]);
        // the ground goes on under the building
        let r: Vec<&[Point2]> = match kind {
            "ground" => vec![r[0].as_slice()],
            "steps" | "ramp" | "terrace" | "hedge" | "bed" | "fence" => {
                parts.iter().map(Vec::as_slice).collect()
            }
            _ => r.iter().map(Vec::as_slice).collect(),
        };
        let c = match kind {
            // water keeps more of its colour
            "pool" if !x.name.ends_with("rim") => {
                let look = if x.look == WATER { "pool" } else { &x.look };
                paler(p.types.finish(look).colour, 0.3)
            }
            "bed" => {
                let beds = (p.site.edgings.iter())
                    .filter(|e| e.kind == bimowl_core::model::EdgingKind::Bed);
                let n = x.name.split('.').nth(1).and_then(|n| n.parse().ok());
                let own = n.and_then(|n: usize| beds.clone().nth(n.max(1) - 1));
                shade(own.map_or(&x.look, |e| &e.look))
            }
            _ => shade(&x.look),
        };
        let line = match kind {
            "ground" | "street" => String::new(),
            _ => format!(" stroke=\"#{}\" stroke-width=\".13\"", o.pal.sheet("line")),
        };
        o.fill(&r, &format!(" fill=\"#{c}\" fill-rule=\"evenodd\"{line}"));
        if let Some(q) = pattern(p, Some(&x.look)).filter(|_| kind == "paving") {
            let q = o.lay(q, r[0]);
            o.fill(&r, &format!(" fill=\"url(#{q})\" fill-rule=\"evenodd\""));
        }
    }
    let mut trees = outside::trees_at(p, z);
    let seen = |q: Point2| q.x > b[0] && q.x < b[2] && q.y > b[1] && q.y < b[3];
    trees.retain(|t| seen(t.at));
    let round = |o: &mut Sheet, q: Point2, r: Mm, more: String| {
        let (x, y) = o.xy(&q);
        let r = f(r / o.n);
        let _ = writeln!(
            o.s,
            "<circle cx=\"{}\" cy=\"{}\" r=\"{r}\"{more}/>",
            f(x),
            f(y)
        );
    };
    o.open("shade");
    for t in &trees {
        let at = Point2::new(t.at.x + 3.0 * FALL.0, t.at.y + 3.0 * FALL.1);
        round(o, at, t.crown(), String::new());
    }
    o.close();
    // lighter towards the sun
    let sun = (-FALL.0, -FALL.1);
    let far = sun.0.hypotenuse(sun.1).max(1.0);
    let base = p.types.finish("leaves").colour;
    for t in &trees {
        for (size, pale) in [(1.0, 0.25), (0.72, 0.37), (0.42, 0.5)] {
            let r = t.crown() * size;
            let off = t.crown() * (1.0 - size) * 0.6;
            let at = Point2::new(t.at.x + sun.0 / far * off, t.at.y + sun.1 / far * off);
            let c = paler(base, pale);
            round(o, at, r, format!(" fill=\"#{c}\" fill-opacity=\".9\""));
        }
    }
    o.close();
}

/// Doors as marks: leaves and the way they swing.
fn swings(o: &mut Sheet, d: &Drawing) {
    for x in d.prims.iter().filter(|x| x.layer == "A-DOOR") {
        let points: Vec<Point2> = match &x.shape {
            Shape::Line(a, b) => vec![*a, *b],
            Shape::Polygon(r) => r.iter().chain(r.first()).copied().collect(),
            Shape::Arc(c, r, a, b) => (0..=16)
                .map(|i| {
                    let t = (a + (b - a) * f64::from(i) / 16.0).to_radians();
                    Point2::new(c.x + r * t.cosine(), c.y + r * t.sine())
                })
                .collect(),
            _ => continue,
        };
        o.mark(Mark::Line {
            points: points.iter().map(|q| o.xy(q)).collect(),
            colour: o.pal.sheet("wall").to_string(),
            width: 0.2,
        });
    }
}

/// A box (left, top, width, height) with round corners.
pub(crate) fn round((x, y, w, h): (f64, f64, f64, f64), r: f64) -> Vec<(f64, f64)> {
    let r = r.min(w / 2.0).min(h / 2.0);
    let corners = [
        (x + w - r, y + r, -90.0),
        (x + w - r, y + h - r, 0.0),
        (x + r, y + h - r, 90.0),
        (x + r, y + r, 180.0),
    ];
    let bend = |(cx, cy, from): (f64, f64, f64)| {
        (0..=6).map(move |i| {
            let t: f64 = (from + 15.0 * f64::from(i)).to_radians();
            (cx + r * t.cosine(), cy + r * t.sine())
        })
    };
    corners.into_iter().flat_map(bend).collect()
}

/// Styles, the filter of the shadows and the marks of floors.
fn head(o: &mut Sheet, title: &str, language: &str) {
    let language = match language.is_empty() {
        true => LANGUAGES[0],
        false => language,
    };
    let c = |w: &str| o.pal.sheet(w);
    let (wall, line, text) = (c("wall"), c("line"), c("text"));
    let blur = 60.0 / o.n;
    // each in the size of the real thing; a shade over the colour of the floor
    let m = |v: Mm| f(v / o.n);
    let fill = |x: Mm, y: Mm, w: Mm, h: Mm, k: f64| {
        let c = if k < 0.0 { "000" } else { "fff" };
        let k = f(k.abs());
        format!(
            "<path d=\"M{},{}h{}v{}h-{}Z\" fill=\"#{c}\" fill-opacity=\"{k}\"/>",
            m(x),
            m(y),
            m(w),
            m(h),
            m(w)
        )
    };
    let mark = |id: &str, w: Mm, h: Mm, shades: String, d: String, k: f64| {
        format!(
            "<pattern id=\"{id}\" width=\"{}\" height=\"{}\" patternUnits=\"userSpaceOnUse\">{shades}<path d=\"{d}\" fill=\"none\" stroke=\"#{line}\" stroke-width=\".07\" stroke-opacity=\"{k}\"/></pattern>",
            m(w),
            m(h)
        )
    };
    // rows of boards `wide` whose ends never meet, each a little lighter or darker
    let boards = |id: &str, long: Mm, wide: Mm, k: f64| {
        let ends = [0.0, 0.55, 0.25, 0.8, 0.4, 0.68];
        let tones = [
            0.07, -0.03, 0.02, -0.045, 0.09, -0.015, 0.05, -0.035, 0.0, 0.07, -0.025, 0.03,
        ];
        let (mut shades, mut d) = (String::new(), String::new());
        for (r, e) in ends.iter().enumerate() {
            let (y, half) = (r as f64 * wide, long / 2.0);
            // two boards in a row
            let from = e * half;
            let (a, b) = (tones[2 * r], tones[2 * r + 1]);
            shades += &fill(from, y, half, wide, a);
            shades += &fill(0.0, y, from, wide, b);
            shades += &fill(from + half, y, half - from, wide, b);
            let _ = write!(
                d,
                "M0,{y}H{}M{},{y}v{w}M{},{y}v{w}",
                m(long),
                m(from),
                m(from + half),
                y = m(y),
                w = m(wide)
            );
        }
        mark(id, long, 6.0 * wide, shades, d, k)
    };
    let net = |id: &str, w: Mm, h: Mm, tones: [f64; 4], k: f64| {
        let mut shades = String::new();
        for (i, t) in tones.iter().enumerate() {
            let (x, y) = ((i % 2) as f64 * w, (i / 2) as f64 * h);
            shades += &fill(x, y, w, h, *t);
        }
        let d = format!(
            "M0,0H{0}M0,{2}H{0}M0,0V{1}M{3},0V{1}",
            m(2.0 * w),
            m(2.0 * h),
            m(h),
            m(w)
        );
        mark(id, 2.0 * w, 2.0 * h, shades, d, k)
    };
    // a loose weave of short threads
    let pile = {
        let mut d = String::new();
        for i in 0..24 {
            let (x, y) = (f64::from(i * 37 % 24) * 12.5, f64::from(i) * 12.5);
            let _ = write!(d, "M{},{}h{}", m(x), m(y), m(18.0));
        }
        mark("pile", 300.0, 300.0, String::new(), d, 0.35)
    };
    let marks = [
        boards("planks", 3600.0, 180.0, 0.45),
        boards("deck", 4800.0, 140.0, 0.8),
        net("tiles", 600.0, 600.0, [0.05, 0.0, 0.02, 0.04], 0.45),
        net("stones", 1200.0, 600.0, [0.05, -0.02, 0.01, 0.04], 0.4),
        net("slabs", 1000.0, 1000.0, [0.05, 0.0, -0.03, 0.03], 0.5),
        pile,
    ];
    o.s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}mm\" height=\"{h}mm\" viewBox=\"0 0 {w} {h}\" xml:lang=\"{language}\">\n\
         <title>{}</title>\n<style>\n\
         text{{font-family:Inter,'Segoe UI',Helvetica,Arial,sans-serif;fill:#{text};dominant-baseline:central}}\n\
         .mid{{text-anchor:middle}}.b{{font-weight:600}}.end{{text-anchor:end}}\n\
         .thin path{{fill:none;stroke:#{line};stroke-width:.13;stroke-linejoin:round}}\n\
         .low path{{fill:#{wall};fill-opacity:.35}}\n\
         .wall path{{fill:#{wall};stroke:#{wall};stroke-width:.12}}\n\
         .wall .glass,.window path{{fill:#{glass};stroke:#{wall};stroke-width:.13}}\n\
         .wall .heavy{{fill:#{heavy};stroke:#{heavy}}}.wall .slight{{fill:#{slight};stroke:#{slight}}}\n\
         .swing{{stroke-dasharray:.9 .7}}\n\
         .piece{{stroke:#{line};stroke-width:.08;stroke-linejoin:round;stroke-linecap:round}}\n\
         .shade{{fill:#{shadow};fill-opacity:.3;filter:url(#soft)}}\n\
         </style>\n<defs><filter id=\"soft\" x=\"-5%\" y=\"-5%\" width=\"110%\" height=\"110%\"><feGaussianBlur stdDeviation=\"{}\"/></filter>\n{}</defs>\n\
         <rect width=\"{w}\" height=\"{h}\" fill=\"#{paper}\"/>\n",
        esc(title),
        f(blur),
        marks.join("\n"),
        w = SHEET.0,
        h = SHEET.1,
        glass = c("glass"),
        shadow = c("shadow"),
        heavy = c("bearing"),
        slight = c("partition"),
        paper = c("paper"),
    );
}

/// The drawing of a piece and where it goes: right hand and front on the paper, and its origin.
type Drawn = Option<(String, [f64; 6])>;

fn placed(m: &[f64; 6], (x, y): (f64, f64)) -> String {
    let k = |v: f64| {
        let s = format!("{v:.6}");
        let s = s.trim_end_matches('0').trim_end_matches('.');
        if s == "-0" {
            "0".to_string()
        } else {
            s.to_string()
        }
    };
    let [a, b, c, d, e, g] = m;
    let turn = format!("{} {} {} {}", k(*a), k(*b), k(*c), k(*d));
    format!("matrix({turn} {} {})", f(e + x), f(g + y))
}

/// The drawing of each piece that has one of its own.
fn drawn(o: &mut Sheet, p: &Project, g: &Geometry, pieces: &[&Item], by: By) -> Vec<Drawn> {
    if pieces.is_empty() {
        return Vec::new();
    }
    let frames: BTreeMap<String, furniture::Frame> = furniture::frames(p, &g.items)
        .into_iter()
        .filter_map(|(i, x)| Some((g.items[i].id.to_string(), x.ok()?)))
        .collect();
    let of = |it: &Item| p.elements.iter().find(|e| e.id() == it.id);
    let mut out = Vec::new();
    for it in pieces {
        let shape = of(it).and_then(|e| p.types.piece(e.type_name()?));
        let (Some(t), Some(at)) = (shape, frames.get(&it.id.to_string())) else {
            out.push(None);
            continue;
        };
        let pal = o.pal;
        let colour = |stuff: &str| -> String {
            let look = match by {
                By::Use | By::Home => None,
                By::Finish => {
                    let part = it.parts.iter().find(|x| x.material == stuff);
                    let own = part.map(|x| it.shown(x)).filter(|w| *w != stuff);
                    own.or_else(|| {
                        let set = p.types.style.iter().find(|x| x.0 == stuff);
                        set.map(|x| x.1.as_str())
                    })
                }
            };
            match look {
                Some(w) => hex(p.types.finish(w).colour),
                None => pal.get("piece", stuff).to_string(),
            }
        };
        let colours = symbols::Colours(&colour);
        let (w, d) = (at.width, at.depth);
        let Some((text, shadow)) = symbols::symbol(
            t.shape,
            (w, d, t.height),
            if at.left { -1.0 } else { 1.0 },
            &colours,
        ) else {
            out.push(None);
            continue;
        };
        let line = f(0.08 * o.n);
        let name = o.define('p', text.clone(), |id| {
            format!("<g id=\"{id}\" stroke-width=\"{line}\">{text}</g>")
        });
        if !shadow.is_empty() {
            o.define('s', format!("shadow {name}"), |_| {
                format!("<path id=\"{name}s\" d=\"{shadow}\"/>")
            });
        }
        let (r, front, k) = (at.right(), at.front, 1.0 / o.n);
        let (x, y) = o.xy(&at.back);
        let m = [r.x * k, -r.y * k, front.x * k, -front.y * k, x, y];
        out.push(Some((name, m)));
    }
    out
}

/// A piece from above: its drawing, or its parts from the lowest top to the highest.
fn piece(o: &mut Sheet, p: &Project, it: &Item, x: &Drawn, by: By) {
    if let Some((name, at)) = x {
        let id = esc(&it.id.to_string());
        let at = placed(at, (0.0, 0.0));
        let _ = writeln!(
            o.s,
            "<use href=\"#{name}\" transform=\"{at}\" data-id=\"{id}\"/>"
        );
        return;
    }
    let mut tops: Vec<(Mm, &Profile, String)> = Vec::new();
    for part in &it.parts {
        // the looks of the author and of the style count where the finishes are shown
        let look = it.shown(part);
        let c = match by == By::Finish && look != part.material {
            true => hex(p.types.finish(look).colour),
            false => o.pal.get("piece", &part.material).to_string(),
        };
        tops.extend(part.solids.iter().map(|s| (s.z1, &s.profile, c.clone())));
    }
    tops.sort_by(|a, b| a.0.total_cmp(&b.0));
    let _ = writeln!(o.s, "<g data-id=\"{}\">", esc(&it.id.to_string()));
    for (_, profile, c) in tops {
        let r = rings(profile);
        let r: Vec<&[Point2]> = r.iter().map(Vec::as_slice).collect();
        o.fill(&r, &format!(" fill=\"#{c}\" fill-rule=\"evenodd\""));
    }
    o.close();
}

/// Title, legend, north and scale, in the column on the right.
fn side(
    o: &mut Sheet,
    p: &Project,
    lv: &bimowl_core::model::Level,
    sums: &[(String, String, Option<&str>, f64)],
    say: impl Fn(&'static str) -> &'static str,
) {
    let (x, end) = (SHEET.0 - EDGE - SIDE + 8.0, SHEET.0 - EDGE);
    let line = o.pal.sheet("line");
    let mut y = EDGE + 5.0;
    // a long name gets smaller
    let fit = |t: &str, h: f64| h.min((end - x) / (t.chars().count().max(1) as f64 * LETTER));
    o.text((x, y), fit(&p.name, 7.0), (0.0, true), &p.name);
    y += 8.0;
    let up = match lv.elevation.abs() < 5.0 {
        true => "±0.00 m".to_string(),
        false => format!("{:+.2} m", lv.elevation / 1000.0),
    };
    let up = match p.language.as_str() {
        "tr" | "de" => up.replace('.', ","),
        _ => up,
    };
    let t = format!("{} {}   {up}", say("@level"), lv.name);
    o.text((x, y), fit(&t, 4.0), (0.0, false), &t);
    y += 12.0;
    let row = (7.0_f64).min((SHEET.1 - EDGE - 40.0 - y) / (sums.len() as f64 + 1.0));
    let h = (row * 0.5).min(3.2);
    for (t, c, stuff, a) in sums {
        let sw = row * 0.62;
        let swatch = round((x, y - sw / 2.0, sw * 1.4, sw), 0.6);
        o.area(swatch.clone(), c, Some((line, 0.1)));
        if let Some(m) = pattern(p, *stuff) {
            // the marks of a floor are a pattern, which only the drawing has
            let d = Mark::Area {
                ring: swatch,
                colour: String::new(),
                cover: 1.0,
                edge: None,
            };
            o.s += &d.svg().replace("\"#\"", &format!("\"url(#{m})\""));
        }
        let from = x + sw * 1.4 + 2.5;
        let size = square(p, *a);
        let room = end - from - size.chars().count() as f64 * h * LETTER - 2.0;
        let small = h.min(room / (t.chars().count().max(1) as f64 * LETTER));
        o.text((from, y), small, (0.0, false), t);
        o.text((end, y), h, (1.0, false), &size);
        y += row;
    }
    if !sums.is_empty() {
        o.mark(Mark::Line {
            points: vec![(x, y - row / 2.0), (end, y - row / 2.0)],
            colour: line.to_string(),
            width: 0.15,
        });
        o.text((x, y), h, (0.0, true), say("@total"));
        let total: f64 = sums.iter().map(|s| s.3).sum();
        o.text((end, y), h, (1.0, true), &square(p, total));
    }
    foot(o, p, (x, end));
}

/// Scale bar, scale and north.
fn foot(o: &mut Sheet, p: &Project, (x, end): (f64, f64)) {
    // scale bar: whole metres, about a third of the column long
    let step = [1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0];
    let most = |m: &&f64| **m * 1000.0 / o.n <= 24.0;
    let m = *step.iter().rev().find(most).unwrap_or(&1.0);
    let l = m * 1000.0 / o.n;
    let y = SHEET.1 - EDGE - 6.0;
    let wall = o.pal.sheet("wall");
    let bar = |x: f64| vec![(x, y), (x + l, y), (x + l, y + 1.2), (x, y + 1.2)];
    o.area(bar(x), wall, Some((wall, 0.15)));
    o.area(bar(x + l), o.pal.sheet("paper"), Some((wall, 0.15)));
    o.text(
        (x + 2.0 * l + 2.0, y + 0.6),
        2.6,
        (0.0, false),
        &format!("{} m", 2.0 * m),
    );
    o.text((x, y + 5.0), 2.6, (0.0, false), &format!("1:{} (A3)", o.n));
    if let Some(place) = &p.site.place {
        let (cx, cy) = (end - 6.0, y - 2.0);
        let (sin, cos) = place.north.to_radians().sine_cosine();
        let turned = |(x, y): (f64, f64)| (cx + x * cos - y * sin, cy + x * sin + y * cos);
        let arrow = [(0.0, -5.0), (3.0, 3.0), (0.0, 1.2), (-3.0, 3.0)];
        o.area(arrow.map(turned).to_vec(), wall, None);
        o.mark(Mark::Text {
            text: "N".to_string(),
            at: turned((0.0, -7.0)),
            side: 0.5,
            height: 3.0,
            bold: true,
            turn: place.north,
            colour: o.pal.sheet("text").to_string(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drawing_is_made_once_and_every_floor_is_laid_along_its_room() {
        let text = include_str!("../../../tests/fixtures/flat/main.bimowl");
        let mut l = bimowl_core::resolve::MemLoader::default();
        l.0.insert("main.bimowl".to_string(), text.to_string());
        let p = bimowl_core::resolve::load_sources("main.bimowl", &l)
            .project
            .unwrap();
        let g = bimowl_geom::build(&p);
        let s = plan_svg(&p, &g, "L00", &palettes()[0], By::Finish).unwrap();
        assert!(s.len() < 60_000, "{}", s.len());
        let count = |w: &str| s.matches(w).count();
        // six chairs, one drawing; each is there with its id
        let chair = s
            .lines()
            .find(|l| l.contains("L00/piece/kitchen.chair.1"))
            .unwrap();
        let name = chair.split('"').nth(1).unwrap();
        assert_eq!(count(&format!("<use href=\"{name}\"")), 6);
        assert_eq!(count(&format!("<g id=\"{}\"", &name[1..])), 1);
        assert_eq!(count("data-id=\"L00/piece/"), 21);
        // all that is used is there
        for w in s.split("href=\"#").skip(1) {
            let id = w.split('"').next().unwrap();
            assert_eq!(count(&format!(" id=\"{id}\"")), 1, "{id}");
        }
    }

    #[test]
    fn a_floor_starts_at_the_longest_side() {
        let (turn, from) = laid(&square_ring(0.0, 0.0, 3000.0, 5000.0));
        assert_eq!(turn, 90.0);
        assert_eq!(from.x, 3000.0);
        let slanted = [
            (0.0, 0.0),
            (4000.0, 4000.0),
            (3000.0, 5000.0),
            (-1000.0, 1000.0),
        ];
        let slanted = slanted.map(|(x, y)| Point2::new(x, y));
        // up on the page is down in SVG
        assert_eq!(laid(&slanted).0, 135.0);
    }

    fn square_ring(x: Mm, y: Mm, w: Mm, h: Mm) -> Vec<Point2> {
        boxed(Point2::new(x + w / 2.0, y + h / 2.0), w, h)
    }

    #[test]
    fn every_palette_knows_every_colour_and_every_word_every_language() {
        let all = palettes();
        assert_eq!(
            all.iter().map(|p| p.name).collect::<Vec<_>>(),
            ["warm", "fresh", "grey"]
        );
        let keys = |p: &Palette| p.colours.keys().copied().collect::<Vec<_>>();
        for p in &all {
            assert_eq!(keys(p), keys(&all[0]), "{}", p.name);
            assert!(
                p.colours
                    .values()
                    .all(|c| c.len() == 6 && u32::from_str_radix(c, 16).is_ok())
            );
        }
        for l in ROOMS.lines().filter(|l| !l.starts_with('#')) {
            let w: Vec<&str> = l.split('|').map(str::trim).collect();
            assert_eq!(w.len(), 2 + LANGUAGES.len(), "{l}");
            assert!(w.iter().all(|x| !x.is_empty()), "{l}");
            let known = w[1] == "-" || all[0].colours.contains_key(&("room", w[1]));
            assert!(known, "{l}");
        }
        assert_eq!(word("kitchen", "tr"), Some(("cook", "Mutfak")));
    }

    #[test]
    fn a_name_stands_beside_what_is_in_the_room() {
        let ring = square_ring(0.0, 0.0, 4000.0, 3000.0);
        let r = Room {
            at: 0,
            id: String::new(),
            usage: "living",
            number: String::new(),
            ring: &ring,
            holes: &[],
            net: 12e6,
            whole: false,
        };
        let p = Project::default();
        let at = |busy: &[Vec<Point2>]| place(&p, &r, (busy, &[]), 50.0);
        let middle = at(&[]).unwrap();
        assert_eq!((middle.at.x, middle.at.y), (2000.0, 1500.0));
        let table = square_ring(1300.0, 1000.0, 1400.0, 1000.0);
        let l = at(std::slice::from_ref(&table)).unwrap();
        let (w, h) = paper(&l.lines);
        assert!(apart(&boxed(l.at, w * 50.0, h * 50.0), &table, 0.0));
        // a full room has no name on the plan, the legend counts it
        assert!(at(std::slice::from_ref(&ring)).is_none());
    }

    #[test]
    fn a_picture_fits_the_paper_it_leaves_free() {
        use bimowl_core::resolve::{MemLoader, load};
        let src = "building \"T\"\ngrid x A B at 0 4000\ngrid y 1 2 at 0 3000\nlevel L at 500 use t\n\
            type wall W thickness 200 material concrete\ntype slab S thickness 200 material concrete\n\
            type door D size 900x2100\nfinish bath floor tile\ntemplate t\n  slab S within A/1 .. B/2\n\
            \x20 wall W along *\n  door D on 1 between A and B\n  space bath within A/1 .. B/2 as bath\n";
        let (p, d) = load(
            "t.bimowl",
            &MemLoader([("t.bimowl".into(), src.into())].into()),
        );
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        let g = bimowl_geom::build(&p);
        let x = picture(&p, &g, "L", &palettes()[0], By::Finish).unwrap();
        let [_, _, w, h] = x.place;
        let (a, b) = x.corners;
        assert!((b.x - a.x - f64::from(w) * x.scale).abs() < 1e-6);
        assert!((b.y - a.y - f64::from(h) * x.scale).abs() < 1e-6);
        assert!(a.x < -100.0 && b.x > 4100.0 && a.y < -100.0 && b.y > 3100.0);
        assert_eq!((x.floor, x.cut), (500.0, 500.0 + CUT));
        assert!(x.floors.iter().any(|f| f.stuff.as_deref() == Some("tile")));
        assert!(!x.tops.is_empty());
        let named = |t: &str| {
            let is = |m: &Mark| matches!(m, Mark::Text { text, .. } if text == t);
            x.marks.iter().any(is)
        };
        assert!(named("Bathroom") && named("Tiles") && named("Total"));
        let svg = x.svg(b"Man");
        assert!(svg.contains("base64,TWFu\"") && svg.ends_with("</svg>\n"));
        assert_eq!(
            (base64(b"Ma"), base64(b"M")),
            ("TWE=".into(), "TQ==".into())
        );
    }
}
