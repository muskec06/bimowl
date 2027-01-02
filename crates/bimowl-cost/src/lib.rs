// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! bimowl-cost: money from a takeoff and a price book the user owns (D-015). Quantities are
//! rounded to 0.001 per element and summed as integers; amounts are integer minor units
//! (1/100), rounded half away from zero once per item. No floating-point sums of money.

pub mod book;
pub mod carbon;
pub mod export;
pub mod sale;

use bimowl_core::diag::Diagnostic;
use bimowl_core::model::kin;
use bimowl_core::model::{Kind, Layer, Project};
use bimowl_qto::{Face, Ground, Measure, Row, Sort, Takeoff};
pub use book::{After, Book, Energy, Item, Map, Until, Work, glob, parse};
use std::collections::{BTreeMap, BTreeSet};

/// One priced item of the budget.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub code: String,
    pub description: String,
    pub unit: &'static str,
    /// Quantity in thousandths of the unit.
    pub quantity: i64,
    /// Price per unit, minor units.
    pub price: i64,
    /// Amount, minor units.
    pub amount: i64,
    /// Elements that contributed.
    pub elements: usize,
    /// Of the terraces on the plot, not of the building; its own line even if the item is the same.
    pub site: bool,
}

/// The cost of a takeoff.
#[derive(Debug, Clone, PartialEq)]
pub struct Cost {
    pub currency: String,
    pub lines: Vec<Line>,
    pub total: i64,
    /// Elements no map matched, per (kind, type): count.
    pub unpriced: Vec<(Kind, String, usize)>,
    /// Layers and finishes no map matched, per (material, face): count.
    pub unpriced_layers: Vec<(String, Face, usize)>,
    /// Parts of terraces no map matched: count.
    pub unpriced_site: Vec<(Sort, usize)>,
}

impl Cost {
    /// How much of the total is the plot's and not the building's.
    pub fn site(&self) -> i64 {
        let own = self.lines.iter().filter(|l| l.site);
        own.map(|l| l.amount).sum()
    }
}

/// Whether a map takes a material. `wood` and `timber` are one, and glued timber is such.
fn of_material(pat: &Option<String>, v: &str) -> bool {
    let twin = match v {
        "wood" => "timber",
        "timber" => "wood",
        v => kin(v),
    };
    pat.as_ref().is_none_or(|p| glob(p, v) || glob(p, twin))
}

fn matches(m: &Map, r: &Row) -> bool {
    let ok = |pat: &Option<String>, v: &str| pat.as_ref().is_none_or(|p| glob(p, v));
    m.down == r.down
        && m.kind == Some(r.kind)
        && ok(&m.type_pat, &r.type_name)
        && ok(&m.level_pat, &r.level)
        && of_material(&m.material_pat, &r.material)
}

fn matches_layer(m: &Map, face: Face, r: &Row) -> bool {
    let same = Map {
        kind: Some(r.kind),
        ..m.clone()
    };
    // skirting is counted in metres and nothing else is: wood on the floor is not its price
    let metres = (m.measure == Measure::Length) == (face == Face::Skirting);
    let own = m.kind.is_none() && m.site.is_none();
    metres && own && m.face.is_none_or(|f| f == face) && matches(&same, r)
}

fn matches_site(m: &Map, x: &Ground) -> bool {
    m.down == x.down && m.site == Some(x.sort) && of_material(&m.material_pat, &x.material)
}

/// What a quantity in thousandths costs at a price in minor units, rounded as [`cost`] does.
pub fn amount(quantity: i64, price: i64) -> i64 {
    mul_div(quantity, price, 1000)
}

/// `a * b / d` rounded half away from zero.
fn mul_div(a: i64, b: i64, d: i64) -> i64 {
    let n = i128::from(a) * i128::from(b);
    let d = i128::from(d);
    let q = (n.abs() + d / 2) / d;
    (if n < 0 { -q } else { q }) as i64
}

/// The book with what the products of the model say they cost (`type piece … price`), for those no
/// map of the book prices.
pub fn with_products(book: &Book, p: &Project, t: &Takeoff) -> Book {
    let mut out = book.clone();
    for (name, x) in &p.types.products {
        let Some(price) = x.price else { continue };
        let of = |r: &&Row| r.kind == Kind::Piece && r.type_name == *name;
        let mut rows = t.rows.iter().filter(of).peekable();
        if rows.peek().is_none() || rows.any(|r| book.maps.iter().any(|m| matches(m, r))) {
            continue;
        }
        let taken = |c: &str| out.items.iter().any(|i| i.code == c);
        let mut code = x.code.as_deref().unwrap_or(name).replace(' ', "-");
        while taken(&code) {
            code = format!("{code}+");
        }
        let maker = x.maker.iter().map(|m| format!(", {m}"));
        out.items.push(Item {
            code: code.clone(),
            description: format!("{name}{}", maker.collect::<String>()),
            unit: "pcs",
            price: Some((price * 100.0).round() as i64),
            carbon: None,
            from: None,
            file: x.at.0.clone(),
            line: x.at.1,
        });
        out.maps.push(Map {
            code,
            down: false,
            kind: Some(Kind::Piece),
            face: None,
            site: None,
            type_pat: Some(name.clone()),
            level_pat: None,
            material_pat: None,
            measure: Measure::Count,
            file: x.at.0.clone(),
            line: x.at.1,
        });
    }
    out
}

/// What one element, or one layer or finish of it, counts toward an item.
#[derive(Debug, Clone, PartialEq)]
pub struct Share<'a> {
    pub code: &'a str,
    pub row: &'a Row,
    /// A layer or finish of the element, not the element.
    pub layer: bool,
    /// In thousandths of the unit.
    pub quantity: i64,
}

/// Every share of every item, elements first: the sums of [`cost`] taken apart.
pub fn shares<'a>(book: &'a Book, t: &'a Takeoff) -> Vec<Share<'a>> {
    let mut out = Vec::new();
    for r in &t.rows {
        for m in book.maps.iter().filter(|m| matches(m, r)) {
            if !t.part_of(r, |x| matches(m, x)) {
                let v = r.of_material(m.measure).unwrap_or(0.0);
                out.push(Share {
                    code: &m.code,
                    row: r,
                    layer: false,
                    quantity: (v * 1000.0).round() as i64,
                });
            }
        }
    }
    for (face, r) in &t.layers {
        for m in book.maps.iter().filter(|m| matches_layer(m, *face, r)) {
            let v = r.get(m.measure).unwrap_or(0.0);
            out.push(Share {
                code: &m.code,
                row: r,
                layer: true,
                quantity: (v * 1000.0).round() as i64,
            });
        }
    }
    out
}

/// What terraces count toward each item, and how many parts of them do.
pub fn site_shares<'a>(book: &'a Book, t: &Takeoff) -> BTreeMap<&'a str, (i64, usize)> {
    let mut out = BTreeMap::new();
    for x in &t.site {
        for m in book.maps.iter().filter(|m| matches_site(m, x)) {
            let e = out.entry(m.code.as_str()).or_insert((0, 0));
            e.0 += (x.get(m.measure).unwrap_or(0.0) * 1000.0).round() as i64;
            e.1 += 1;
        }
    }
    out
}

/// So many map lines that match nothing are named.
const SAID: usize = 6;

/// Prices `t` with `book`. Every map adds its measure of every matching element to its
/// item; an element may count toward several items. Openings are deductions already
/// netted in their hosts, so they are never reported as unpriced. Diagnostics: W0201 per
/// unpriced kind and type, W0202 for the maps that matched nothing.
pub fn cost(book: &Book, t: &Takeoff) -> (Cost, Vec<Diagnostic>) {
    let mut qty: BTreeMap<&str, (i64, usize)> = BTreeMap::new();
    let mut used = vec![false; book.maps.len()];
    let mut unpriced: BTreeMap<(bool, usize, String), usize> = BTreeMap::new();
    let dressed: BTreeSet<&str> = t
        .layers
        .iter()
        .filter(|(face, r)| book.maps.iter().any(|m| matches_layer(m, *face, r)))
        .map(|(_, r)| r.id.as_str())
        .collect();
    // a wall of studs that says what they are of is bought by its layers
    let studded: BTreeSet<&str> = t
        .layers
        .iter()
        .filter(|(f, r)| {
            let taken = |m: &Map| matches_layer(m, *f, r);
            Layer::part(&r.material).is_some() && book.maps.iter().any(taken)
        })
        .map(|(_, r)| r.id.as_str())
        .collect();
    for r in &t.rows {
        let mut priced = false;
        for (i, m) in book.maps.iter().enumerate() {
            if !matches(m, r) {
                continue;
            }
            if t.part_of(r, |x| matches(m, x)) {
                priced = true; // a room of a flat that this map prices already
                continue;
            }
            let v = r.of_material(m.measure).unwrap_or(0.0);
            let e = qty.entry(m.code.as_str()).or_insert((0, 0));
            e.0 += (v * 1000.0).round() as i64;
            e.1 += 1;
            used[i] = true;
            priced = true;
        }
        // a room is priced by what it wears
        priced |= r.kind == Kind::Space && dressed.contains(r.id.as_str());
        priced |= r.material == "stud" && studded.contains(r.id.as_str());
        if !priced && r.kind != Kind::Opening {
            let k = Kind::ALL.iter().position(|k| *k == r.kind).unwrap_or(0);
            *unpriced
                .entry((r.down, k, r.type_name.clone()))
                .or_insert(0) += 1;
        }
    }
    let mut bare: BTreeMap<(String, Face), usize> = BTreeMap::new();
    for (face, r) in &t.layers {
        let mut priced = false;
        for (i, m) in book.maps.iter().enumerate() {
            if !matches_layer(m, *face, r) {
                continue;
            }
            let v = r.get(m.measure).unwrap_or(0.0);
            let e = qty.entry(m.code.as_str()).or_insert((0, 0));
            e.0 += (v * 1000.0).round() as i64;
            e.1 += 1;
            used[i] = true;
            priced = true;
        }
        // plain glass is in the `glass_area` of its wall
        if !priced && *face != Face::Glass && !r.down {
            *bare.entry((r.material.clone(), *face)).or_insert(0) += 1;
        }
    }
    let plot = site_shares(book, t);
    let (mut lines, mut silent) = (Vec::new(), Vec::new());
    for (all, site) in [(&qty, false), (&plot, true)] {
        for it in &book.items {
            let Some(&(q, n)) = all.get(it.code.as_str()) else {
                continue;
            };
            let Some(price) = it.price else {
                let msg = format!("item {} has no price", it.code);
                let d = Diagnostic::warning(&it.file, it.line, 1, "W0207", msg);
                let hint = format!("item {} \"…\" unit {} price 100", it.code, it.unit);
                silent.push(d.with_hint(hint));
                continue;
            };
            lines.push(Line {
                code: it.code.clone(),
                description: match site {
                    true => format!("{} (site)", it.description),
                    false => it.description.clone(),
                },
                unit: it.unit,
                quantity: q,
                price,
                amount: mul_div(q, price, 1000),
                elements: n,
                site,
            });
        }
    }
    let mut unpriced_site: BTreeMap<(bool, Sort), usize> = BTreeMap::new();
    for x in &t.site {
        let mut priced = false;
        for (i, m) in book.maps.iter().enumerate() {
            if matches_site(m, x) {
                (used[i], priced) = (true, true);
            }
        }
        if !priced {
            *unpriced_site.entry((x.down, x.sort)).or_insert(0) += 1;
        }
    }
    let mut diags = Vec::new();
    let unpriced: Vec<(bool, Kind, String, usize)> = unpriced
        .into_iter()
        .map(|((down, k, ty), n)| (down, Kind::ALL[k], ty, n))
        .collect();
    for (down, k, ty, n) in &unpriced {
        let filter = if ty == "-" {
            String::new()
        } else {
            format!(" type {ty}")
        };
        diags.push(
            Diagnostic::warning(
                &book.file,
                1,
                1,
                "W0201",
                format!(
                    "no price for {}{n} {}{}{}",
                    if *down { "taking down " } else { "" },
                    k.as_str(),
                    if *n == 1 { "" } else { "s" },
                    if ty == "-" {
                        String::new()
                    } else {
                        format!(" of type {ty}")
                    }
                ),
            )
            .with_hint(format!(
                "map <item> {}{}{filter} measure <...>",
                if *down { "down " } else { "" },
                k.as_str()
            )),
        );
    }
    let unpriced_layers: Vec<(String, Face, usize)> =
        bare.into_iter().map(|((m, f), n)| (m, f, n)).collect();
    for (m, f, n) in &unpriced_layers {
        let on = f.name();
        let msg = format!("no price for {m} on {on} in {n} elements");
        let hint = format!("map <item> layer on {on} material {m} measure area");
        diags.push(Diagnostic::warning(&book.file, 1, 1, "W0201", msg).with_hint(hint));
    }
    for ((down, sort), n) in &unpriced_site {
        let (word, down) = (sort.name(), if *down { "down " } else { "" });
        let of = if down.is_empty() { "" } else { "taking down " };
        let s = if *n == 1 { "" } else { "s" };
        let word = match sort.garden() {
            true => word.to_string(),
            false => format!("terrace {word}"),
        };
        let msg = format!("no price for {of}{word} ({n} part{s})");
        let hint = format!(
            "map <item> {down}{word} measure {}",
            Ground::measures(*sort)[0].name()
        );
        diags.push(Diagnostic::warning(&book.file, 1, 1, "W0201", msg).with_hint(hint));
    }
    let mut idle = Vec::new();
    for (m, u) in book.maps.iter().zip(&used) {
        // a book for many buildings: those without a terrace need no price for one
        if let Some(s) = m.site
            && !t
                .site
                .iter()
                .any(|x| x.sort == s || !s.garden() && !x.sort.garden())
        {
            continue;
        }
        // prices of taking down wait for a building with works
        if !u && (!m.down || t.rows.iter().any(|r| r.down) || t.site.iter().any(|x| x.down)) {
            let of = match m.site {
                Some(x) => format!("terrace {}", x.name()),
                None => m.kind.map_or("layer", Kind::as_str).to_string(),
            };
            idle.push((m, format!("{} {of}", m.code)));
        }
    }
    // a book for many buildings has many lines one of them does not need: one answer for all
    let names: Vec<&str> = idle.iter().take(SAID).map(|x| x.1.as_str()).collect();
    if let [(m, _), more @ ..] = &idle[..] {
        let msg = match (more.len() + 1, idle.len().saturating_sub(SAID)) {
            (1, _) => format!("map {} matches no element", names[0]),
            (n, 0) => format!("{n} map lines match no element: {}", names.join(", ")),
            (n, k) => format!(
                "{n} map lines match no element: {}, {k} more",
                names.join(", ")
            ),
        };
        diags.push(Diagnostic::warning(&m.file, m.line, 1, "W0202", msg));
    }
    silent.dedup();
    diags.extend(silent);
    let total = lines.iter().map(|l| l.amount).sum();
    (
        Cost {
            currency: book.currency.clone(),
            lines,
            total,
            unpriced: (unpriced.into_iter())
                .map(|(_, k, ty, n)| (k, ty, n))
                .collect(),
            unpriced_layers,
            unpriced_site: (unpriced_site.into_iter())
                .map(|((_, x), n)| (x, n))
                .collect(),
        },
        diags,
    )
}

/// `1234567.8` style amounts: minor units as `1,234,567.80`.
pub fn money(minor: i64) -> String {
    let neg = minor < 0;
    let m = minor.unsigned_abs();
    let int = (m / 100).to_string();
    let mut s = String::new();
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (int.len() - i).is_multiple_of(3) {
            s.push(',');
        }
        s.push(c);
    }
    format!("{}{s}.{:02}", if neg { "-" } else { "" }, m % 100)
}

/// Minor units as a plain decimal for machines: `1234567.80`.
pub fn decimal(minor: i64) -> String {
    let m = minor.unsigned_abs();
    format!(
        "{}{}.{:02}",
        if minor < 0 { "-" } else { "" },
        m / 100,
        m % 100
    )
}

/// Thousandths as `12.345`.
pub fn milli(q: i64) -> String {
    let m = q.unsigned_abs();
    format!(
        "{}{}.{:03}",
        if q < 0 { "-" } else { "" },
        m / 1000,
        m % 1000
    )
}

#[cfg(test)]
mod tests;
