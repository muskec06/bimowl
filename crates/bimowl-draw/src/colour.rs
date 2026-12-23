// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Coloured plans for a brochure: floors by use or by finish, soft shadows, furniture seen from
//! above, names and areas where nothing stands, a legend. An SVG sheet of its own; the technical
//! plan ([`crate::plan`]) gives walls, doors and windows, so both show the same building.

use crate::svg::{SCALES, SHEET, esc, f};
use crate::{CUT, Drawing, Shape, area, circle_points, outline, plan};
use bimowl_core::model::{ElementData, Finish, Kind, LANGUAGES, Mm, Point2, Project};
use bimowl_geom::poly::{covers, inside};
use bimowl_geom::{Geometry, Item, Profile, doors};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

const PALETTES: &str = include_str!("../../../assets/palettes.txt");
const ROOMS: &str = include_str!("../../../assets/rooms.txt");

/// Paper (mm): the edge, and the column of title and legend on the right.
const EDGE: f64 = 14.0;
const SIDE: f64 = 70.0;
/// Names and areas in paper mm, and what a letter takes of its height.
const NAME: f64 = 3.6;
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

    fn sheet(&self, word: &str) -> &'static str {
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
}

/// Group and name of a word of assets/rooms.txt.
fn word(key: &str, language: &str) -> Option<(&'static str, &'static str)> {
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
fn called(p: &Project, usage: &str) -> String {
    let own = p.labels.iter().find(|l| l.0 == usage).map(|l| l.1.clone());
    let known = || word(usage, &p.language).map(|w| w.1.to_string());
    own.or_else(known).unwrap_or_else(|| plain(usage))
}

/// m2 with one decimal, as the language writes it.
fn square(p: &Project, mm2: f64) -> String {
    let s = format!("{:.1}", mm2 / 1e6);
    let s = s.strip_suffix(".0").map_or(s.clone(), str::to_string);
    match p.language.as_str() {
        "tr" | "de" => format!("{} m²", s.replace('.', ",")),
        _ => format!("{s} m²"),
    }
}

struct Room<'a> {
    id: String,
    usage: &'a str,
    /// Number behind its name, when a level has several of a use.
    number: String,
    ring: &'a [Point2],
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
            id: it.id.to_string(),
            usage: &s.usage,
            number: if digits && own {
                end.to_string()
            } else {
                String::new()
            },
            ring,
            whole: false,
        })
    });
    let mut out: Vec<Room> = of.collect();
    for i in 0..out.len() {
        let a = &out[i];
        let whole = out
            .iter()
            .enumerate()
            .any(|(j, b)| j != i && b.area() < a.area() * 0.999 && covers(a.ring, b.ring));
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
            let l = (q.x - p.x).hypot(q.y - p.y);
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
    let size = square(p, r.area());
    let c = crate::centroid(r.ring);
    let (mut lo, mut hi) = (c, c);
    for q in r.ring {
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
    let far = |q: &Point2| (q.x - c.x).hypot(q.y - c.y);
    spots.sort_by(|a, b| far(a).total_cmp(&far(b)));
    for k in [1.0, 0.85, 0.7, 0.58] {
        let two = vec![(name.clone(), NAME * k), (size.clone(), NAME * SMALL * k)];
        let one = vec![(format!("{name}  {size}"), NAME * SMALL * k)];
        for (lines, rugs) in [(&two, &rugs[..]), (&two, &[]), (&one, &[])] {
            let (w, h) = paper(lines);
            let free = |q: &&Point2| {
                let b = boxed(**q, w * n, h * n);
                let wide = boxed(**q, (w + 2.0 * CLEAR) * n, (h + 2.0 * CLEAR) * n);
                wide.iter().all(|x| inside(*x, r.ring))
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

/// The sheet of a plan.
struct Sheet<'a> {
    s: String,
    pal: &'a Palette,
    /// Model to paper.
    n: f64,
    ox: f64,
    oy: f64,
}

impl Sheet<'_> {
    fn xy(&self, q: &Point2) -> (f64, f64) {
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

    fn text(&mut self, (x, y): (f64, f64), h: f64, more: &str, t: &str) {
        let _ = writeln!(
            self.s,
            "<text x=\"{}\" y=\"{}\" font-size=\"{}\"{more}>{}</text>",
            f(x),
            f(y),
            f(h),
            esc(t)
        );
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
                        let (s, k) = t.to_radians().sin_cos();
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

/// A lighter shade: floors are seen from above in full light.
fn light(x: Finish) -> String {
    hex(x
        .colour
        .map(|c| (f64::from(c) + (255.0 - f64::from(c)) * 0.5).round() as u8))
}

/// What marks a floor of some stuff.
fn pattern(stuff: Option<&str>) -> Option<&'static str> {
    match stuff? {
        "wood" | "timber" => Some("planks"),
        "tile" | "stone" => Some("tiles"),
        "paving" => Some("slabs"),
        _ => None,
    }
}

/// The coloured plan of a level; `None` if there is no such level or nothing on it.
pub fn plan_svg(p: &Project, g: &Geometry, level: &str, pal: &Palette, by: By) -> Option<String> {
    let lv = p.levels.iter().find(|l| l.name == level)?;
    let d = plan(p, g, level, CUT)?;
    let on: Vec<(usize, &Item)> = (g.items.iter().enumerate())
        .filter(|(i, _)| p.elements[*i].level == level)
        .collect();
    let rooms = rooms(p, &on);
    let cut = |x: &&crate::Prim| ["A-WALL-HATCH", "S-COLS-HATCH"].contains(&x.layer);
    let cut: Vec<(&Vec<Point2>, &str)> = (d.prims.iter().filter(cut))
        .filter_map(|x| match &x.shape {
            Shape::Hatch(r, stuff) => Some((r, stuff.as_str())),
            _ => None,
        })
        .collect();
    let slabs = || on.iter().filter(|(_, it)| it.kind == Kind::Slab);
    let mut b = [Mm::MAX, Mm::MAX, Mm::MIN, Mm::MIN];
    let floors = slabs()
        .flat_map(|(_, it)| &it.solids)
        .filter_map(|s| outline(&s.profile));
    let all = cut.iter().map(|c| c.0.as_slice()).chain(floors);
    for q in all.chain(rooms.iter().map(|r| r.ring)).flatten() {
        b = [b[0].min(q.x), b[1].min(q.y), b[2].max(q.x), b[3].max(q.y)];
    }
    if b[0] > b[2] {
        return None;
    }
    // the paper to the left of the legend
    let (w, h) = (SHEET.0 - SIDE - 2.0 * EDGE, SHEET.1 - 2.0 * EDGE);
    let fits = |n: &&f64| (b[2] - b[0]) / **n <= w && (b[3] - b[1]) / **n <= h;
    let steps: Vec<f64> = [50.0, 75.0, 100.0, 125.0, 150.0].into_iter().collect();
    let steps: Vec<f64> = (steps.into_iter())
        .chain(SCALES.into_iter().filter(|n| *n > 150.0))
        .collect();
    let n = *steps.iter().find(fits).unwrap_or(&steps[steps.len() - 1]);
    let mut o = Sheet {
        s: String::new(),
        pal,
        n,
        ox: EDGE + w / 2.0 - (b[0] + b[2]) / 2.0 / n,
        oy: EDGE + h / 2.0 + (b[1] + b[3]) / 2.0 / n,
    };
    let language = match p.language.is_empty() {
        true => LANGUAGES[0],
        false => &p.language,
    };
    let say = |w: &'static str| word(w, &p.language).map_or(w, |x| x.1);
    let title = format!("{} · {} {level}", p.name, say("@level"));
    head(&mut o, &title, language);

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
    let colour = |r: &Room| match (by, stuff(r)) {
        (By::Use, _) => shade(p, pal, r.usage),
        (By::Finish, Some(m)) => light(p.types.finish(m)),
        (By::Finish, None) => pal.sheet("floor").to_string(),
    };
    let order = rooms
        .iter()
        .filter(|r| r.whole)
        .chain(rooms.iter().filter(|r| !r.whole));
    for r in order {
        let c = if r.whole {
            pal.sheet("floor").to_string()
        } else {
            colour(r)
        };
        o.fill(
            &[r.ring],
            &format!(" fill=\"#{c}\" data-id=\"{}\"", esc(&r.id)),
        );
        if let Some(x) = pattern(stuff(r)).filter(|_| !r.whole) {
            o.fill(&[r.ring], &format!(" fill=\"url(#{x})\""));
        }
    }
    // a stair well or lift is open
    for s in slabs().flat_map(|(_, it)| &it.solids) {
        for hole in rings(&s.profile).iter().skip(1) {
            let c = o.pal.sheet("outside");
            o.fill(&[hole], &format!(" fill=\"#{c}\""));
        }
    }
    o.close();
    o.open("thin");
    o.lines(&d, &["A-STAIR", "A-PRKG", "A-HRAL"]);
    o.close();

    // furniture, from the floor up; rugs lie flat
    let mut pieces: Vec<&Item> = on
        .iter()
        .filter(|(_, it)| it.kind == Kind::Piece && !it.parts.is_empty())
        .map(|x| x.1)
        .collect();
    let flat = |it: &Item| it.solids.iter().all(|s| s.z1 - s.z0 < 50.0);
    pieces.sort_by_key(|it| !flat(it));
    o.open("piece");
    for it in pieces.iter().filter(|it| flat(it)) {
        piece(&mut o, p, it, by);
    }
    o.close();
    // shadows of walls and pieces on what lies below
    let moved = |r: &[Point2]| -> Vec<Point2> {
        let to = |q: &Point2| Point2::new(q.x + FALL.0, q.y + FALL.1);
        r.iter().map(to).collect()
    };
    o.open("shade");
    for (r, m) in &cut {
        if *m != "glass" {
            o.fill(&[&moved(r)], "");
        }
    }
    for it in pieces.iter().filter(|it| !flat(it)) {
        for r in it.solids.iter().filter_map(|s| outline(&s.profile)) {
            o.fill(&[&moved(r)], "");
        }
    }
    o.close();
    o.open("piece");
    for it in pieces.iter().filter(|it| !flat(it)) {
        piece(&mut o, p, it, by);
    }
    o.close();

    // walls, windows, doors
    o.open("low");
    o.lines(&d, &["A-WALL-PRJ"]);
    o.close();
    o.open("wall");
    for (r, m) in &cut {
        let more = if *m == "glass" {
            " class=\"glass\""
        } else {
            ""
        };
        o.fill(&[r], more);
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
    o.open("thin");
    o.lines(&d, &["A-DOOR"]);
    o.close();

    // names and areas
    let mut rugs: Vec<Vec<Point2>> = Vec::new();
    let mut busy: Vec<Vec<Point2>> = cut.iter().map(|c| c.0.clone()).collect();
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
    for r in rooms.iter().filter(|r| !r.whole) {
        let Some(l) = place(p, r, (&busy, &rugs), n) else {
            left_out += 1;
            continue;
        };
        let (x, y) = o.xy(&l.at);
        let total = paper(&l.lines).1;
        let mut top = y - total / 2.0;
        let _ = writeln!(o.s, "<g data-id=\"{}\">", esc(&r.id));
        for (k, (t, h)) in l.lines.iter().enumerate() {
            let more = if k == 0 { " class=\"b\"" } else { "" };
            o.text((x, top + line_height(*h) / 2.0), *h, more, t);
            top += line_height(*h);
        }
        o.s.push_str("</g>\n");
    }
    o.close();

    // legend: what the colours are, largest first
    let mut sums: Vec<(String, String, Option<&str>, f64)> = Vec::new();
    for r in rooms.iter().filter(|r| !r.whole) {
        let t = match by {
            By::Use => called(p, r.usage),
            By::Finish => match stuff(r) {
                Some(m) => word(&format!("={m}"), &p.language).map_or(plain(m), |w| w.1.into()),
                None => say("@none").to_string(),
            },
        };
        match sums.iter_mut().find(|s| s.0 == t) {
            Some(s) => s.3 += r.area(),
            None => sums.push((t, colour(r), stuff(r), r.area())),
        }
    }
    sums.sort_by(|a, b| b.3.total_cmp(&a.3).then_with(|| a.0.cmp(&b.0)));
    side(&mut o, p, lv, &sums, say);
    if left_out > 0 {
        let _ = writeln!(o.s, "<!-- {left_out} rooms too small for a name -->");
    }
    o.s.push_str("</svg>\n");
    Some(o.s)
}

/// Styles, the filter of the shadows and the marks of floors.
fn head(o: &mut Sheet, title: &str, language: &str) {
    let c = |w: &str| o.pal.sheet(w);
    let (wall, line, text) = (c("wall"), c("line"), c("text"));
    let blur = 60.0 / o.n;
    // boards of 180 mm, tiles of 600, slabs of 1000
    let mark = |id: &str, w: Mm, h: Mm, d: String| {
        let (w, h) = (f(w / o.n), f(h / o.n));
        format!(
            "<pattern id=\"{id}\" width=\"{w}\" height=\"{h}\" patternUnits=\"userSpaceOnUse\"><path d=\"{d}\" fill=\"none\" stroke=\"#{line}\" stroke-width=\".08\" stroke-opacity=\".35\"/></pattern>"
        )
    };
    let m = |v: Mm| f(v / o.n);
    let planks = format!(
        "M0,0H{}M0,{}H{}M{},0V{}M{},{}V{}",
        m(2400.0),
        m(180.0),
        m(2400.0),
        m(700.0),
        m(180.0),
        m(1900.0),
        m(180.0),
        m(360.0)
    );
    let net = |v: Mm| format!("M0,0H{}M0,0V{}", m(v), m(v));
    let marks = [
        mark("planks", 2400.0, 360.0, planks),
        mark("tiles", 600.0, 600.0, net(600.0)),
        mark("slabs", 1000.0, 1000.0, net(1000.0)),
    ];
    o.s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}mm\" height=\"{h}mm\" viewBox=\"0 0 {w} {h}\" xml:lang=\"{language}\">\n\
         <title>{}</title>\n<style>\n\
         text{{font-family:Inter,'Segoe UI',Helvetica,Arial,sans-serif;fill:#{text};dominant-baseline:central}}\n\
         .name text{{text-anchor:middle}}.b{{font-weight:600}}.end{{text-anchor:end}}\n\
         .thin path{{fill:none;stroke:#{line};stroke-width:.13;stroke-linejoin:round}}\n\
         .low path{{fill:#{wall};fill-opacity:.35}}\n\
         .wall path{{fill:#{wall};stroke:#{wall};stroke-width:.12}}\n\
         .wall .glass,.window path{{fill:#{glass};stroke:#{wall};stroke-width:.13}}\n\
         .piece path{{stroke:#{line};stroke-width:.08;stroke-linejoin:round}}\n\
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
        paper = c("paper"),
    );
}

/// A piece from above: its parts from the lowest top to the highest.
fn piece(o: &mut Sheet, p: &Project, it: &Item, by: By) {
    let own = p.elements.iter().find(|e| e.id() == it.id).and_then(|e| {
        let worn = p
            .types
            .worn
            .get(&(Kind::Piece, e.type_name()?.to_string()))?;
        worn.look.as_deref()
    });
    let mut tops: Vec<(Mm, &Profile, String)> = Vec::new();
    for part in &it.parts {
        // the author's look counts where the finishes are shown
        let c = match own.filter(|_| by == By::Finish && !part.own) {
            Some(look) => hex(p.types.finish(look).colour),
            None => o.pal.get("piece", &part.material).to_string(),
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
    o.text((x, y), fit(&p.name, 7.0), " class=\"b\"", &p.name);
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
    o.text((x, y), fit(&t, 4.0), "", &t);
    y += 12.0;
    let row = (7.0_f64).min((SHEET.1 - EDGE - 40.0 - y) / (sums.len() as f64 + 1.0));
    let h = (row * 0.5).min(3.2);
    for (t, c, stuff, a) in sums {
        let sw = row * 0.62;
        let at = format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\".6\" stroke=\"#{line}\" stroke-width=\".1\"",
            f(x),
            f(y - sw / 2.0),
            f(sw * 1.4),
            f(sw)
        );
        let _ = writeln!(o.s, "{at} fill=\"#{c}\"/>");
        if let Some(m) = pattern(*stuff) {
            let _ = writeln!(o.s, "{at} fill=\"url(#{m})\"/>");
        }
        let from = x + sw * 1.4 + 2.5;
        let size = square(p, *a);
        let room = end - from - size.chars().count() as f64 * h * LETTER - 2.0;
        let small = h.min(room / (t.chars().count().max(1) as f64 * LETTER));
        o.text((from, y), small, "", t);
        o.text((end, y), h, " class=\"end\"", &size);
        y += row;
    }
    if !sums.is_empty() {
        let rule = f(y - row / 2.0);
        let _ = writeln!(
            o.s,
            "<path d=\"M{},{rule}H{}\" stroke=\"#{line}\" stroke-width=\".15\"/>",
            f(x),
            f(end)
        );
        o.text((x, y), h, " class=\"b\"", say("@total"));
        let total: f64 = sums.iter().map(|s| s.3).sum();
        o.text((end, y), h, " class=\"end b\"", &square(p, total));
    }
    // scale bar: whole metres, about a third of the column long
    let step = [1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0];
    let most = |m: &&f64| **m * 1000.0 / o.n <= 24.0;
    let m = *step.iter().rev().find(most).unwrap_or(&1.0);
    let l = m * 1000.0 / o.n;
    let y = SHEET.1 - EDGE - 6.0;
    let wall = o.pal.sheet("wall");
    let _ = writeln!(
        o.s,
        "<path d=\"M{x0},{y0}h{l}v1.2h-{l}z\" fill=\"#{wall}\"/><path d=\"M{x1},{y0}h{l}v1.2h-{l}z\" fill=\"none\" stroke=\"#{wall}\" stroke-width=\".15\"/>",
        x0 = f(x),
        x1 = f(x + l),
        y0 = f(y),
        l = f(l)
    );
    o.text(
        (x + 2.0 * l + 2.0, y + 0.6),
        2.6,
        "",
        &format!("{} m", 2.0 * m),
    );
    o.text((x, y + 5.0), 2.6, "", &format!("1:{} (A3)", o.n));
    if let Some(place) = &p.site.place {
        let (cx, cy) = (end - 6.0, y - 2.0);
        let _ = writeln!(
            o.s,
            "<g transform=\"rotate({} {cx} {cy})\"><path d=\"M{cx},{}l3,8l-3,-1.8l-3,1.8z\" fill=\"#{wall}\"/><text x=\"{cx}\" y=\"{}\" font-size=\"3\" text-anchor=\"middle\" class=\"b\">N</text></g>",
            f(place.north),
            f(cy - 5.0),
            f(cy - 7.0),
            cx = f(cx),
            cy = f(cy)
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            id: String::new(),
            usage: "living",
            number: String::new(),
            ring: &ring,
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
}
