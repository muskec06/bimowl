// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl homes`: the homes of a building, their types, areas and sides (docs/LANGUAGE.md, Homes).

use crate::load;
use bimowl_core::diag::{Diagnostic, Severity};
use bimowl_core::json::Json;
use bimowl_core::model::{ElementData, Kind, Project};
use bimowl_cost::sale::{Offer, Sale, Unit, sale};
use bimowl_cost::{Book, decimal, money};
use bimowl_draw::catalogue::Extra;
use bimowl_draw::colour::{By, home_svg};
use bimowl_draw::offer::Offer as Offered;
use bimowl_geom::Geometry;
use bimowl_homes::sun::DAYS;
use bimowl_homes::{Group, Home, Size, groups, homes, in_net, measure, same};
use std::process::ExitCode;

/// `type A`, or the names: `flat-1, flat-3`.
fn title(x: &Group) -> String {
    if let Some(k) = x.kind {
        return format!("type {k}");
    }
    let mut v: Vec<&str> = Vec::new();
    for (h, _) in &x.all {
        if !v.contains(&h.name.as_str()) {
            v.push(&h.name);
        }
    }
    match v.len() {
        0..=6 => v.join(", "),
        n => format!("{} and {} more", v[..4].join(", "), n - 4),
    }
}

/// Every home with its size.
pub(crate) fn sized(p: &Project, g: &Geometry) -> Vec<(Home, Size)> {
    let all = homes(p, g);
    let sizes = measure(p, g, &all);
    all.into_iter().zip(sizes).collect()
}

/// `9.8`, or `9.8..12.1`.
fn range(v: impl Iterator<Item = f64>) -> String {
    let (lo, hi) = v.fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
    match format!("{lo:.1}") == format!("{hi:.1}") {
        true => format!("{lo:.1}"),
        false => format!("{lo:.1}..{hi:.1}"),
    }
}

fn sides(s: &Size) -> String {
    let v: Vec<&str> = s.sides.iter().map(|x| x.0).collect();
    v.join("+")
}

fn usage(p: &Project, i: usize) -> &str {
    match &p.elements[i].data {
        ElementData::Space(s) => &s.usage,
        _ => "",
    }
}

/// `L01..L05`, `L01..L03, L05`.
fn storeys(p: &Project, all: &[(&Home, &Size)]) -> String {
    let mut v: Vec<&str> = Vec::new();
    for l in &p.levels {
        if all.iter().any(|(h, _)| h.levels.contains(&l.name)) {
            v.push(&l.name);
        }
    }
    p.level_ranges(&v)
}

/// The homes as the price book sees them.
fn units(p: &Project, all: &[(Home, Size)]) -> Vec<Unit> {
    let with: Vec<&str> = p
        .levels
        .iter()
        .map(|l| l.name.as_str())
        .filter(|l| all.iter().any(|(h, _)| h.levels.iter().any(|x| x == l)))
        .collect();
    // to the hundredth that every list shows
    let area = |v: f64| (v * 100.0).round() as i64 * 10;
    let one = |(h, s): &(Home, Size)| Unit {
        name: h.id(),
        kind: h.kind.clone().unwrap_or_default(),
        rooms: h.plan(),
        levels: h.levels.clone(),
        storey: with
            .iter()
            .position(|l| h.levels.iter().any(|x| x == l))
            .unwrap_or(0) as i64,
        gross: area(s.gross),
        net: area(s.net),
        balcony: area(s.open),
        looks: s.sides.iter().map(|x| x.0.to_string()).collect(),
    };
    all.iter().map(one).collect()
}

/// What the homes are offered for by the `price home` lines; `None` if there are none.
pub(crate) fn offered(
    p: &Project,
    g: &Geometry,
    book: &Book,
) -> Option<(usize, Sale, Vec<Diagnostic>)> {
    if book.sales.is_empty() {
        return None;
    }
    let all = sized(p, g);
    let (s, d) = sale(book, &units(p, &all));
    Some((all.len(), s, d))
}

/// What comes in beside what goes out, for `cost` and `schedule`.
pub(crate) fn beside(n: usize, s: &Sale, cost: i64, currency: &str) -> String {
    format!(
        "homes: {n} for {currency} {} by the `price home` lines; this cost taken off, {} is left\n  an estimate from the book, no valuation: no land, fees, taxes or interest in it",
        money(s.total),
        money(s.total - cost)
    )
}

/// What was asked for beside the areas, home by home.
#[derive(Default)]
struct Asked {
    /// Hours on `DAYS`.
    sun: Option<Vec<Option<[f64; 3]>>>,
    sale: Option<(String, Sale)>,
}

fn csv(p: &Project, homes: &[Home], sizes: &[Size], asked: &Asked) -> String {
    let mut out = String::from("home,levels,type,rooms,net_m2,gross_m2,balcony_m2,sides");
    if asked.sun.is_some() {
        out += ",sun_21_dec_h,sun_21_mar_h,sun_21_jun_h";
    }
    if let Some((currency, _)) = &asked.sale {
        out += &format!(",price_m2,more_percent,price_{currency}");
    }
    out.push('\n');
    for (i, (h, s)) in homes.iter().zip(sizes).enumerate() {
        out += &format!(
            "{},{},{},{},{:.2},{:.2},{:.2},{}",
            h.name,
            p.level_ranges(&h.levels.iter().map(String::as_str).collect::<Vec<_>>()),
            h.kind.as_deref().unwrap_or(""),
            h.mix.map_or(String::new(), |_| h.plan()),
            s.net,
            s.gross,
            s.open,
            sides(s)
        );
        if let Some(sun) = &asked.sun {
            out += &sun[i].map_or(",,,".into(), |v| {
                v.iter().map(|h| format!(",{h:.1}")).collect::<String>()
            });
        }
        if let Some((_, sale)) = &asked.sale {
            out += &sale.offers[i].as_ref().map_or(",,,".into(), |o| {
                let all = [o.rate, o.more, o.price].map(decimal);
                format!(",{}", all.join(","))
            });
        }
        out.push('\n');
    }
    out
}

fn quoted(s: &str) -> String {
    Json::str(s).to_string()
}

fn json(p: &Project, homes: &[Home], sizes: &[Size], floor: f64, asked: &Asked) -> String {
    let list = |v: Vec<String>| v.join(",");
    let one = |(n, (h, s)): (usize, (&Home, &Size))| {
        let mut more = String::new();
        if let Some(sun) = &asked.sun {
            let hours = |v: [f64; 3]| {
                let v: Vec<String> = DAYS
                    .iter()
                    .zip(v)
                    .map(|((m, d), h)| format!("\"{m:02}-{d:02}\":{h:.2}"))
                    .collect();
                format!("{{{}}}", v.join(","))
            };
            more += &format!(",\"sun_h\":{}", sun[n].map_or("null".into(), hours));
        }
        if let Some((_, sale)) = &asked.sale {
            let offer = |o: &Offer| {
                format!(
                    "{{\"area_m2\":{},\"per_m2\":{},\"balcony_per_m2\":{},\"more_percent\":{},\"price\":{}}}",
                    decimal(o.area / 10),
                    decimal(o.rate),
                    decimal(o.balcony_rate),
                    decimal(o.more),
                    decimal(o.price)
                )
            };
            let offer = sale.offers[n].as_ref().map_or("null".into(), offer);
            more += &format!(",\"offer\":{offer}");
        }
        let rooms = h.rooms.iter().zip(&s.rooms).map(|(i, a)| {
            format!(
                "{{\"id\":{},\"use\":{},\"net_m2\":{a:.2},\"in_net\":{}}}",
                quoted(p.elements[*i].id().as_str()),
                quoted(usage(p, *i)),
                in_net(p, *i)
            )
        });
        let sides = s.sides.iter().map(|x| format!("\"{}\":{:.1}", x.0, x.1));
        format!(
            "{{\"id\":{},\"levels\":[{}],\"type\":{},\"rooms\":{},\"net_m2\":{:.2},\"gross_m2\":{:.2},\"balcony_m2\":{:.2},\"glass_m2\":{{{}}},\"spaces\":[{}]{more}}}",
            quoted(&h.id()),
            list(h.levels.iter().map(|l| quoted(l)).collect()),
            h.kind.as_ref().map_or("null".into(), |k| quoted(k)),
            h.mix.map_or("null".into(), |_| quoted(&h.plan())),
            s.net,
            s.gross,
            s.open,
            list(sides.collect()),
            list(rooms.collect())
        )
    };
    let all = homes.iter().zip(sizes).enumerate().map(one).collect();
    let sum = asked.sale.as_ref().map_or(String::new(), |(currency, s)| {
        let (currency, sum) = (quoted(currency), decimal(s.total));
        format!(",\"currency\":{currency},\"sum\":{sum}")
    });
    format!("{{\"homes\":[{}],\"floor_m2\":{floor:.2}{sum}}}", list(all))
}

/// Homes in a list before it says that there are more.
const LISTED: usize = 60;

/// What a price is made of, a line for each home.
fn price_list(homes: &[Home], sale: &Sale, currency: &str) {
    println!(
        "price of each home, {currency}: an estimate from the owner's price book, no valuation"
    );
    let short = |v: i64| money(v).trim_end_matches(".00").to_string();
    let area = |v: i64| decimal(v / 10);
    let row = |(h, o): (&Home, &Option<Offer>)| -> [String; 5] {
        let kind = h
            .kind
            .as_deref()
            .map_or(String::new(), |k| format!(" type {k}"));
        let Some(o) = o else {
            return [
                h.id(),
                h.plan() + &kind,
                "-".into(),
                String::new(),
                "-".into(),
            ];
        };
        let mut of = format!("{} m2 x {}", area(o.area), short(o.rate));
        if o.balcony > 0 && o.balcony_rate > 0 {
            of += &format!(" + {} x {}", area(o.balcony), short(o.balcony_rate));
        }
        let more = match o.more {
            0 => String::new(),
            v => {
                let sign = if v > 0 { "+" } else { "" };
                format!(
                    "{sign}{}%",
                    decimal(v).trim_end_matches('0').trim_end_matches('.')
                )
            }
        };
        [h.id(), h.plan() + &kind, of, more, short(o.price)]
    };
    let rows: Vec<[String; 5]> = homes.iter().zip(&sale.offers).map(row).collect();
    let wide = |k: usize| rows.iter().map(|r| r[k].chars().count()).max().unwrap_or(0);
    let w = [0, 1, 2, 3, 4].map(wide);
    for r in rows.iter().take(LISTED) {
        println!(
            "  {:a$}  {:b$}  {:c$}  {:>d$}  {:>e$}",
            r[0],
            r[1],
            r[2],
            r[3],
            r[4],
            a = w[0],
            b = w[1],
            c = w[2],
            d = w[3],
            e = w[4]
        );
    }
    if rows.len() > LISTED {
        println!("  and {} more: --csv list.csv", rows.len() - LISTED);
    }
    println!(
        "sum of {} homes: {currency} {}",
        rows.len(),
        short(sale.total)
    );
}

pub(crate) struct Flags<'a> {
    pub json: bool,
    pub csv: Option<&'a str>,
    pub sun: bool,
    pub prices: Option<&'a str>,
}

/// The price book of `homes`. `Err`: why not.
fn sales_book(file: &str) -> Result<Book, String> {
    let (book, d) = bimowl_cost::parse(file, &bimowl_core::resolve::FsLoader);
    if d.iter().any(|d| d.severity == Severity::Error) {
        let v: Vec<String> = d.iter().map(ToString::to_string).collect();
        return Err(v.join("\n"));
    }
    match book.sales.is_empty() {
        true => Err(format!(
            "bimowl homes: {file} has no `price home` line\n  hint: price home 60000 gross"
        )),
        false => Ok(book),
    }
}

pub(crate) fn run(path: &str, flags: Flags) -> ExitCode {
    let (as_json, to) = (flags.json, flags.csv);
    let book = match flags.prices.map(sales_book).transpose() {
        Ok(b) => b,
        Err(e) => {
            println!("{e}");
            return ExitCode::from(1);
        }
    };
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    let g = loaded.geometry(p);
    let all = homes(p, &g);
    let sizes = measure(p, &g, &all);
    let pairs: Vec<(Home, Size)> = all.iter().cloned().zip(sizes.iter().cloned()).collect();
    let mut asked = Asked::default();
    if flags.sun {
        asked.sun = bimowl_homes::sun::hours(p, &g, &pairs);
        if asked.sun.is_none() {
            println!("bimowl homes: {NOWHERE}");
            return ExitCode::from(1);
        }
    }
    if let Some(book) = &book {
        let (s, d) = sale(book, &units(p, &pairs));
        for d in &d {
            match as_json {
                true => eprintln!("{d}"),
                false => println!("{d}"),
            }
        }
        asked.sale = Some((book.currency.clone(), s));
    }
    if let Some(to) = to {
        if let Err(e) = std::fs::write(to, csv(p, &all, &sizes, &asked)) {
            println!("bimowl homes: cannot write {to}: {e}");
            return ExitCode::from(1);
        }
        println!("wrote {to}: {} homes", all.len());
        return ExitCode::SUCCESS;
    }
    let floor = bimowl_qto::summary::summary(p, &g, &bimowl_qto::takeoff(p, &g)).gross;
    if as_json {
        println!("{}", json(p, &all, &sizes, floor, &asked));
        return ExitCode::SUCCESS;
    }
    if all.is_empty() {
        println!(
            "homes: none\n  hint: a home is rooms with one name before the dot, a living room among them: space living within … as flat-1.living"
        );
        return ExitCode::SUCCESS;
    }
    let sum = |f: fn(&Size) -> f64| sizes.iter().map(f).sum::<f64>();
    let (net, gross) = (sum(|s| s.net), sum(|s| s.gross));
    println!(
        "homes: {} on {}; net {net:.1} m2, gross {gross:.1} ({:.0} % net), balconies {:.1}{}",
        all.len(),
        storeys(p, &all.iter().zip(&sizes).collect::<Vec<_>>()),
        net / gross.max(0.1) * 100.0,
        sum(|s| s.open),
        // slabs that end at the axes are smaller than the house
        match gross < floor {
            true => format!(
                "; {:.0} % of the {floor:.0} m2 of floor",
                gross / floor * 100.0
            ),
            false => String::new(),
        }
    );
    for x in groups(p, &g, &all, &sizes) {
        let of = |f: fn(&Size) -> f64| range(x.all.iter().map(|h| f(h.1)));
        let (first, size) = x.all[0];
        let mut looks: Vec<String> = x.all.iter().map(|h| sides(h.1)).collect();
        looks.sort();
        looks.dedup();
        looks.retain(|s| !s.is_empty());
        let mirrored = x.all.iter().skip(1);
        let mirrored = mirrored.filter(|h| same(p, &g, x.all[0], **h) == Ok(true));
        let mirrored = match (first.mix, mirrored.count()) {
            (None, _) | (_, 0) => String::new(),
            (_, n) => format!(", {n} mirrored"),
        };
        let low = match x.all.iter().any(|h| h.1.low > 0.05) {
            true => format!(" ({} of it too low under a slope)", of(|s| s.low)),
            false => String::new(),
        };
        println!(
            "{} {}: {} on {}{mirrored}; net {}{low}, gross {}, balcony {}{}",
            title(&x),
            first.plan(),
            x.all.len(),
            storeys(p, &x.all),
            of(|s| s.net),
            of(|s| s.gross),
            of(|s| s.open),
            match looks.is_empty() {
                true => String::new(),
                false => format!("; looks {}", looks.join(" or ")),
            }
        );
        if first.mix.is_some() {
            let rooms = first.rooms.iter().zip(&size.rooms);
            let rooms: Vec<String> = rooms
                .map(|(i, a)| {
                    let aside = if in_net(p, *i) { "" } else { " (not in net)" };
                    format!("{} {a:.1}{aside}", usage(p, *i))
                })
                .collect();
            println!("  {}", rooms.join(", "));
        }
        if let Some(sun) = &asked.sun {
            let mine = pairs.iter().zip(sun);
            let mine = mine.filter(|(h, _)| x.all.iter().any(|a| *a.0 == h.0));
            let mine: Vec<[f64; 3]> = mine.filter_map(|(_, s)| *s).collect();
            if !mine.is_empty() {
                let of = |k: usize| range(mine.iter().map(|s| s[k]));
                println!(
                    "  sun in the living room: {} h on 21 December, {} on 21 March, {} on 21 June",
                    of(0),
                    of(1),
                    of(2)
                );
            }
        }
    }
    let mut mix: Vec<(String, usize)> = Vec::new();
    for h in &all {
        let k = match h.mix {
            Some(_) => h.plan(),
            None => "not divided".into(),
        };
        match mix.iter_mut().find(|m| m.0 == k) {
            Some(m) => m.1 += 1,
            None => mix.push((k, 1)),
        }
    }
    mix.sort();
    let mix = mix.iter().map(|(k, n)| {
        let part = *n as f64 / all.len() as f64 * 100.0;
        format!("{k} {n} ({part:.0} %)")
    });
    println!("mix: {}", mix.collect::<Vec<_>>().join(", "));
    if let Some(sun) = &asked.sun {
        let mut v: Vec<(String, f64)> = all
            .iter()
            .zip(sun)
            .filter_map(|(h, s)| Some((h.id(), (*s)?[0])))
            .collect();
        v.sort_by(|a, b| a.1.total_cmp(&b.1));
        let less = v.iter().filter(|x| x.1 == 0.0).count();
        let least: Vec<String> = v
            .iter()
            .take(3)
            .map(|x| format!("{} {:.1}", x.0, x.1))
            .collect();
        if !v.is_empty() {
            println!(
                "sun: {less} of {} living rooms have none on 21 December; least {}\n  by geometry: clear sky, open horizon, the building and its neighbours in the way; trees, railings and screens left out\n  counted 1.2 m up at the inner face of the wall: a high summer sun that falls on the floor just behind the glass is not in it",
                v.len(),
                least.join(", ")
            );
        }
    }
    if let Some((currency, s)) = &asked.sale {
        price_list(&all, s, currency);
    }
    ExitCode::SUCCESS
}

/// `draw --home flat-1`: the sales plan of a home, a sheet for each of its levels.
pub(crate) fn drawn(path: &str, flags: [Option<&str>; 4], pages: crate::Pages) -> ExitCode {
    match sales(path, flags, pages) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            println!("bimowl draw: {e}");
            ExitCode::from(1)
        }
    }
}

/// The homes a name can mean: `flat-1`, `L02/flat-1`.
fn called<'a>(all: &'a [(Home, Size)], name: &str) -> Result<&'a (Home, Size), String> {
    let is = |h: &Home| {
        let on = |l: &String| format!("{l}/{}", h.name) == name;
        h.name == name || h.id() == name || h.levels.iter().any(on)
    };
    let found: Vec<&(Home, Size)> = all.iter().filter(|x| is(&x.0)).collect();
    let list = |v: &mut dyn Iterator<Item = String>| {
        let v: Vec<String> = v.collect();
        match v.len() {
            0..=8 => v.join(", "),
            n => format!("{} and {} more", v[..6].join(", "), n - 6),
        }
    };
    match found[..] {
        [one] => Ok(one),
        [] if all.is_empty() => Err(
            "no homes in this model\n  hint: name rooms by their home: space living within … as flat-1.living"
                .into(),
        ),
        [] => {
            let known = list(&mut all.iter().map(|x| x.0.id()));
            Err(format!("no home \"{name}\"\n  hint: homes: {known}"))
        }
        _ => {
            let known = list(&mut found.iter().map(|x| x.0.id()));
            Err(format!("{name} is on several levels\n  hint: one of {known}"))
        }
    }
}

/// Floors as they are finished, if anybody said so for one of the rooms.
pub(crate) fn usual(p: &Project, home: &Home) -> By {
    let finished = |i: &usize| {
        let f = p.types.finishes.get(usage(p, *i));
        f.is_some_and(|f| f.floor.is_some())
    };
    match home.rooms.iter().any(finished) {
        true => By::Finish,
        false => By::Use,
    }
}

/// The text of the mark of the office.
pub(crate) fn logo(p: &Project, path: &str) -> Result<Option<String>, String> {
    let Some(file) = p.office.as_ref().and_then(|o| o.logo.as_ref()) else {
        return Ok(None);
    };
    let at = std::path::Path::new(path);
    let dir = match at.is_dir() {
        true => at,
        false => at.parent().unwrap_or(at),
    };
    let text = std::fs::read_to_string(dir.join(file));
    text.map(Some).map_err(|e| format!("logo {file}: {e}"))
}

/// The kind and the bytes of a picture that a sheet can take as it is.
pub(crate) fn read_picture(file: &str) -> Result<(&'static str, Vec<u8>), String> {
    let bytes = std::fs::read(file).map_err(|e| format!("{file}: {e}"))?;
    if bimowl_pdf::picture::picture(&bytes).is_none() {
        return Err(format!(
            "{file}: not a JPEG or a PNG of 8 bit without transparency\n  hint: save it as JPEG"
        ));
    }
    let kind = match bytes.starts_with(&[0xff, 0xd8]) {
        true => "image/jpeg",
        false => "image/png",
    };
    Ok((kind, bytes))
}

/// Sun and price of the homes for a sheet, as far as asked for; what is wrong with a price is told.
pub(crate) fn offer(
    p: &Project,
    g: &Geometry,
    all: &[(Home, Size)],
    (sun, prices): (bool, Option<&str>),
) -> Result<Offered, String> {
    let sun = match sun {
        true => Some(bimowl_homes::sun::hours(p, g, all).ok_or(NOWHERE)?),
        false => None,
    };
    let Some(book) = prices.map(sales_book).transpose()? else {
        return Ok(Offered { sun, prices: None });
    };
    let (s, d) = sale(&book, &units(p, all));
    d.iter().for_each(|d| println!("{d}"));
    if d.iter().any(|d| d.severity == Severity::Error) {
        return Err("no price".into());
    }
    let each = s.offers.iter().map(|o| o.as_ref().map(|o| o.price));
    let prices = Some((book.currency, each.collect()));
    Ok(Offered { sun, prices })
}

const NOWHERE: &str =
    "no place on earth, so no sun\n  hint: site latitude 41.03 longitude 29.02 zone 3 north 10";

/// `bimowl catalogue`: a cover, a page for each type of home, a table of all.
pub(crate) fn catalogue(
    path: &str,
    flags: [Option<&str>; 4],
    more: (bool, Option<&str>),
) -> ExitCode {
    match book(path, flags, more) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            println!("bimowl catalogue: {e}");
            ExitCode::from(1)
        }
    }
}

/// The building as it stands, drawn as SVG: what is in the ground stays there.
pub(crate) fn standing(p: &Project, g: &Geometry) -> Vec<u8> {
    let mut seen = g.clone();
    for (e, it) in p.elements.iter().zip(&mut seen.items) {
        if e.kind() == Kind::Footing {
            *it = bimowl_geom::Item::empty(e.id(), e.kind());
        }
    }
    let drawn = bimowl_glb::svg::write_geometry(p, &seen, None, false);
    drawn.svg.into_bytes()
}

fn book(
    path: &str,
    [palette, by, cover, out]: [Option<&str>; 4],
    more: (bool, Option<&str>),
) -> Result<(), String> {
    let pal = crate::palette(palette)?;
    let asked = by.map(|b| crate::colours_by(Some(b))).transpose()?;
    if asked == Some(By::Home) {
        return Err("a page shows one home\n  hint: --by use or --by finish".into());
    }
    let Some((p, g)) = crate::load_ok(path, false) else {
        return Err("the model has errors".into());
    };
    let logo = logo(&p, path)?;
    let offer = offer(&p, &g, &sized(&p, &g), more)?;
    let picture = match cover {
        Some(file) => read_picture(file)
            .map_err(|e| format!("cover {e}; bimowl shots {path} lists the views to render; without --cover the building is drawn"))?,
        None => ("image/svg+xml", standing(&p, &g)),
    };
    let extra = Extra {
        logo: logo.as_deref(),
        cover: (picture.0, &picture.1),
        by: &|h| asked.unwrap_or_else(|| usual(&p, h)),
        offer: &offer,
    };
    let sheets = bimowl_draw::catalogue::catalogue(&p, &g, &pal, &extra);
    if sheets.is_empty() {
        return Err(
            "no homes in this model\n  hint: name rooms by their home: space living within … as flat-1.living"
                .into(),
        );
    }
    let stem = crate::default_out(path, "svg");
    let stem = format!("{}-catalogue", stem.trim_end_matches(".svg"));
    // a folder: a drawing for each page
    if let Some(dir) = out.filter(|o| !o.ends_with(".pdf")) {
        let name = std::path::Path::new(&stem).file_name();
        let name = name.map_or("catalogue".into(), |s| s.to_string_lossy());
        for (k, (page, svg)) in sheets.iter().enumerate() {
            let file = format!(
                "{}/{name}-{:02}-{page}.svg",
                dir.trim_end_matches('/'),
                k + 1
            );
            if !crate::write_out(&file, svg.as_bytes()) {
                return Err(format!("{file} not written"));
            }
        }
        println!(
            "wrote {} pages to {dir}: {name}-01-cover.svg …",
            sheets.len()
        );
        return Ok(());
    }
    let sheets = sheets.into_iter().map(|x| x.1).collect();
    crate::Pages(Some(sheets), None).write(out, &stem, &p.name)
}

/// `catalogue --web`: one HTML file to choose a home on.
pub(crate) fn web(path: &str, flags: [Option<&str>; 4], more: [Option<&str>; 2]) -> ExitCode {
    match page(path, flags, more) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            println!("bimowl catalogue: {e}");
            ExitCode::from(1)
        }
    }
}

fn page(
    path: &str,
    [palette, by, cover, out]: [Option<&str>; 4],
    [prices, state]: [Option<&str>; 2],
) -> Result<(), String> {
    use bimowl_homes::state::{FILE, State, states};
    let pal = crate::palette(palette)?;
    let asked = by.map(|b| crate::colours_by(Some(b))).transpose()?;
    if asked == Some(By::Home) {
        return Err("a plan shows one home\n  hint: --by use or --by finish".into());
    }
    if cover.is_some() {
        return Err("a page has no cover\n  hint: leave out --web, or --cover".into());
    }
    let book = prices.map(sales_book).transpose()?;
    let Some((p, g)) = crate::load_ok(path, false) else {
        return Err("the model has errors".into());
    };
    let all = sized(&p, &g);
    let logo = logo(&p, path)?;
    let mut diags = Vec::new();
    let beside = bimowl_core::resolve::join(&crate::load::entry(path), FILE);
    let file = state.map_or(beside, str::to_string);
    let known: Vec<Home> = all.iter().map(|h| h.0.clone()).collect();
    let states = match std::fs::read_to_string(&file) {
        Ok(text) => {
            let (s, d) = states(&file, &text, &known);
            diags.extend(d);
            Some(s)
        }
        Err(e) if state.is_some() => return Err(format!("cannot read {file}: {e}")),
        Err(_) => None,
    };
    let sale = book.map(|b| {
        let (s, d) = sale(&b, &units(&p, &all));
        diags.extend(d);
        (b.currency, s)
    });
    diags.iter().for_each(|d| println!("{d}"));
    if diags.iter().any(|d| d.severity == Severity::Error) {
        return Err("no page".into());
    }
    let sun = bimowl_homes::sun::hours(&p, &g, &all);
    let extra = bimowl_page::Extra {
        logo: logo.as_deref(),
        palette: &pal,
        by: &|h| asked.unwrap_or_else(|| usual(&p, h)),
        sun: sun.as_deref(),
        prices: sale.as_ref().map(|(c, s)| {
            let all = s.offers.iter().map(|o| o.as_ref().map(|o| o.price));
            (c.as_str(), all.collect())
        }),
        states: states.as_ref(),
    };
    let Some(html) = bimowl_page::write(&p, &g, &all, &extra) else {
        return Err(
            "no homes in this model\n  hint: name rooms by their home: space living within … as flat-1.living"
                .into(),
        );
    };
    let stem = crate::default_out(path, "svg");
    let to = format!("{}-homes.html", stem.trim_end_matches(".svg"));
    let to = out.unwrap_or(&to);
    if !crate::write_out(to, html.as_bytes()) {
        return Err(format!("{to} not written"));
    }
    let counts = states.map_or(String::new(), |s| {
        let n = |w: State| s.all.iter().filter(|x| **x == w).count();
        let each = State::ALL.map(|(w, name)| format!("{} {name}", n(w)));
        format!("; {}", each.join(", "))
    });
    let kb = html.len() / 1000;
    println!("wrote {to}: {} homes, {kb} KB{counts}", all.len());
    Ok(())
}

fn sales(
    path: &str,
    [home, palette, by, out]: [Option<&str>; 4],
    mut pages: crate::Pages,
) -> Result<(), String> {
    let pal = crate::palette(palette)?;
    let asked = by.map(|b| crate::colours_by(Some(b))).transpose()?;
    if asked == Some(By::Home) {
        return Err(
            "--by home is for a whole floor\n  hint: --level L00 --colour warm --by home".into(),
        );
    }
    let Some((p, g)) = crate::load_ok(path, false) else {
        return Err("the model has errors".into());
    };
    let all = sized(&p, &g);
    let name = home.filter(|h| !h.starts_with('-')).unwrap_or_default();
    let one = called(&all, name)?;
    let usual = usual(&p, &one.0);
    let logo = logo(&p, path)?;
    let by = asked.unwrap_or(usual);
    let sheets = home_svg(&p, &g, (&one.0, &one.1), &pal, by, logo.as_deref());
    let stem = crate::default_out(path, "svg");
    let stem = stem.trim_end_matches(".svg");
    let many = sheets.len() > 1;
    let (ext, long) = pages.single();
    for (level, svg) in sheets {
        let Some(svg) = pages.keep(svg) else {
            continue;
        };
        let file = match (out, many) {
            (Some(o), false) => o.to_string(),
            (Some(o), true) => {
                let o = o.strip_suffix(&format!(".{ext}")).unwrap_or(o);
                format!("{o}-{level}.{ext}")
            }
            (None, _) => format!("{stem}-{level}-{}.{ext}", one.0.name),
        };
        let Some(size) = crate::write_sheet(&file, &svg, long) else {
            return Err(format!("{file} not written"));
        };
        println!(
            "wrote {file}: {} palette {}, {} bytes",
            one.0.id(),
            pal.name,
            size
        );
    }
    let name = format!("{stem}-{}", one.0.id().replace('/', "-"));
    pages.write(out, &name, &p.name)
}
