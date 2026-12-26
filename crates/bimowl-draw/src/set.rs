// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A set of drawings: views that share one paper and one scale, and the cover with the list of all sheets (D-174).

use crate::svg::{Paper, Stamp, block, esc, f};
use crate::{Allowed, CUT, Drawing, foundations_on, outside, plan_on, section, services_on};
use bimowl_core::model::{Look, Project};
use bimowl_geom::Geometry;
use std::fmt::Write;

/// What a drawing shows.
#[derive(Debug, Clone, Copy)]
pub enum View<'a> {
    Plan(&'a str),
    Services(&'a str),
    Foundations(&'a str),
    Section(&'a str),
    Elevation(Look),
    Site(&'a Allowed),
}

impl View<'_> {
    /// The largest number of a scale 1:N that is still easy to read; a plot takes more.
    fn enough(&self) -> f64 {
        match self {
            View::Site(_) => 200.0,
            _ => 100.0,
        }
    }
}

/// One view on a paper; `None` if the model has nothing to show there.
pub fn draw(p: &Project, g: &Geometry, view: &View, paper: &Paper) -> Option<Drawing> {
    match view {
        View::Plan(l) => plan_on(p, g, l, CUT, paper),
        View::Services(l) => services_on(p, g, l, paper),
        View::Foundations(l) => foundations_on(p, g, l, paper),
        View::Section(s) => section::section_on(p, g, s, paper),
        View::Elevation(look) => section::elevation_on(p, g, *look, paper),
        View::Site(allowed) => outside::site_on(p, g, allowed, paper),
    }
}

/// Views in one scale on one paper: the smallest one up to `largest` on which they are easy to read (1:100),
/// else the smallest that shows them as large as `largest` does. The scale is that of the view that
/// needs the most room, and at least 1:`least`.
pub fn together(
    p: &Project,
    g: &Geometry,
    views: &[View],
    largest: &Paper,
    least: f64,
) -> Vec<Option<Drawing>> {
    let enough = views.iter().map(View::enough).fold(least, f64::max);
    let mut best: Option<(f64, Vec<Option<Drawing>>, Paper)> = None;
    for paper in Paper::ALL {
        if paper.size.0 > largest.size.0 || best.as_ref().is_some_and(|b| b.0 <= enough) {
            break;
        }
        let all: Vec<Option<Drawing>> = views.iter().map(|v| draw(p, g, v, &paper)).collect();
        let n = all
            .iter()
            .flatten()
            .map(crate::svg::scale)
            .fold(least, f64::max);
        if best.as_ref().is_none_or(|b| n < b.0) {
            best = Some((n, all, paper));
        }
    }
    let Some((n, mut all, paper)) = best else {
        return Vec::new();
    };
    let one = Paper {
        scale: Some(n),
        ..paper
    };
    for (v, d) in views.iter().zip(&mut all) {
        if d.as_ref().is_some_and(|d| crate::svg::scale(d) != n) {
            *d = draw(p, g, v, &one);
        }
    }
    all
}

/// The words of the title block: those of `title`, and the office as who made it if nobody is named.
pub fn words(p: &Project) -> Vec<(&'static str, String)> {
    let mut all = p.title.clone();
    if let Some(o) = &p.office
        && all.iter().all(|w| w.0 != "by")
    {
        let at = all.iter().position(|w| w.0 == "date").unwrap_or(all.len());
        all.insert(at, ("by", o.name.clone()));
    }
    all
}

/// A row of the list of drawings.
pub struct Entry {
    pub number: String,
    pub title: String,
    /// Empty for a table.
    pub scale: String,
    pub paper: &'static str,
}

impl Entry {
    /// The row of a drawing: its title without the name of the project and the height of the cut.
    pub fn of(p: &Project, d: &Drawing, number: &str) -> Entry {
        let t = d.title.strip_prefix(&p.name).unwrap_or(&d.title).trim();
        let t = t.split(" (cut ").next().unwrap_or(t);
        let mut letters = t.chars();
        let first = letters.next().map(|c| c.to_uppercase().to_string());
        let table = d.prims.iter().all(|x| x.layer == "A-ANNO");
        Entry {
            number: number.to_string(),
            title: first.unwrap_or_default() + letters.as_str(),
            scale: match table {
                true => String::new(),
                false => format!("1:{}", crate::svg::scale(d)),
            },
            paper: d.paper.name,
        }
    }
}

/// Rows of the list beside the picture, and in each of the two columns of a sheet that goes on with it.
const FIRST: usize = 42;
const MORE: usize = 44;
const ROW: f64 = 5.2;
/// Where the picture and the name of the project end, and the list begins.
const LEFT: f64 = 242.0;

/// The cover: a picture (its kind such as `image/svg+xml`, and the file), the name of the project, the words
/// of its title block and the list of drawings; more sheets if the list is long.
pub fn cover(
    p: &Project,
    (kind, picture): (&str, &[u8]),
    list: &[Entry],
    below: &str,
    stamp: &Stamp,
) -> Vec<String> {
    let (w, h) = Paper::default().size;
    let page = |title: &str, body: &str, stamp: &Stamp| {
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}mm\" height=\"{h}mm\" viewBox=\"0 0 {w} {h}\">\n\
             <title>{t}</title>\n<style>\n{STYLE}\n</style>\n<rect class=\"sheet\" width=\"{w}\" height=\"{h}\" fill=\"#fff\"/>\n{body}{b}</svg>\n",
            t = esc(title),
            b = block((w, h), title, below, stamp),
        )
    };
    let mut s = String::new();
    let _ = writeln!(
        s,
        "<image x=\"15\" y=\"15\" width=\"{}\" height=\"190\" preserveAspectRatio=\"xMidYMid meet\" href=\"data:{kind};base64,{}\"/>",
        f(LEFT - 20.0),
        crate::colour::base64(picture)
    );
    // the name in as many lines as it needs, then who and when
    let lines = crate::board::broken(&p.name, 26);
    let most = lines.iter().map(|l| l.chars().count()).max().unwrap_or(1);
    let size =
        ((LEFT - 25.0) / (0.58 * most.max(1) as f64)).min(12.0 / lines.len().max(1) as f64 + 4.0);
    s += "<g class=\"tb\">\n";
    let mut y = 214.0;
    for l in &lines {
        let _ = writeln!(
            s,
            "<text x=\"16\" y=\"{}\" font-size=\"{}\">{}</text>",
            f(y + size / 2.0),
            f(size),
            esc(l)
        );
        y += 1.25 * size;
    }
    y += 6.0;
    for (w, t) in &stamp.words {
        let room = (LEFT - 45.0) / (0.55 * t.chars().count().max(1) as f64);
        let _ = writeln!(
            s,
            "<text x=\"16\" y=\"{0}\" font-size=\"2.5\">{w}</text>\n<text x=\"36\" y=\"{0}\" font-size=\"{1}\">{2}</text>",
            f(y),
            f(room.min(4.0)),
            esc(t)
        );
        y += 6.5;
    }
    s += "</g>\n";
    table(
        &mut s,
        (LEFT + 15.0, w - 15.0),
        &list[..list.len().min(FIRST)],
    );
    let mut out = vec![page(&format!("{} drawings", p.name), &s, stamp)];
    let rest = list.get(FIRST..).unwrap_or_default();
    for some in rest.chunks(2 * MORE) {
        let mut s = String::new();
        for (i, rows) in some.chunks(MORE).enumerate() {
            let x = 15.0 + 200.0 * i as f64;
            table(&mut s, (x, x + 190.0), rows);
        }
        out.push(page(&format!("{} drawings", p.name), &s, stamp));
    }
    out
}

const STYLE: &str = "\
line,rect{stroke:#000;stroke-linecap:round}
text{font-family:Helvetica,Arial,sans-serif;text-anchor:middle;dominant-baseline:central;fill:#000}
.sheet{stroke:none}.frame{stroke-width:.5}.tb text{text-anchor:start}.rule line{stroke:#999;stroke-width:.13}";

/// Number, name, scale and paper of drawings between two edges, from the top of the sheet.
fn table(s: &mut String, (x, end): (f64, f64), rows: &[Entry]) {
    let columns = [x + 1.0, x + 14.0, end - 30.0, end - 8.0];
    let mut texts = String::new();
    let mut rules = String::new();
    let mut y = 18.0;
    let head = ["no.", "drawing", "scale", "paper"];
    let head = [head.map(str::to_string)];
    let rows = rows.iter().map(|e| {
        let paper = e.paper.to_string();
        [e.number.clone(), e.title.clone(), e.scale.clone(), paper]
    });
    for row in head.into_iter().chain(rows) {
        for (i, (t, x)) in row.iter().zip(columns).enumerate() {
            if t.is_empty() {
                continue;
            }
            let room = columns.get(i + 1).map_or(9.0, |n| n - x - 2.0);
            let size = (room / (0.55 * t.chars().count() as f64)).min(2.8);
            let _ = writeln!(
                texts,
                "<text x=\"{}\" y=\"{}\" font-size=\"{}\">{}</text>",
                f(x),
                f(y),
                f(size),
                esc(t)
            );
        }
        let _ = writeln!(
            rules,
            "<line x1=\"{}\" y1=\"{1}\" x2=\"{2}\" y2=\"{1}\"/>",
            f(x),
            f(y + ROW / 2.0),
            f(end)
        );
        y += ROW;
    }
    let _ = write!(
        s,
        "<g class=\"rule\">\n{rules}</g>\n<g class=\"tb\">\n{texts}</g>\n"
    );
}
