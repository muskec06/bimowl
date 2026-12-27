// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The catalogue of a building: a cover, a page for each type of home, a table of all homes.
//! Nothing in it is typed: every name and number is one of the model.

use crate::colour::{
    By, EDGE, Mark, Palette, Plans, SIDE, Sheet, base64, home_sheets, square, word,
};
use crate::offer::Offer;
use crate::sales::{Series, name};
use crate::svg::{SHEET, f};
use bimowl_core::model::Project;
use bimowl_geom::Geometry;
use bimowl_homes::{Group, Home, Size, groups, measure, same};
use std::fmt::Write as _;

/// What a catalogue takes besides the model.
pub struct Extra<'a> {
    /// The mark of the office, the text of an SVG file.
    pub logo: Option<&'a str>,
    /// The picture of the cover: `image/jpeg`, `image/png` or `image/svg+xml`, and the file.
    pub cover: (&'a str, &'a [u8]),
    /// What the floors of a home show.
    pub by: &'a dyn Fn(&Home) -> By,
    /// What of their sun and price is said.
    pub offer: &'a Offer,
}

/// A page: `cover`, `A`, `flat-1-L01`, `homes`, and its drawing.
pub type Page = (String, String);

/// The number of a home: of its page, or its place among all.
type Nth<'a> = &'a dyn Fn(&Home) -> usize;

/// Space between the lines of a table.
const ROW: f64 = 5.4;

/// The pages of a building with homes in it.
pub fn catalogue(p: &Project, g: &Geometry, pal: &Palette, extra: &Extra) -> Vec<Page> {
    let homes = bimowl_homes::homes(p, g);
    if homes.is_empty() {
        return Vec::new();
    }
    let sizes = measure(p, g, &homes);
    let mut kinds = groups(p, g, &homes, &sizes);
    // A, B, C, then those without a letter as they come
    kinds.sort_by_key(|x| (x.kind.is_none(), x.kind.map(natural)));
    let mut out = vec![("cover".to_string(), cover(p, pal, extra, &sizes, &kinds))];
    let place = |h: &Home| homes.iter().position(|x| std::ptr::eq(x, h));
    // the page each home is on, by its place among all
    let mut places: Vec<(&Home, usize)> = Vec::new();
    // homes of several types share a floor
    let mut plans = Plans::new();
    for x in &kinds {
        let (first, size) = x.all[0];
        for level in &first.levels {
            if !plans.contains_key(level)
                && let Some(d) = crate::plan(p, g, level, crate::CUT)
            {
                plans.insert(level.clone(), d);
            }
        }
        let of: Vec<usize> = x.all.iter().filter_map(|h| place(h.0)).collect();
        let mut series = series(p, g, x, out.len() + 1);
        series.price = extra.offer.price(&of);
        let sun = [0, 1].map(|k| extra.offer.hours(&of, k));
        if let [Some(a), Some(b)] = sun {
            series.sun = Some([a, b]);
        }
        let sheets = home_sheets(
            p,
            g,
            (first, size),
            pal,
            (extra.by)(first),
            extra.logo,
            (&series, &plans),
        );
        places.extend(x.all.iter().map(|h| (h.0, out.len() + 1)));
        let many = sheets.len() > 1;
        for (level, svg) in sheets {
            let own = x.kind.unwrap_or(&first.name);
            let name = match many {
                true => format!("{own}-{level}"),
                false => own.to_string(),
            };
            out.push((name, svg));
        }
    }
    let page = |h: &Home| {
        let mut all = places.iter();
        all.find(|x| std::ptr::eq(x.0, h)).map_or(0, |x| x.1)
    };
    let mut all: Vec<(&Home, &Size)> = homes.iter().zip(&sizes).collect();
    let floor = |h: &Home| {
        p.levels
            .iter()
            .position(|l| h.levels.first() == Some(&l.name))
    };
    // as they came, for what is said of each
    let nth = |h: &Home| place(h).unwrap_or(usize::MAX);
    all.sort_by_key(|x| (floor(x.0), natural(&x.0.name)));
    out.extend(table(p, pal, extra, &all, (&page, &nth), out.len()));
    out
}

fn say(p: &Project, w: &'static str) -> &'static str {
    word(w, &p.language).map_or(w, |x| x.1)
}

/// Sorts `flat-2` before `flat-10`.
fn natural(s: &str) -> (String, u64, String) {
    let i = s
        .rfind(|c: char| !c.is_ascii_digit())
        .map_or(0, |i| i + s[i..].chars().next().map_or(1, char::len_utf8));
    (
        s[..i].to_string(),
        s[i..].parse().unwrap_or(0),
        s.to_string(),
    )
}

/// `L01..L05`.
fn storeys<'a>(p: &Project, all: impl Iterator<Item = &'a Home> + Clone) -> String {
    let on = |l: &&str| all.clone().any(|h| h.levels.iter().any(|x| x == l));
    let v: Vec<&str> = p
        .levels
        .iter()
        .map(|l| l.name.as_str())
        .filter(on)
        .collect();
    p.level_ranges(&v)
}

/// `Type A`, or the names of homes that are alike.
fn title(p: &Project, x: &Group) -> String {
    if let Some(k) = x.kind {
        return format!("{} {k}", say(p, "@type"));
    }
    let names = distinct(x);
    let first: Vec<String> = names.iter().take(3).map(|h| name(p, h)).collect();
    match names.len() {
        0..=3 => first.join(", "),
        n => format!("{} +{}", first.join(", "), n - 3),
    }
}

/// One home for each name.
fn distinct<'a>(x: &Group<'a>) -> Vec<&'a Home> {
    let mut out: Vec<&Home> = Vec::new();
    for (h, _) in &x.all {
        if !out.iter().any(|o| o.name == h.name) {
            out.push(h);
        }
    }
    out
}

/// What the page of a type says of all homes of it.
fn series(p: &Project, g: &Geometry, x: &Group, page: usize) -> Series {
    let (first, _) = x.all[0];
    let mut notes: Vec<String> = Vec::new();
    let names = distinct(x);
    for h in &names {
        let all: Vec<_> = x.all.iter().filter(|o| o.0.name == h.name).collect();
        let on = storeys(p, all.iter().map(|o| o.0));
        // rooms tell a mirrored home from its twin; a home without them has none
        let turned = first.mix.is_some()
            && (all.first()).is_some_and(|o| same(p, g, x.all[0], **o) == Ok(true));
        let turned = match turned {
            true => format!(", {}", say(p, "@mirrored")),
            false => String::new(),
        };
        notes.push(format!("{}: {on}{turned}", name(p, h)));
    }
    if notes.len() > 6 {
        let more = notes.len() - 5;
        notes.truncate(5);
        notes.push(format!("+{more}"));
    }
    let also = x.all.iter().filter(|h| !std::ptr::eq(h.0, first));
    Series {
        title: title(p, x),
        head: format!("{}: {}", say(p, "@homes"), x.all.len()),
        notes,
        also: also.flat_map(|h| &h.0.rooms).copied().collect(),
        price: None,
        sun: None,
        page,
    }
}

/// `32.3 – 115.2 m²`.
fn from_to(p: &Project, v: impl Iterator<Item = f64>) -> String {
    let (a, b) = v.fold((f64::MAX, f64::MIN), |s, x| (s.0.min(x), s.1.max(x)));
    let (a, b) = (square(p, a * 1e6), square(p, b * 1e6));
    if a == b {
        return a;
    }
    format!("{} – {b}", a.trim_end_matches(" m²"))
}

fn cover(p: &Project, pal: &Palette, extra: &Extra, sizes: &[Size], kinds: &[Group]) -> String {
    let mut o = Sheet::blank(pal, &p.name, &p.language);
    // the picture to the edge of the paper, a column beside it
    let x = SHEET.0 - EDGE - SIDE + 8.0;
    let end = SHEET.0 - EDGE;
    let wide = x - 12.0;
    let (kind, bytes) = extra.cover;
    // a drawing is seen whole, a picture fills its place
    let drawn = kind == "image/svg+xml";
    let (edge, how) = if drawn {
        (EDGE, "meet")
    } else {
        (0.0, "slice")
    };
    if drawn {
        o.area(
            vec![(0.0, 0.0), (wide, 0.0), (wide, SHEET.1), (0.0, SHEET.1)],
            "ffffff",
            None,
        );
    }
    let _ = writeln!(
        o.s,
        "<image x=\"{edge}\" y=\"{edge}\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"xMidYMid {how}\" href=\"data:{kind};base64,{}\"/>",
        f(wide - 2.0 * edge),
        f(SHEET.1 - 2.0 * edge),
        base64(bytes)
    );
    let fit = |t: &str, h: f64| h.min((end - x) / (t.chars().count().max(1) as f64 * 0.6));
    // the name in as many lines as it needs
    let lines = crate::board::broken(&p.name, 15);
    let h = lines.iter().map(|l| fit(l, 10.0)).fold(10.0, f64::min);
    let mut y = 62.0;
    for l in &lines {
        o.text((x, y), h, (0.0, true), l);
        y += h * 1.2;
    }
    y += 4.0;
    rule(&mut o, (x, end), y);
    let homes = || kinds.iter().flat_map(|k| k.all.iter().map(|h| h.0));
    let every: Vec<usize> = (0..sizes.len()).collect();
    let mut facts = vec![
        ("@homes", sizes.len().to_string()),
        ("@types", kinds.len().to_string()),
        ("@level", storeys(p, homes())),
        ("@net", from_to(p, sizes.iter().map(|s| s.net))),
        ("@gross", from_to(p, sizes.iter().map(|s| s.gross))),
    ];
    facts.extend(extra.offer.price(&every).map(|v| ("@price", v)));
    for (w, v) in facts {
        y += 9.0;
        o.text((x, y), 2.8, (0.0, false), say(p, w));
        let h = 4.4_f64.min((end - x - 24.0) / (v.chars().count() as f64 * 0.6));
        o.text((end, y), h, (1.0, true), &v);
    }
    o.office(p, extra.logo, (x, end), SHEET.1 - EDGE - 12.0);
    o.done()
}

fn rule(o: &mut Sheet, (x, end): (f64, f64), y: f64) {
    let colour = o.pal.sheet("line").to_string();
    o.mark(Mark::Line {
        points: vec![(x, y), (end, y)],
        colour,
        width: 0.15,
    });
}

/// The sides a home looks to, in the language of the model.
fn looks(p: &Project, s: &Size) -> String {
    let v: Vec<&str> = (s.sides.iter())
        .map(|x| {
            let key = format!("@{}", x.0);
            word(&key, &p.language).map_or(x.0, |w| w.1)
        })
        .collect();
    v.join(" ")
}

/// All homes in two columns, with what they come to at the end.
fn table(
    p: &Project,
    pal: &Palette,
    extra: &Extra,
    all: &[(&Home, &Size)],
    (page, nth): (Nth, Nth),
    before: usize,
) -> Vec<Page> {
    let top = 46.0;
    let bottom = SHEET.1 - EDGE - 16.0;
    let fit = ((bottom - top) / ROW) as usize;
    let gap = 12.0;
    let wide = (SHEET.0 - 2.0 * EDGE - gap) / 2.0;
    // places of the columns, and whether they end there
    let (priced, sunny) = (extra.offer.prices.is_some(), extra.offer.sun.is_some());
    let mut columns: Vec<(f64, f64, &'static str)> = match priced || sunny {
        false => vec![
            (2.0, 0.0, "@home"),
            (38.0, 0.0, "@type"),
            (55.0, 0.0, "@rooms"),
            (72.0, 0.0, "@level"),
            (109.0, 1.0, "@net"),
            (131.0, 1.0, "@gross"),
            (150.0, 1.0, "balcony"),
            (155.0, 0.0, "@looks"),
        ],
        // closer together, to have room for two more
        true => vec![
            (2.0, 0.0, "@home"),
            (30.0, 0.0, "@type"),
            (41.0, 0.0, "@rooms"),
            (53.0, 0.0, "@level"),
            (84.0, 1.0, "@net"),
            (104.0, 1.0, "@gross"),
            (118.0, 1.0, "balcony"),
            (121.0, 0.0, "@looks"),
        ],
    };
    let (sun, price) = (columns.len(), columns.len() + usize::from(sunny));
    if sunny {
        columns.push((if priced { 146.0 } else { 160.0 }, 1.0, "@sunshort"));
    }
    if priced {
        columns.push((wide - 14.0, 1.0, "@price"));
    }
    columns.push((wide - 1.0, 1.0, "@page"));
    let number = |v: f64| square(p, v * 1e6).trim_end_matches(" m²").to_string();
    let mut rows: Vec<(Vec<String>, bool)> = Vec::new();
    for (h, s) in all {
        let open = if s.open > 0.05 {
            number(s.open)
        } else {
            "–".into()
        };
        let of = |v: Option<String>| v.unwrap_or_else(|| "–".into());
        let mut row = vec![
            name(p, h),
            of(h.kind.clone()),
            of(h.mix.map(|_| h.plan())),
            storeys(p, std::iter::once(*h)),
            number(s.net),
            number(s.gross),
            open,
            looks(p, s),
        ];
        let [cost, hours] = extra.offer.cells(nth(h));
        row.extend(sunny.then(|| of(hours)));
        row.extend(priced.then(|| of(cost)));
        row.push(page(h).to_string());
        rows.push((row, false));
    }
    let sum = |f: fn(&Size) -> f64| number(all.iter().map(|h| f(h.1)).sum());
    let mut last = vec![String::new(); columns.len()];
    last[0] = format!("{} {}", all.len(), say(p, "@homes"));
    last[4] = sum(|s| s.net);
    last[5] = sum(|s| s.gross);
    if all.iter().any(|h| h.1.open > 0.05) {
        last[6] = sum(|s| s.open);
    }
    rows.push((last, true));
    let many = rows.len() > 2 * fit;
    let mut out = Vec::new();
    for (k, on) in rows.chunks(2 * fit).enumerate() {
        let mut o = Sheet::blank(pal, &p.name, &p.language);
        o.text((EDGE, EDGE + 4.0), 3.4, (0.0, false), &p.name);
        o.text((EDGE, EDGE + 13.0), 7.5, (0.0, true), say(p, "@all"));
        let place = SHEET.0 - EDGE;
        o.text((place, EDGE + 4.0), 2.8, (1.0, false), say(p, "@m2"));
        let head = |o: &mut Sheet, y: f64, t: &str| o.text((place, EDGE + y), 2.4, (1.0, false), t);
        if sunny {
            head(&mut o, 9.0, &format!("{}: 21.12.", say(p, "@sun")));
            head(&mut o, 13.0, say(p, "@sunnote"));
        }
        if let Some((currency, _)) = &extra.offer.prices {
            head(&mut o, 17.0, &format!("{}: {currency}", say(p, "@price")));
        }
        for (side, rows) in on.chunks(fit).enumerate() {
            let x = EDGE + side as f64 * (wide + gap);
            for &(at, end, w) in &columns {
                let w = match w {
                    "balcony" => crate::colour::called(p, w),
                    w => say(p, w).to_string(),
                };
                o.text((x + at, top - 7.0), 2.5, (end, false), &w);
            }
            rule(&mut o, (x, x + wide), top - 3.6);
            for (i, (row, sum)) in rows.iter().enumerate() {
                let y = top + i as f64 * ROW;
                if *sum {
                    rule(&mut o, (x, x + wide), y - ROW / 2.0);
                } else if i % 2 == 1 {
                    let (a, b) = (y - ROW / 2.0, y + ROW / 2.0);
                    let ring = vec![(x, a), (x + wide, a), (x + wide, b), (x, b)];
                    let tone = o.pal.sheet("floor").to_string();
                    o.area(ring, &tone, None);
                }
                for (j, (t, &(at, end, _))) in row.iter().zip(&columns).enumerate() {
                    // no text runs into the next column
                    let next = columns.get(j + 1).filter(|n| n.1 == 0.0);
                    let room = match (end > 0.0, next) {
                        (false, Some(n)) => n.0 - at - 2.0,
                        (false, None) => 28.0,
                        _ if priced && j == price => 26.0,
                        _ if sunny && j == sun => 12.0,
                        _ => 19.0,
                    };
                    let h = 2.9_f64.min(room / (t.chars().count().max(1) as f64 * 0.62));
                    if !t.is_empty() {
                        o.text((x + at, y), h, (end, *sum || j == 0), t);
                    }
                }
            }
        }
        o.page(before + k + 1);
        o.office(p, extra.logo, (EDGE, EDGE + 120.0), SHEET.1 - EDGE - 6.0);
        let name = match many {
            true => format!("homes-{}", k + 1),
            false => "homes".to_string(),
        };
        out.push((name, o.done()));
    }
    out
}
