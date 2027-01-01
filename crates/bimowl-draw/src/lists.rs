// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Lists as sheets: every type of door and window once, seen from outside, with its sizes, panes, way of
//! opening and number, and the rooms with their size and finishes. The numbers are those of `qto` (D-173).

use crate::{Drawing, Shape, say, svg};
use bimowl_core::model::{ElementData, Frame, Kind, Mm, Point2, Project};
use bimowl_geom::Geometry;
use bimowl_geom::layers::Slabs;
use bimowl_qto::{Face, Measure, Row, Takeoff, takeoff};

/// What the paper holds beside border and title, in mm.
pub(crate) const PAPER: (Mm, Mm) = (386.0, 238.0);
/// Text and rows of tables on paper.
pub(crate) const TALL: Mm = 2.5;
pub(crate) const ROW: Mm = 5.0;
/// Room beside and under a picture for its dimensions.
const BESIDE: Mm = 16.0;
const UNDER: Mm = 11.0;
/// Between two rows of pictures, and between two tables.
pub(crate) const GAP: Mm = 8.0;

/// One list: its sheets, and its rows as CSV.
pub struct List {
    pub name: String,
    pub sheets: Vec<Drawing>,
    pub csv: String,
}

/// The lists of doors, windows and rooms, those that have something in them.
pub fn lists(p: &Project, g: &Geometry) -> Vec<List> {
    let t = takeoff(p, g);
    let mut out = Vec::new();
    for (kind, name) in [(Kind::Door, "doors"), (Kind::Window, "windows")] {
        let all = types(p, &t, kind);
        if !all.is_empty() {
            out.push(List {
                name: name.into(),
                sheets: pictures(p, &all, name),
                csv: types_csv(p, &all, kind),
            });
        }
    }
    let all = rooms(p, g, &t);
    if !all.is_empty() {
        out.push(List {
            name: "rooms".into(),
            sheets: tables(p, &all),
            csv: rooms_csv(&all),
        });
    }
    out
}

/// A type of door or window.
struct Type<'a> {
    kind: Kind,
    name: &'a str,
    width: Mm,
    height: Mm,
    /// Those of its windows, the most common one first; none for doors and in roofs.
    sills: Vec<Mm>,
    frame: &'a Frame,
    /// How it opens; empty if the model does not say.
    opens: &'static str,
    look: Option<&'a str>,
    /// W/m²K, if the model says it.
    u: Option<f64>,
    fire: Option<&'a bimowl_core::model::Fire>,
    sound: Option<&'a bimowl_core::model::Sound>,
    /// Its number on each level of the model.
    on: Vec<usize>,
}

impl Type<'_> {
    fn all(&self) -> usize {
        self.on.iter().sum()
    }

    fn glass(&self) -> f64 {
        let sill = self.kind == Kind::Window;
        self.frame.glass_area(self.width, self.height, sill) / 1e6
    }

    /// Leaves of a door as plans show them.
    fn leaves(&self) -> u32 {
        match self.opens {
            "slide" if self.frame.tracks => self.frame.panes.0,
            "slide" => 2,
            _ => self.frame.panes.0.min(2),
        }
    }

    fn made(&self, p: &Project) -> String {
        let mut words = vec![self.frame.material.as_str()];
        words.extend(self.look.filter(|l| *l != self.frame.material));
        if self.frame.glass {
            words.push("glass");
        }
        words.retain(|w| !w.is_empty());
        let mut words: Vec<String> = words.iter().map(|w| say::stuff(p, w)).collect();
        words.extend(self.u.map(|u| format!("U {u} W/m²K")));
        words.extend(self.fire.map(|f| f.to_string()));
        words.extend(self.sound.map(|x| format!("{x} dB")));
        words.join(", ")
    }
}

fn types<'a>(p: &'a Project, t: &Takeoff, kind: Kind) -> Vec<Type<'a>> {
    let mut out = Vec::new();
    for ((k, name), _) in t.by_type() {
        if k != kind {
            continue;
        }
        let known = match kind {
            Kind::Door => p.types.door.get_key_value(&name).map(|(n, d)| {
                let opens = if d.slides { "slide" } else { "turn" };
                (n, d.width, d.height, &d.frame, opens)
            }),
            _ => p.types.window.get_key_value(&name).map(|(n, w)| {
                let opens = w.opens.unwrap_or_default();
                (n, w.width, w.height, &w.frame, opens)
            }),
        };
        let Some((name, width, height, frame, opens)) = known else {
            continue;
        };
        let mut on = vec![0; p.levels.len()];
        for r in t.rows.iter().filter(|r| r.kind == kind) {
            if let Some(l) = p.levels.iter().position(|l| l.name == r.level)
                && r.type_name == *name
            {
                on[l] += 1;
            }
        }
        let mut sills: Vec<(Mm, usize)> = Vec::new();
        for e in &p.elements {
            let ElementData::Window(w) = &e.data else {
                continue;
            };
            if kind != Kind::Window || w.window_type != *name || w.lies.is_some() {
                continue;
            }
            let own = p.types.window.get(name).map_or(0.0, |t| t.sill);
            let sill = w.sill.unwrap_or(own);
            match sills.iter_mut().find(|s| (s.0 - sill).abs() < 0.5) {
                Some(s) => s.1 += 1,
                None => sills.push((sill, 1)),
            }
        }
        if let Some(d) = p
            .types
            .door
            .get(name)
            .filter(|d| kind == Kind::Door && d.hatch())
        {
            sills.push((d.sill, 1));
        }
        sills.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.total_cmp(&b.0)));
        let worn = p.types.worn.get(&(kind, name.clone()));
        out.push(Type {
            kind,
            name,
            width,
            height,
            sills: sills.into_iter().map(|s| s.0).collect(),
            frame,
            opens,
            look: worn.and_then(|w| w.look.as_deref()),
            u: p.types.u.get(&(kind, name.clone())).copied(),
            fire: p.types.fire.get(&(kind, name.clone())),
            sound: p.types.sound.get(&(kind, name.clone())),
            on,
        });
    }
    out
}

/// `L00 2, L01..L05 15 each`.
fn levels(p: &Project, on: &[usize]) -> String {
    let mut runs: Vec<(usize, Vec<&str>)> = Vec::new();
    let mut last = 0;
    for (l, &n) in p.levels.iter().zip(on) {
        match runs.last_mut() {
            Some(r) if n > 0 && last == n => r.1.push(&l.name),
            _ if n > 0 => runs.push((n, vec![&l.name])),
            _ => {}
        }
        last = n;
    }
    let each = runs.iter().map(|(n, on)| {
        let (on, n, one) = (p.level_ranges(on), n.to_string(), on.len() == 1);
        match one {
            true => format!("{on} {n}"),
            false => say::say(&p.language, "{0} {1} each", &[&on, &n]),
        }
    });
    each.collect::<Vec<_>>().join(", ")
}

/// A length without needless digits.
fn mm(v: Mm) -> String {
    format!("{}", (v * 10.0).round() / 10.0)
}

/// Joins what fits into lines of so many letters, broken after commas.
fn wrap(t: &str, letters: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for w in t.split(", ") {
        match out.last_mut() {
            Some(l) if l.chars().count() + w.chars().count() + 2 <= letters => {
                *l += ", ";
                *l += w;
            }
            Some(l) => {
                l.push(',');
                out.push(w.to_string());
            }
            None => out.push(w.to_string()),
        }
    }
    out
}

/// How wide a text stands on paper.
pub(crate) fn long(t: &str) -> Mm {
    0.6 * TALL * t.chars().count() as f64
}

/// About as wide as it comes out in the letters of the sheets.
pub(crate) fn wide(t: &str) -> Mm {
    let one = |c: char| match c {
        'i' | 'j' | 'l' | 'ı' | '.' | ',' | ':' | '\'' | '|' | ' ' => 0.27,
        'f' | 'r' | 't' | '-' | '1' | '/' | '(' | ')' => 0.38,
        'm' | 'w' | 'M' | 'W' | '%' => 0.86,
        c if c.is_uppercase() => 0.7,
        _ => 0.57,
    };
    TALL * t.chars().map(one).sum::<f64>()
}

/// Paper with its own millimetres: `n` of the model for each.
pub(crate) struct Sheet {
    n: f64,
    pub d: Drawing,
}

impl Sheet {
    pub(crate) fn new(p: &Project, what: &str, n: f64) -> Sheet {
        Sheet {
            n,
            d: Drawing {
                title: say::say(&p.language, &format!("{{0}} {what}"), &[&p.name]),
                language: p.language.clone(),
                ..Drawing::default()
            },
        }
    }

    fn at(&self, x: Mm, y: Mm) -> Point2 {
        Point2::new(x * self.n, y * self.n)
    }

    fn line(&mut self, layer: &'static str, a: (Mm, Mm), b: (Mm, Mm)) {
        let s = Shape::Line(self.at(a.0, a.1), self.at(b.0, b.1));
        self.d.push(layer, None, s);
    }

    pub(crate) fn rect(&mut self, layer: &'static str, (x, y): (Mm, Mm), (w, h): (Mm, Mm)) {
        let ring = [(x, y), (x + w, y), (x + w, y + h), (x, y + h)];
        let ring = ring.iter().map(|q| self.at(q.0, q.1)).collect();
        self.d.push(layer, None, Shape::Polygon(ring));
    }

    pub(crate) fn text(&mut self, at: (Mm, Mm), t: &str) {
        if !t.is_empty() {
            let at = self.at(at.0, at.1);
            // 100 for each millimetre on paper, more where small scales make texts small
            let s = Shape::Text(at, 100.0 * TALL * (self.n / 200.0).max(1.0), t.to_string());
            self.d.push("A-ANNO", None, s);
        }
    }

    /// A table with ruled lines whose upper left corner is `(x, y)`; a row is as high as its longest cell.
    pub(crate) fn table(&mut self, (x, y): (Mm, Mm), widths: &[Mm], rows: &[Vec<Vec<String>>]) {
        let wide: Mm = widths.iter().sum();
        let mut top = y;
        self.line("A-ANNO", (x, y), (x + wide, y));
        for r in rows {
            let high = height(r);
            let mut left = x;
            for (cell, w) in r.iter().zip(widths) {
                let first = top - (high - ROW * cell.len() as f64) / 2.0 - ROW / 2.0;
                for (i, t) in cell.iter().enumerate() {
                    self.text((left + w / 2.0, first - ROW * i as f64), t);
                }
                left += w;
            }
            top -= high;
            self.line("A-ANNO", (x, top), (x + wide, top));
        }
        let mut left = x;
        self.line("A-ANNO", (x, y), (x, top));
        for w in widths {
            left += w;
            self.line("A-ANNO", (left, y), (left, top));
        }
    }
}

pub(crate) fn height(row: &[Vec<String>]) -> Mm {
    ROW * row.iter().map(Vec::len).max().unwrap_or(1).max(1) as f64
}

/// The upper end of a type over its floor.
fn top(t: &Type) -> Mm {
    t.sills.first().copied().unwrap_or(0.0).max(0.0) + t.height
}

/// Width of a type's column at a scale.
fn column(t: &Type, n: f64) -> Mm {
    (t.width / n + BESIDE + 6.0).max(46.0)
}

/// What stands under the picture of a type, beside [`words`].
fn cells(p: &Project, t: &Type, wide: Mm) -> Vec<Vec<String>> {
    let letters = ((wide - 3.0) / (0.6 * TALL)) as usize;
    let mut out = vec![
        t.name.to_string(),
        format!("{} x {}", mm(t.width), mm(t.height)),
    ];
    let panes = format!("{} x {}", t.frame.panes.0, t.frame.panes.1);
    if t.kind == Kind::Window {
        let sills: Vec<String> = t.sills.iter().map(|s| mm(*s)).collect();
        out.push(if sills.is_empty() {
            say::word(&p.language, "in a roof").into()
        } else {
            sills.join(", ")
        });
    } else {
        let leaves = t.leaves().to_string();
        out.push(match t.sills.first() {
            Some(s) => format!("{leaves}, {} {}", say::word(&p.language, "sill"), mm(*s)),
            None => leaves,
        });
    }
    out.push(panes);
    out.push(match t.opens {
        "" => "-".into(),
        w => say::word(&p.language, w).to_string(),
    });
    out.push(t.made(p));
    out.push(levels(p, &t.on));
    out.push(t.all().to_string());
    out.iter().map(|x| wrap(x, letters)).collect()
}

fn words(kind: Kind) -> [&'static str; 8] {
    let third = if kind == Kind::Window {
        "sill"
    } else {
        "leaves"
    };
    [
        "type",
        "size",
        third,
        "panes",
        "opens",
        "made of",
        "on levels",
        "in all",
    ]
}

/// Sheets with every type once, those of one scale together.
fn pictures(p: &Project, all: &[Type], name: &str) -> Vec<Drawing> {
    let label = 18.0;
    // the table of a column on its own; what stands beside it can only make it higher
    let own = |t: &Type, n: f64| -> Mm {
        let rows = cells(p, t, column(t, n));
        rows.iter().map(|r| ROW * r.len() as f64).sum()
    };
    let fits = |t: &Type, n: f64| {
        label + column(t, n) <= PAPER.0 && top(t) / n + UNDER + 2.0 + own(t, n) <= PAPER.1
    };
    let scale = |t: &Type| {
        let last = svg::SCALES[svg::SCALES.len() - 1];
        svg::SCALES
            .into_iter()
            .find(|n| fits(t, *n))
            .unwrap_or(last)
    };
    let mut out = Vec::new();
    for n in svg::SCALES {
        let of: Vec<&Type> = all.iter().filter(|t| scale(t) == n).collect();
        let mut bands: Vec<Vec<&Type>> = Vec::new();
        let mut wide = 0.0;
        for t in of {
            let w = column(t, n);
            match bands.last_mut() {
                Some(b) if wide + w <= PAPER.0 => b.push(t),
                _ => {
                    bands.push(vec![t]);
                    wide = label;
                }
            }
            wide += w;
        }
        let mut y = -PAPER.1;
        let mut sheet: Option<Sheet> = None;
        for b in bands {
            let picture = b.iter().map(|t| top(t)).fold(0.0, Mm::max) / n;
            let columns: Vec<Vec<Vec<String>>> =
                b.iter().map(|t| cells(p, t, column(t, n))).collect();
            let rows: Vec<Vec<Vec<String>>> = (words(b[0].kind).iter().enumerate())
                .map(|(i, w)| {
                    let mut r = vec![vec![say::word(&p.language, w).to_string()]];
                    r.extend(columns.iter().map(|c| c[i].clone()));
                    r
                })
                .collect();
            let table: Mm = rows.iter().map(|r| height(r)).sum();
            let high = picture + UNDER + table;
            if sheet.is_none() || y - high < -PAPER.1 {
                out.extend(sheet.take().map(|s| s.d));
                sheet = Some(Sheet::new(p, name, n));
                y = 0.0;
            }
            let Some(s) = sheet.as_mut() else { continue };
            let floor = y - picture;
            let mut x = label;
            for t in &b {
                let w = column(t, n);
                face(s, t, (x + (w + BESIDE - 6.0 - t.width / n) / 2.0, floor));
                x += w;
            }
            let mut widths = vec![label];
            widths.extend(b.iter().map(|t| column(t, n)));
            s.table((0.0, floor - UNDER), &widths, &rows);
            y -= high + GAP;
        }
        out.extend(sheet.map(|s| s.d));
    }
    for d in &mut out {
        note(d);
    }
    out
}

/// Says what the dashed lines mean, under the last table.
fn note(d: &mut Drawing) {
    if d.prims.iter().any(|x| x.layer == "A-OPNG") {
        let n = svg::scale(d);
        let (x0, y0, x1, _) = d.bounds();
        let at = Point2::new((x0 + x1) / 2.0, y0 - 4.0 * n);
        let t = "Seen from outside. Dashed lines run from the hinges to the handle; hinges left or right: see the plans.";
        d.push(
            "A-ANNO",
            None,
            Shape::Text(at, 80.0 * TALL, say::word(&d.language, t).into()),
        );
    }
}

/// One type from outside, its lower left corner over `(x, floor)`: frame, panes, how it opens, its sizes.
fn face(s: &mut Sheet, t: &Type, (x, floor): (Mm, Mm)) {
    let n = s.n;
    let layer = match t.kind {
        Kind::Window => "A-GLAZ",
        _ => "A-DOOR",
    };
    let sill = t.sills.first().copied().unwrap_or(0.0);
    let (w, h, z) = (t.width / n, t.height / n, floor + sill / n);
    let window = t.kind == Kind::Window;
    s.rect(layer, (x, z), (w, h));
    let f = t.frame.width / n;
    let (pw, ph) = t.frame.pane(t.width, t.height, window);
    let (pw, ph) = (pw / n, ph / n);
    let foot = if window { f } else { 0.0 };
    let (across, up) = t.frame.panes;
    let mut panes = Vec::new();
    if pw > 0.0 && ph > 0.0 {
        for j in 0..up {
            for i in 0..across {
                let at = (
                    x + f + f64::from(i) * (pw + f),
                    z + foot + f64::from(j) * (ph + f),
                );
                s.rect(layer, at, (pw, ph));
                panes.push((i, at));
            }
        }
    }
    let left = |i: u32| across == 1 || i < across.div_ceil(2);
    if window {
        for (i, at) in panes {
            opening(s, t.opens, at, (pw, ph), left(i));
        }
    } else {
        let leaves = t.leaves();
        // each beside the bar between them, if there is one
        let bar = if leaves == across { f } else { 0.0 };
        let wide = (w - 2.0 * f - bar * f64::from(leaves - 1)) / f64::from(leaves);
        for i in 0..leaves {
            let at = (x + f + f64::from(i) * (wide + bar), z);
            // of sashes on tracks every other one slides, before the one on its left
            if !t.frame.tracks || i % 2 == 1 {
                let left = i == 0 || t.frame.tracks;
                opening(s, t.opens, at, (wide, h - f), left);
            }
        }
    }
    // the floor, and the sizes
    if !window || !t.sills.is_empty() {
        s.line("A-WALL-PRJ", (x - 3.0, floor), (x + w + 3.0, floor));
    }
    let (at, none) = (
        |x: Mm, y: Mm| Point2::new(x * n, y * n),
        Point2::new(0.0, 0.0),
    );
    let mut dims = vec![
        (at(x, floor), at(x + w, floor), -5.0 * n),
        (at(x, z), at(x, z + h), 6.0 * n),
    ];
    if sill > 1.0 {
        dims.push((at(x, floor), at(x, z), 6.0 * n));
    }
    for (a, b, off) in dims {
        s.d.push("A-DIMS", None, Shape::Dim(a, b, off, none));
    }
}

/// How a leaf or pane opens: lines from its hinges to its handle, or an arrow the way it slides.
/// `left`: the hinges are there, or it goes there.
fn opening(s: &mut Sheet, opens: &str, (x, y): (Mm, Mm), (w, h): (Mm, Mm), left: bool) {
    let layer = "A-OPNG";
    if ["turn", "tilt-turn"].contains(&opens) {
        let (hinge, handle) = if left { (x, x + w) } else { (x + w, x) };
        s.line(layer, (hinge, y + h), (handle, y + h / 2.0));
        s.line(layer, (hinge, y), (handle, y + h / 2.0));
    }
    if ["tilt", "tilt-turn"].contains(&opens) {
        s.line(layer, (x, y), (x + w / 2.0, y + h));
        s.line(layer, (x + w, y), (x + w / 2.0, y + h));
    }
    if opens == "slide" {
        let (from, to) = (x + 0.25 * w, x + 0.75 * w);
        let (from, to) = if left { (to, from) } else { (from, to) };
        let (mid, head) = (y + h / 2.0, 0.12 * w * (from - to).signum());
        s.line("A-WALL-PRJ", (from, mid), (to, mid));
        for k in [-0.6, 0.6] {
            let end = (to + head, mid + k * head);
            s.line("A-WALL-PRJ", (to, mid), end);
        }
    }
}

/// What says `opens`, `size` and the rest of a type, one line each.
fn types_csv(p: &Project, all: &[Type], kind: Kind) -> String {
    let window = kind == Kind::Window;
    let mut out = String::from("type,width_mm,height_mm,");
    out += if window { "sill_mm" } else { "leaves" };
    out += ",panes_across,panes_up,opens,frame,look,glass_m2,u,count";
    for l in &p.levels {
        out += &format!(",{}", quoted(&l.name));
    }
    out.push('\n');
    for t in all {
        let sills: Vec<String> = t.sills.iter().map(|s| mm(*s)).collect();
        let third = if window {
            sills.join(" ")
        } else {
            t.leaves().to_string()
        };
        out += &format!(
            "{},{},{},{third},{},{},{},{},{},{:.3},{},{}",
            quoted(t.name),
            mm(t.width),
            mm(t.height),
            t.frame.panes.0,
            t.frame.panes.1,
            t.opens,
            quoted(&t.frame.material),
            quoted(t.look.unwrap_or_default()),
            t.glass(),
            t.u.map_or(String::new(), |u| u.to_string()),
            t.all()
        );
        for n in &t.on {
            out += &format!(",{n}");
        }
        out.push('\n');
    }
    out
}

fn quoted(t: &str) -> String {
    match t.contains([',', '"', '\n']) {
        true => format!("\"{}\"", t.replace('"', "\"\"")),
        false => t.to_string(),
    }
}

pub(crate) struct Room {
    /// Number of its element.
    pub at: usize,
    level: String,
    name: String,
    usage: String,
    pub area: f64,
    /// Clear, in m.
    pub height: f64,
    /// Its highest place under a slope, in m.
    pub top: Option<f64>,
    /// Floor, walls, ceiling, skirting.
    wears: [String; 4],
    /// Lies in a larger space of another use, such as a flat.
    within: bool,
}

/// What the list of rooms says about each.
pub(crate) fn facts(p: &Project, g: &Geometry) -> Vec<Room> {
    rooms(p, g, &takeoff(p, g))
}

/// Its floor, walls, ceiling and skirting in words; empty for none.
pub(crate) fn wears(p: &Project, r: &Room) -> [String; 4] {
    r.wears.each_ref().map(|w| match w.as_str() {
        "" => String::new(),
        w => say::stuff(p, w),
    })
}

fn rooms(p: &Project, g: &Geometry, t: &Takeoff) -> Vec<Room> {
    let slabs = Slabs::new(p, &g.items);
    let mut out = Vec::new();
    for (at, ((e, it), r)) in (p.elements.iter().zip(&g.items).zip(&t.rows)).enumerate() {
        let ElementData::Space(s) = &e.data else {
            continue;
        };
        let of = |r: &Row, m| r.get(m).unwrap_or(0.0);
        let f = p.worn(e);
        let word = |x: Option<&Option<String>>| x.cloned().flatten().unwrap_or_default();
        let drop = f.map_or(0.0, |f| f.drop);
        out.push(Room {
            at,
            level: e.level.clone(),
            name: e.name.clone(),
            usage: s.usage.clone(),
            area: r.get(Measure::NetArea).unwrap_or(of(r, Measure::Area)),
            height: (slabs.headroom(&e.level, it) - drop).max(0.0) / 1000.0,
            top: (!it.loft.is_empty()).then(|| (it.top() - it.solids[0].z0) / 1000.0),
            wears: [
                word(f.map(|f| &f.floor)),
                word(f.map(|f| &f.walls)),
                word(f.map(|f| &f.ceiling)),
                word(f.map(|f| &f.skirting)),
            ],
            within: r.within.is_some(),
        });
    }
    let place = |r: &Room| p.levels.iter().position(|l| l.name == r.level);
    out.sort_by_key(place);
    out
}

/// Tables of the rooms; the same room on several levels is one row.
fn tables(p: &Project, all: &[Room]) -> Vec<Drawing> {
    let mut rows: Vec<(Vec<&str>, usize, Vec<String>)> = Vec::new();
    for r in all {
        let mut cells = vec![
            say::name(p, &r.name),
            say::usage(p, &r.usage),
            say::decimal(&p.language, format!("{:.2}", r.area)),
            say::decimal(&p.language, format!("{:.2}", r.height)),
        ];
        cells.extend(r.wears[..3].iter().map(|w| say::stuff(p, w)));
        match rows.iter_mut().find(|x| x.2 == cells) {
            Some(x) => {
                if x.0.last() != Some(&r.level.as_str()) {
                    x.0.push(&r.level);
                }
                x.1 += 1;
            }
            None => rows.push((vec![&r.level], 1, cells)),
        }
    }
    let head = [
        "level", "room", "use", "number", "m2 each", "height m", "floor", "walls", "ceiling",
    ];
    let bare = all
        .iter()
        .all(|r| r.wears[..3].iter().all(String::is_empty));
    let columns = if bare { 6 } else { 9 };
    let mut table: Vec<Vec<Vec<String>>> = Vec::new();
    for (on, n, c) in &rows {
        let first = wrap(&p.level_ranges(on), 14);
        let mut r = vec![first, vec![c[0].clone()], vec![c[1].clone()]];
        r.push(vec![n.to_string()]);
        r.extend(c[2..].iter().map(|x| vec![x.clone()]));
        r.truncate(columns);
        table.push(r);
    }
    // a flat holds its rooms: counted once
    let outer = || all.iter().filter(|r| !r.within);
    let inner = all.len() - outer().count();
    let sum: f64 = outer().map(|r| r.area).sum();
    let mut total = vec![vec![String::new()]; columns];
    total[0] = vec![say::word(&p.language, "in all").into()];
    total[3] = vec![all.len().to_string()];
    total[4] = vec![{
        let sum = say::decimal(&p.language, format!("{sum:.2}"));
        say::say(&p.language, "{0} all", &[&sum])
    }];
    if inner > 0 {
        total[1] = vec![say::say(
            &p.language,
            "{0} within others",
            &[&inner.to_string()],
        )];
    }
    table.push(total);
    let head: Vec<Vec<String>> = head[..columns]
        .iter()
        .map(|h| vec![say::word(&p.language, h).to_string()])
        .collect();
    let widths: Vec<Mm> = (0..columns)
        .map(|i| {
            let cells = table.iter().chain([&head]).flat_map(|r| &r[i]);
            cells.map(|t| long(t)).fold(0.0, Mm::max) + 4.0
        })
        .collect();
    let wide: Mm = widths.iter().sum();
    let beside = (((PAPER.0 + GAP) / (wide + GAP)) as usize).max(1);
    // one table after another, each with the head
    let mut parts: Vec<Vec<Vec<Vec<String>>>> = Vec::new();
    let mut high = PAPER.1;
    for r in table {
        if high + height(&r) > PAPER.1 {
            parts.push(vec![head.clone()]);
            high = ROW;
        }
        high += height(&r);
        if let Some(t) = parts.last_mut() {
            t.push(r);
        }
    }
    let sheets = parts.chunks(beside).map(|some| {
        let mut s = Sheet::new(p, "rooms", svg::SCALES[0]);
        for (i, rows) in some.iter().enumerate() {
            s.table(((wide + GAP) * i as f64, 0.0), &widths, rows);
        }
        s.d
    });
    sheets.collect()
}

fn rooms_csv(all: &[Room]) -> String {
    let faces = [Face::Floor, Face::Walls, Face::Ceiling, Face::Skirting].map(Face::name);
    let mut out = format!(
        "level,room,use,net_area_m2,height_m,{},within\n",
        faces.join(",")
    );
    for r in all {
        let wears = r.wears.each_ref().map(|w| quoted(w)).join(",");
        out += &format!(
            "{},{},{},{:.3},{:.3},{wears},{}\n",
            quoted(&r.level),
            quoted(&r.name),
            quoted(&r.usage),
            r.area,
            r.height,
            if r.within { "yes" } else { "no" }
        );
    }
    out
}
