// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A set of drawings: views that share one paper and one scale, and the cover with the list of all sheets (D-174).

use crate::svg::{Mark, Paper, Stamp, block, drawn, esc, f, mark};
use crate::{Allowed, CUT, Drawing, foundations_on, outside, plan_on, say, section, services_on};
use bimowl_core::model::{Look, Project};
use bimowl_geom::Geometry;
use std::fmt::Write;

/// What a drawing shows.
#[derive(Debug, Clone, Copy)]
pub enum View<'a> {
    Plan(&'a str),
    Services(&'a str),
    /// Lights, switches and sockets with their circuits.
    Power(&'a str),
    /// What one sees looking up.
    Ceilings(&'a str),
    /// How bright it is, in curves.
    Lux(&'a str),
    /// How much daylight there is, in curves.
    Day(&'a str),
    /// Minutes of walls and doors, and the compartments.
    Fire(&'a str),
    /// dB of walls and doors, and what rooms hear.
    Sound(&'a str),
    /// Ways out of the rooms.
    Ways(&'a str),
    /// The bays and the way of a car into the worst of them.
    Cars(&'a str),
    /// The ways on wheels.
    Access(&'a str),
    Foundations(&'a str),
    /// What comes down and what is new on a level.
    Works(&'a str, &'a crate::works::Worked),
    /// The same with the pipes that were found.
    WorksPipes(&'a str, &'a crate::works::Worked),
    /// The same in a section and in an elevation.
    WorksSection(&'a str, &'a crate::works::Worked),
    WorksElevation(Look, &'a crate::works::Worked),
    Section(&'a str),
    Elevation(Look),
    /// An elevation with its garden.
    Garden(Look),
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
        View::Power(l) => crate::power_on(p, g, l, paper),
        View::Ceilings(l) => crate::ceilings_on(p, g, l, paper),
        View::Lux(l) => crate::lux_on(p, g, l, paper),
        View::Day(l) => crate::day_on(p, g, l, paper),
        View::Fire(l) => crate::fire_on(p, g, l, paper),
        View::Sound(l) => crate::sound_on(p, g, l, paper),
        View::Ways(l) => crate::ways_on(p, g, l, paper),
        View::Cars(l) => crate::cars_on(p, g, l, paper),
        View::Access(l) => crate::access_on(p, g, l, paper),
        View::Foundations(l) => foundations_on(p, g, l, paper),
        View::Works(l, w) => crate::works::plan(p, g, w, l, paper),
        View::WorksPipes(l, w) => crate::works::piped(p, g, w, l, paper),
        View::WorksSection(s, w) => crate::works::section(p, g, w, s, paper),
        View::WorksElevation(look, w) => crate::works::elevation(p, g, w, *look, paper),
        View::Section(s) => section::section_on(p, g, s, paper),
        View::Elevation(look) => section::elevation_on(p, g, *look, paper),
        View::Garden(look) => section::garden_on(p, g, *look, paper),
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
    /// What is different since the last issue, if that was asked for.
    pub change: Option<String>,
}

impl Entry {
    /// The row of a drawing: its title without the name of the project and the height of the cut.
    pub fn of(p: &Project, d: &Drawing, number: &str) -> Entry {
        let t = d.title.strip_prefix(&p.name).unwrap_or(&d.title).trim();
        let cut = say::say(&p.language, "(cut +{0} mm)", &["{"]);
        let cut = format!(" {}", cut.split('{').next().unwrap_or_default());
        let t = t.split(&cut).next().unwrap_or(t);
        let table = d.free || d.prims.iter().all(|x| x.layer == "A-ANNO");
        Entry {
            number: number.to_string(),
            title: say::upper(&p.language, t),
            scale: match table {
                true => String::new(),
                false => format!("1:{}", crate::svg::scale(d)),
            },
            paper: d.paper.name,
            change: None,
        }
    }
}

/// Rows of the list beside the picture, and in each of the two columns of a sheet that goes on with it.
const FIRST: usize = 42;
const MORE: usize = 44;
const ROW: f64 = 5.2;
/// Where the picture and the name of the project end, and the list begins.
const LEFT: f64 = 242.0;

/// A sheet of the cover.
struct Front {
    /// The name of the project and the words of its title block; only the first one has them.
    names: Vec<Mark>,
    /// Lines and texts of each column of the list.
    tables: Vec<(Vec<Mark>, Vec<Mark>)>,
    block: Vec<Mark>,
}

fn fronts(p: &Project, list: &[Entry], below: &str, stamp: &Stamp) -> Vec<Front> {
    let size = Paper::default().size;
    let title = say::say(&p.language, "{0} drawings", &[&p.name]);
    let front = |names: Vec<Mark>, tables: Vec<(Vec<Mark>, Vec<Mark>)>| Front {
        names,
        tables,
        block: block(size, &title, below, stamp, &p.language),
    };
    let text = |x: f64, y: f64, size: f64, t: &str| Mark::Text {
        at: (x, y),
        size,
        left: true,
        text: t.to_string(),
    };
    // the name in as many lines as it needs, then who and when
    let lines = crate::board::broken(&p.name, 26);
    let most = lines.iter().map(|l| l.chars().count()).max().unwrap_or(1);
    let tall =
        ((LEFT - 25.0) / (0.58 * most.max(1) as f64)).min(12.0 / lines.len().max(1) as f64 + 4.0);
    let mut names = Vec::new();
    let mut y = 214.0;
    for l in &lines {
        names.push(text(16.0, y + tall / 2.0, tall, l));
        y += 1.25 * tall;
    }
    y += 6.0;
    for (w, t) in &stamp.words {
        let room = (LEFT - 45.0) / (0.55 * t.chars().count().max(1) as f64);
        names.push(text(16.0, y, 2.5, say::word(&p.language, w)));
        names.push(text(36.0, y, room.min(4.0), t));
        y += 6.5;
    }
    let first = &list[..list.len().min(FIRST)];
    let mut out = vec![front(
        names,
        vec![table(&p.language, (LEFT + 15.0, size.0 - 15.0), first)],
    )];
    let rest = list.get(FIRST..).unwrap_or_default();
    for some in rest.chunks(2 * MORE) {
        let tables = some.chunks(MORE).enumerate().map(|(i, rows)| {
            let x = 15.0 + 200.0 * i as f64;
            table(&p.language, (x, x + 190.0), rows)
        });
        out.push(front(Vec::new(), tables.collect()));
    }
    out
}

/// The sheets of [`cover`] without the picture, for writers of lines and texts: an empty drawing in the
/// size of the paper, and what stands on it.
pub fn cover_marks(
    p: &Project,
    list: &[Entry],
    below: &str,
    stamp: &Stamp,
) -> Vec<(Drawing, Vec<Mark>)> {
    let sheets = fronts(p, list, below, stamp).into_iter().map(|x| {
        let d = Drawing {
            title: say::say(&p.language, "{0} drawings", &[&p.name]),
            language: p.language.clone(),
            paper: Paper {
                scale: Some(1.0),
                ..Paper::default()
            },
            ..Drawing::default()
        };
        let mut all = x.block;
        all.extend(x.names);
        for (rules, texts) in x.tables {
            all.extend(rules);
            all.extend(texts);
        }
        (d, all)
    });
    sheets.collect()
}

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
    let title = esc(&say::say(&p.language, "{0} drawings", &[&p.name]));
    let rows = |all: &[Mark]| -> String { all.iter().map(|m| mark(m, "") + "\n").collect() };
    let mut out = Vec::new();
    for (i, x) in fronts(p, list, below, stamp).iter().enumerate() {
        let mut s = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}mm\" height=\"{h}mm\" viewBox=\"0 0 {w} {h}\">\n\
             <title>{title}</title>\n<style>\n{STYLE}\n</style>\n<rect class=\"sheet\" width=\"{w}\" height=\"{h}\" fill=\"#fff\"/>\n",
        );
        if i == 0 {
            let _ = writeln!(
                s,
                "<image x=\"15\" y=\"15\" width=\"{}\" height=\"190\" preserveAspectRatio=\"xMidYMid meet\" href=\"data:{kind};base64,{}\"/>",
                f(LEFT - 20.0),
                crate::colour::base64(picture)
            );
            let _ = write!(s, "<g class=\"tb\">\n{}</g>\n", rows(&x.names));
        }
        for (rules, texts) in &x.tables {
            let (rules, texts) = (rows(rules), rows(texts));
            let _ = write!(
                s,
                "<g class=\"rule\">\n{rules}</g>\n<g class=\"tb\">\n{texts}</g>\n"
            );
        }
        s += &drawn(&x.block);
        s += "</svg>\n";
        out.push(s);
    }
    out
}

const STYLE: &str = "\
line,rect{stroke:#000;stroke-linecap:round}
text{font-family:Helvetica,Arial,sans-serif;text-anchor:middle;dominant-baseline:central;fill:#000}
.sheet{stroke:none}.frame{stroke-width:.5}.tb text{text-anchor:start}.rule line{stroke:#999;stroke-width:.13}";

/// Number, name, scale and paper of drawings between two edges, from the top of the sheet: the lines, and
/// the texts.
fn table(language: &str, (x, end): (f64, f64), rows: &[Entry]) -> (Vec<Mark>, Vec<Mark>) {
    let more = rows.iter().any(|e| e.change.is_some());
    let mut columns = vec![x + 1.0, x + 14.0, end - 30.0, end - 8.0];
    let mut head = vec!["no.", "drawing", "scale", "paper"];
    if more {
        columns.insert(2, end - 56.0);
        head.insert(2, "changes");
    }
    let (mut texts, mut rules) = (Vec::new(), Vec::new());
    let mut y = 18.0;
    let head = head.iter().map(|w| say::word(language, w).to_string());
    let rows = rows.iter().map(|e| {
        let paper = e.paper.to_string();
        let mut row = vec![e.number.clone(), e.title.clone(), e.scale.clone(), paper];
        if more {
            row.insert(2, e.change.clone().unwrap_or_default());
        }
        row
    });
    for row in [head.collect::<Vec<_>>()].into_iter().chain(rows) {
        for (i, (t, x)) in row.iter().zip(&columns).enumerate() {
            if t.is_empty() {
                continue;
            }
            let room = columns.get(i + 1).map_or(9.0, |n| n - *x - 2.0);
            texts.push(Mark::Text {
                at: (*x, y),
                size: (room / (0.55 * t.chars().count() as f64)).min(2.8),
                left: true,
                text: t.clone(),
            });
        }
        let under = y + ROW / 2.0;
        rules.push(Mark::Rule((x, under), (end, under)));
        y += ROW;
    }
    (rules, texts)
}
