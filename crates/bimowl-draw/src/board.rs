// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `board`: one sheet that shows a project, made of what a line of the model names. Where things
//! go follows from what they are and how wide they are; nobody types a place.

use crate::colour::{
    By, Mark, Palette, Plans, Sheet, base64, called_in, home_alone, sheet, square,
};
use crate::svg::{SHEET, esc, f};
use crate::{Drawing, svg};
use bimowl_core::model::{Board, Project};
use bimowl_geom::Geometry;
use bimowl_homes::{Home, Size};
use std::fmt::Write as _;

/// Something to look at on a board.
pub struct Shown {
    /// A picture may be cut at its edges to fill a place, a drawing may not.
    pub picture: bool,
    pub kind: &'static str,
    pub bytes: Vec<u8>,
    /// Width and height, in mm where there is a scale.
    pub size: (f64, f64),
    /// The scale at that size, 1 to this.
    pub scale: Option<f64>,
    pub caption: String,
    /// More lines in small letters.
    pub below: String,
    /// Stands on a line for the ground.
    pub ground: bool,
}

/// Scales a plan may have on a board.
const SCALES: [f64; 14] = [
    20.0, 25.0, 50.0, 75.0, 100.0, 125.0, 150.0, 200.0, 250.0, 300.0, 400.0, 500.0, 1000.0, 2000.0,
];

/// The part of a sheet inside `[left, top, width, height]`.
fn cut_out(sheet: &str, [x, y, w, h]: [f64; 4]) -> String {
    let whole = format!(
        "width=\"{}mm\" height=\"{}mm\" viewBox=\"0 0 {0} {1}\"",
        SHEET.0, SHEET.1
    );
    let (x, y, w, h) = (f(x), f(y), f(w), f(h));
    let part = format!("width=\"{w}mm\" height=\"{h}mm\" viewBox=\"{x} {y} {w} {h}\"");
    sheet.replacen(&whole, &part, 1)
}

/// What a buyer calls a home: `Home 1`.
pub fn title(p: &Project, h: &Home) -> String {
    crate::sales::name(p, h)
}

/// The coloured plan of a floor without its legend.
pub fn floor(p: &Project, g: &Geometry, level: &str, pal: &Palette, by: By) -> Option<Shown> {
    let (s, seen) = sheet(p, g, level, pal, by, false, None)?;
    let place = seen.place.map(f64::from);
    Some(Shown {
        picture: false,
        kind: "image/svg+xml",
        bytes: cut_out(&s, place).into_bytes(),
        size: (place[2], place[3]),
        scale: Some(seen.scale),
        caption: format!("{} {level}", called_in(p, "@level")),
        below: String::new(),
        ground: false,
    })
}

/// The floors with homes on them, drawn once for all their homes.
pub fn floors(p: &Project, g: &Geometry, homes: &[(Home, Size)]) -> Plans {
    let with = |l: &&bimowl_core::model::Level| homes.iter().any(|h| h.0.levels.contains(&l.name));
    let one = |l: &bimowl_core::model::Level| {
        Some((l.name.clone(), crate::plan(p, g, &l.name, crate::CUT)?))
    };
    p.levels.iter().filter(with).filter_map(one).collect()
}

/// The sales plans of a home, one for each of its levels, with its name and its numbered rooms;
/// `more` is said of it under the first.
pub fn home(
    p: &Project,
    g: &Geometry,
    (home, size): (&Home, &Size),
    pal: &Palette,
    by: By,
    (plans, more): (Option<&Plans>, &[String]),
) -> Vec<Shown> {
    let one = |(k, level): (usize, &String)| {
        let (s, seen, rooms) = home_alone(p, g, (home, size), level, pal, by, plans)?;
        let [x, y, w, h] = seen.place.map(f64::from);
        // the doors and the arrow of the entrance stand out of the walls
        let round = 9.0;
        let (l, t) = ((x - round).max(0.0), (y - round).max(0.0));
        let place = [l, t, x + w + round - l, y + h + round - t];
        let kind = crate::sales::kind(p, home);
        let head = match k {
            0 => vec![crate::sales::name(p, home), kind, square(p, size.net * 1e6)],
            _ => vec![
                crate::sales::name(p, home),
                format!("{} {level}", called_in(p, "@level")),
            ],
        };
        let head: Vec<String> = head.into_iter().filter(|t| !t.is_empty()).collect();
        Some(Shown {
            picture: false,
            kind: "image/svg+xml",
            bytes: cut_out(&s, place).into_bytes(),
            size: (place[2], place[3]),
            scale: Some(seen.scale),
            caption: head.join(" · "),
            below: match more.is_empty() || k > 0 {
                true => rooms.join("  "),
                false => format!("{}\n{}", more.join(" · "), rooms.join("  ")),
            },
            ground: false,
        })
    };
    home.levels.iter().enumerate().filter_map(one).collect()
}

/// A section without grid, dimensions and frame.
pub fn lines(d: &Drawing, pal: &Palette, caption: String) -> Option<Shown> {
    const LEFT_OUT: [&str; 4] = ["S-GRID", "A-DIMS", "A-ANNO", "A-LEVEL"];
    let mut d = d.clone();
    d.prims.retain(|x| !LEFT_OUT.contains(&x.layer));
    if d.prims.is_empty() {
        return None;
    }
    let (s, place, n) = svg::bare(&d, pal.sheet("paper"));
    Some(Shown {
        picture: false,
        kind: "image/svg+xml",
        bytes: cut_out(&s, place).into_bytes(),
        size: (place[2], place[3]),
        scale: Some(n),
        caption,
        below: String::new(),
        ground: false,
    })
}

/// A place on the paper: left, top, width, height.
type Place = [f64; 4];

/// Things of these shapes (width by height) in rows as large as they get: the way of breaking
/// the rows that covers the most paper. `under` is kept free below each row, `gap` between all.
fn rows(shapes: &[f64], (wide, high): (f64, f64), gap: f64, under: f64) -> (Vec<Place>, f64) {
    let n = shapes.len();
    let mut best: (f64, Vec<Place>, f64) = (-1.0, Vec::new(), 0.0);
    for breaks in 0..1_u32 << n.saturating_sub(1).min(9) {
        let mut all: Vec<Vec<f64>> = vec![Vec::new()];
        for (i, s) in shapes.iter().enumerate() {
            if i > 0 && breaks >> (i - 1) & 1 == 1 {
                all.push(Vec::new());
            }
            all.last_mut().expect("a row").push(*s);
        }
        let between = |r: &[f64]| gap * (r.len() - 1) as f64;
        let full = |r: &Vec<f64>| (wide - between(r)) / r.iter().sum::<f64>();
        let free = high - under * all.len() as f64 - gap * (all.len() - 1) as f64;
        if free <= 0.0 {
            continue;
        }
        let k = (free / all.iter().map(full).sum::<f64>()).min(1.0);
        let (mut y, mut area, mut places) = (0.0, 0.0, Vec::new());
        for r in &all {
            let h = full(r) * k;
            let used: f64 = r.iter().map(|s| s * h).sum();
            // from edge to edge, unless that tears them apart
            let (mut x, step) = match r.len() {
                1 => ((wide - used) / 2.0, 0.0),
                m => match (wide - used) / (m - 1) as f64 {
                    step if step > 4.0 * gap => {
                        let even = (wide - used) / (m + 1) as f64;
                        (even, even)
                    }
                    step => (0.0, step),
                },
            };
            for s in r {
                places.push([x, y, s * h, h]);
                // roots: two of a size are worth more than a large and a small one
                area += (s * h * h).sqrt();
                x += s * h + step;
            }
            y += h + under + gap;
        }
        if area > best.0 * (1.0 + 1e-9) {
            best = (area, places, y - gap);
        }
    }
    (best.1, best.2)
}

/// A text in lines of up to `most` letters, broken between words.
pub(crate) fn broken(text: &str, most: usize) -> Vec<String> {
    let mut lines: Vec<String> = vec![String::new()];
    for w in text.split_whitespace() {
        let last = lines.len() - 1;
        let long = lines[last].chars().count() + w.chars().count();
        if !lines[last].is_empty() && long >= most {
            lines.push(w.to_string());
        } else {
            let gap = if lines[last].is_empty() { "" } else { " " };
            lines[last] = format!("{}{gap}{w}", lines[last]);
        }
    }
    lines
}

/// The sheet. `facts` are key figures with their names, `logo` the text of the SVG of the office.
pub fn board(
    p: &Project,
    b: &Board,
    pal: &Palette,
    shown: &[Shown],
    facts: &[(String, String)],
    logo: Option<&str>,
) -> String {
    let (w, h): (f64, f64) = match b.paper.as_str() {
        "A1" => (841.0, 594.0),
        _ => SHEET,
    };
    // letters and margins grow with the paper
    let u = w / SHEET.0;
    let title = b.title.as_ref().unwrap_or(&p.name);
    let mut o = Sheet::blank(pal, title, &p.language);
    let side = 84.0 * u;
    let edge = 14.0 * u;
    // the column of the title: a dark band to the edge, or paper as the rest
    let (from, to) = if b.modern {
        o.area(
            vec![(0.0, 0.0), (side, 0.0), (side, h), (0.0, h)],
            pal.sheet("bearing"),
            None,
        );
        let _ = writeln!(o.s, "<g class=\"light\">");
        (12.0 * u, side - 12.0 * u)
    } else {
        (w - edge - side + 14.0 * u, w - edge)
    };
    let fit =
        |t: &str, high: f64, room: f64| high.min(room / (t.chars().count().max(1) as f64 * 0.58));
    let lines = broken(title, 13);
    let size = lines.iter().map(|l| fit(l, 10.0 * u, to - from));
    let size = size.fold(10.0 * u, f64::min);
    let mut y = if b.modern {
        26.0 * u
    } else {
        edge + size / 2.0
    };
    for l in &lines {
        o.text((from, y), size, (0.0, true), l);
        y += size * 1.2;
    }
    if b.title.is_some() {
        o.text(
            (from, y),
            fit(&p.name, 4.0 * u, to - from),
            (0.0, false),
            &p.name,
        );
        y += 5.0 * u;
    }
    y += 6.0 * u;
    let line = pal.sheet("line").to_string();
    for (name, value) in facts {
        o.mark(Mark::Line {
            points: vec![(from, y), (to, y)],
            colour: line.clone(),
            width: 0.15 * u,
        });
        y += 5.5 * u;
        o.text((from, y), 2.8 * u, (0.0, false), name);
        let room = to - from - name.chars().count() as f64 * 1.7 * u - 3.0 * u;
        o.text((to, y), fit(value, 4.2 * u, room), (1.0, true), value);
        y += 5.5 * u;
    }
    if let Some(who) = &p.office {
        let bottom = h - edge - 5.5 * u;
        let mut x = from;
        if let Some(mark) = logo {
            // a dark mark must be seen on the band too
            let (size, pad) = (11.0 * u, 1.5 * u);
            let (l, t) = (x, bottom - size / 2.0);
            if b.modern {
                let (r, d) = (l + size + 2.0 * pad, t + size + pad);
                let ring = vec![(l, t - pad), (r, t - pad), (r, d), (l, d)];
                o.area(ring, pal.sheet("paper"), None);
            }
            let l = if b.modern { l + pad } else { l };
            let _ = writeln!(
                o.s,
                "<image x=\"{}\" y=\"{}\" width=\"{2}\" height=\"{2}\" href=\"data:image/svg+xml;base64,{3}\"/>",
                f(l),
                f(t),
                f(size),
                base64(mark.as_bytes())
            );
            x = l + size + 4.0 * u;
        }
        let room = to - x;
        o.text(
            (x, bottom),
            fit(&who.name, 4.0 * u, room),
            (0.0, true),
            &who.name,
        );
    }
    if b.modern {
        o.s.push_str("</g>\n");
    }

    // the first picture is the largest thing on the board, the rest stands in rows below it
    let hero = shown.iter().position(|x| x.picture);
    let rest: Vec<&Shown> = (shown.iter().enumerate())
        .filter(|(i, _)| Some(*i) != hero)
        .map(|x| x.1)
        .collect();
    let gap = 8.0 * u;
    // modern: the picture runs to the edges of the paper
    let (left, top, right) = match b.modern {
        true => (side, 0.0, w),
        false => (edge, edge, w - edge - side),
    };
    let (inner, end) = match b.modern {
        true => (side + 12.0 * u, w - 12.0 * u),
        false => (left, right),
    };
    let foot = h - if b.modern { 12.0 * u } else { edge };
    let more = rest.iter().map(|x| x.below.lines().count()).max();
    let under = (6.0 + 4.0 * more.unwrap_or(0) as f64) * u;
    let shapes: Vec<f64> = rest.iter().map(|x| x.size.0 / x.size.1).collect();
    let first = match (hero, b.modern) {
        (None, true) => 12.0 * u,
        _ => top,
    };
    let most = match hero {
        Some(_) => (foot - first) * 0.56 - gap,
        None => foot - first,
    };
    let (places, used) = match rest.is_empty() {
        true => (Vec::new(), 0.0),
        false => rows(&shapes, (end - inner, most), gap, under),
    };
    let mut y = first;
    if let Some(x) = hero.map(|i| &shown[i]) {
        let below = match rest.is_empty() {
            true if b.modern => h,
            true => foot,
            false => foot - used - gap,
        };
        image(&mut o, x, [left, first, right - left, below - first], true);
        y = below + gap;
    } else {
        // a board of drawings alone stands in the middle of its height
        y += (foot - first - used) / 2.0;
    }
    for (x, [l, t, wide, high]) in rest.iter().zip(places) {
        let (l, t) = (inner + l, y + t);
        let mut place = [l, t, wide, high];
        let mut caption = x.caption.clone();
        if let Some(n) = x.scale {
            // a scale one finds on a ruler: as large as the place allows
            let real = n * x.size.0 / wide;
            let round = SCALES.iter().find(|s| **s >= real - 1e-6);
            let round = round.copied().unwrap_or((real / 1000.0).ceil() * 1000.0);
            let k = real / round;
            let (a, b) = (wide * k, high * k);
            place = [l + (wide - a) / 2.0, t + (high - b) / 2.0, a, b];
            let _ = write!(caption, " · 1:{round} ({})", self::paper(w));
        }
        image(&mut o, x, place, x.picture);
        if x.ground {
            let y = place[1] + place[3];
            o.mark(Mark::Line {
                points: vec![(place[0], y), (place[0] + place[2], y)],
                colour: pal.sheet("wall").to_string(),
                width: 0.4 * u,
            });
        }
        if x.picture {
            continue;
        }
        let (mid, y) = (l + wide / 2.0, place[1] + place[3]);
        let room = wide + gap / 2.0;
        let size = fit(&caption, 3.2 * u, room);
        o.text((mid, y + 3.6 * u), size, (0.5, true), &caption);
        for (k, t) in x.below.lines().enumerate() {
            let y = y + (7.6 + 4.0 * k as f64) * u;
            o.text((mid, y), fit(t, 2.4 * u, room), (0.5, false), t);
        }
    }
    let s = cut_out(&o.done(), [0.0, 0.0, w, h]);
    let sheet = format!("<rect width=\"{}\" height=\"{}\"", SHEET.0, SHEET.1);
    let s = s.replacen(&sheet, &format!("<rect width=\"{w}\" height=\"{h}\""), 1);
    let light = format!(".light text{{fill:#{}}}\n</style>", pal.sheet("paper"));
    s.replacen("</style>", &light, 1)
}

fn paper(w: f64) -> &'static str {
    if w > 500.0 { "A1" } else { "A3" }
}

fn image(o: &mut Sheet, x: &Shown, [l, t, w, h]: Place, fill: bool) {
    let how = if fill { "slice" } else { "meet" };
    // a drawing fills its place only if it says so itself
    let own = match std::str::from_utf8(&x.bytes) {
        Ok(s) if fill && s.starts_with("<svg ") => {
            let cut = "<svg preserveAspectRatio=\"xMidYMid slice\" ";
            s.replacen("<svg ", cut, 1).into_bytes()
        }
        _ => x.bytes.clone(),
    };
    let _ = writeln!(
        o.s,
        "<image x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"xMidYMid {how}\" href=\"data:{};base64,{}\"><title>{}</title></image>",
        f(l),
        f(t),
        f(w),
        f(h),
        x.kind,
        base64(&own),
        esc(&x.caption)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_cover_the_paper() {
        // three squares: beside each other in a wide place, one over the other in a high one
        let (wide, used) = rows(&[1.0; 3], (320.0, 100.0), 10.0, 0.0);
        assert_eq!(wide[2], [220.0, 0.0, 100.0, 100.0]);
        assert_eq!(used, 100.0);
        let (high, used) = rows(&[1.0; 3], (100.0, 320.0), 10.0, 0.0);
        assert_eq!(high[2], [0.0, 220.0, 100.0, 100.0]);
        assert_eq!(used, 320.0);
        assert_eq!(broken("Flats on the bend", 13), ["Flats on the", "bend"]);
    }
}
