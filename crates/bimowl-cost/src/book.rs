// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Price book parser (docs/PRICEBOOK.md). One statement per line, words separated by
//! spaces, `"quoted text"`, `#` comments:
//!
//! ```text
//! currency TRY
//! import walls.prices
//! item CONC-WALL "Reinforced concrete walls" unit m3 price 4000
//! map CONC-WALL wall material concrete measure volume
//! ```

use bimowl_core::diag::Diagnostic;
use bimowl_core::model::Kind;
use bimowl_core::resolve::Loader;
use bimowl_qto::{Face, Ground, Measure, Sort};
use std::collections::BTreeSet;

/// A cost item: what a unit of work costs.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub code: String,
    pub description: String,
    pub unit: &'static str,
    /// Price per unit in minor units (1/100); a book of carbon alone has none.
    pub price: Option<i64>,
    /// Hundredths of a kg of CO2 (equivalent) per unit; less than nothing for what has taken some in.
    pub carbon: Option<i64>,
    /// Who says so: `from "EPD 1234"`.
    pub from: Option<String>,
    pub file: String,
    pub line: u32,
}

/// A mapping rule: which elements' measure counts toward an item.
#[derive(Debug, Clone, PartialEq)]
pub struct Map {
    pub code: String,
    /// What is taken down, not what is built.
    pub down: bool,
    /// `None` for layers and finishes, and for terraces.
    pub kind: Option<Kind>,
    /// What the layer or finish is on.
    pub face: Option<Face>,
    /// A part of a terrace: `map X terrace wall …`.
    pub site: Option<Sort>,
    pub type_pat: Option<String>,
    pub level_pat: Option<String>,
    pub material_pat: Option<String>,
    pub measure: Measure,
    pub file: String,
    pub line: u32,
}

/// A crew that goes up the building: `work facade CURTAIN 70 after frame gap 3`.
#[derive(Debug, Clone, PartialEq)]
pub struct Work {
    pub name: String,
    /// Items in the order they are done on a level, and how many units a day.
    pub items: Vec<(String, f64)>,
    pub after: Vec<After>,
    pub file: String,
    pub line: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct After {
    pub work: String,
    pub until: Until,
}

/// How far the other work must be before this one starts on a level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Until {
    /// Done on that level and so many above it.
    Above(usize),
    /// Done everywhere.
    All,
}

/// What a kWh gives off: `energy heat carbon 0.2 from "gas, boiler included"`.
#[derive(Debug, Clone, PartialEq)]
pub struct Energy {
    /// `heat` or `power`.
    pub of: &'static str,
    /// kg of CO2 (equivalent).
    pub carbon: f64,
    pub from: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Book {
    pub currency: String,
    pub items: Vec<Item>,
    pub maps: Vec<Map>,
    /// `energy` lines, one for heat and one for power at most.
    pub energy: Vec<Energy>,
    /// `work` lines, each after those it waits for.
    pub works: Vec<Work>,
    /// Working days a week (`week 6`); 5 if nothing says.
    pub week: Option<u32>,
    /// `price home` lines.
    pub sales: Vec<crate::sale::Rule>,
    /// Prices of homes end on whole multiples of so many minor units.
    pub round: Option<i64>,
    /// The entry file, where book-wide diagnostics point.
    pub file: String,
}

impl Book {
    pub fn item(&self, code: &str) -> Option<&Item> {
        self.items.iter().find(|i| i.code == code)
    }
}

/// `*` matches any run of characters; everything else matches itself.
pub fn glob(pat: &str, s: &str) -> bool {
    match pat.split_once('*') {
        None => pat == s,
        Some((head, rest)) => {
            let Some(tail) = s.strip_prefix(head) else {
                return false;
            };
            (0..=tail.len())
                .filter(|&i| tail.is_char_boundary(i))
                .any(|i| glob(rest, &tail[i..]))
        }
    }
}

/// Words of a line with their 1-based columns; quotes keep spaces; `#` ends the line.
/// `Err(col)` for an unclosed quote.
pub fn words(line: &str) -> Result<Vec<(usize, String)>, usize> {
    let mut out = Vec::new();
    let mut it = line.char_indices().peekable();
    while let Some(&(i, c)) = it.peek() {
        if c == '#' {
            break;
        }
        if c.is_whitespace() {
            it.next();
            continue;
        }
        if c == '"' {
            it.next();
            let mut w = String::new();
            let mut closed = false;
            for (_, c) in it.by_ref() {
                if c == '"' {
                    closed = true;
                    break;
                }
                w.push(c);
            }
            if !closed {
                return Err(i + 1);
            }
            out.push((i + 1, w));
        } else {
            let mut w = String::new();
            while let Some(&(_, c)) = it.peek() {
                if c.is_whitespace() || c == '#' {
                    break;
                }
                w.push(c);
                it.next();
            }
            out.push((i + 1, w));
        }
    }
    Ok(out)
}

/// `4200`, `4200.5`, `4200.50` → minor units; at most two decimals, not negative.
pub(crate) fn hundredths(s: &str) -> Option<i64> {
    let (int, frac) = s.split_once('.').unwrap_or((s, ""));
    if int.is_empty() || frac.len() > 2 || !int.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if !frac.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let f: i64 = format!("{frac:0<2}").parse().ok()?;
    int.parse::<i64>().ok()?.checked_mul(100)?.checked_add(f)
}

#[cfg(test)]
pub(crate) fn money_for_tests(s: &str) -> Option<i64> {
    hundredths(s)
}

fn unit(s: &str) -> Option<&'static str> {
    ["m", "m2", "m3", "pcs"].into_iter().find(|u| *u == s)
}

struct Parser<'a> {
    loader: &'a dyn Loader,
    book: Book,
    diags: Vec<Diagnostic>,
    seen: BTreeSet<String>,
    codes: BTreeSet<String>,
}

impl Parser<'_> {
    fn file(&mut self, path: &str, from: Option<(&str, u32, u32)>) {
        if !self.seen.insert(path.to_string()) {
            return; // each file once; a cycle is harmless here
        }
        let src = match self.loader.read(path) {
            Ok(s) => s,
            Err(e) => {
                let (f, l, c) = from.unwrap_or((path, 0, 0));
                self.diags.push(Diagnostic::error(
                    f,
                    l,
                    c,
                    "E0208",
                    format!("cannot read price book {path}: {e}"),
                ));
                return;
            }
        };
        for (n, line) in src.lines().enumerate() {
            self.line(path, n as u32 + 1, line);
        }
    }

    fn line(&mut self, file: &str, ln: u32, text: &str) {
        let err = |col: usize, code: &'static str, msg: String| {
            Diagnostic::error(file, ln, col as u32, code, msg)
        };
        let w = match words(text) {
            Ok(w) => w,
            Err(col) => {
                self.diags
                    .push(err(col, "E0201", "unclosed quote".into()).with_hint("close it with \""));
                return;
            }
        };
        let Some((c0, head)) = w.first() else {
            return;
        };
        let arg = |i: usize| w.get(i).map(|x| x.1.as_str());
        let col = |i: usize| w.get(i).map_or(text.len() + 1, |x| x.0);
        match head.as_str() {
            "currency" => {
                let Some(cur) = arg(1).filter(|_| w.len() == 2) else {
                    self.diags.push(
                        err(*c0, "E0201", "currency takes one word".into())
                            .with_hint("currency TRY"),
                    );
                    return;
                };
                if !self.book.currency.is_empty() && self.book.currency != cur {
                    self.diags.push(err(
                        col(1),
                        "E0207",
                        format!("currency {cur} differs from {}", self.book.currency),
                    ));
                    return;
                }
                self.book.currency = cur.to_string();
            }
            "import" => match arg(1).filter(|_| w.len() == 2) {
                Some(rel) => {
                    let path = bimowl_core::resolve::join(file, rel);
                    self.file(&path, Some((file, ln, col(1) as u32)));
                }
                None => self.diags.push(
                    err(*c0, "E0201", "import takes one path".into())
                        .with_hint("import walls.prices"),
                ),
            },
            "item" => {
                // item <code> "<description>" unit <u> [price <p>] [carbon <kg> [from "<source>"]]
                let hint = "item CONC-WALL \"Concrete walls\" unit m3 price 4000 [carbon 250 from \"EPD …\"]";
                let more = w.get(5..).unwrap_or_default();
                let words: Vec<&str> = more.iter().map(|x| x.1.as_str()).collect();
                let (price_at, rest) = match words[..] {
                    ["price", _, ..] => (Some(6), 2),
                    _ => (None, 0),
                };
                let (carbon_at, from) = match words[rest..] {
                    [] if price_at.is_some() => (None, None),
                    ["carbon", _] => (Some(6 + rest), None),
                    ["carbon", _, "from", x] => (Some(6 + rest), Some(x.to_string())),
                    _ => (None, None),
                };
                let read = rest + carbon_at.map_or(0, |_| 2) + from.iter().len() * 2;
                if arg(3) != Some("unit") || words.is_empty() || read != words.len() {
                    self.diags
                        .push(err(*c0, "E0201", "malformed item".into()).with_hint(hint));
                    return;
                }
                let code = arg(1).unwrap_or_default().to_string();
                let Some(u) = unit(arg(4).unwrap_or_default()) else {
                    self.diags.push(
                        err(
                            col(4),
                            "E0206",
                            format!("unknown unit {}", arg(4).unwrap_or("")),
                        )
                        .with_hint("units: m, m2, m3, pcs"),
                    );
                    return;
                };
                let value = |at: Option<usize>, signed: bool| -> Result<Option<i64>, usize> {
                    let Some(i) = at else { return Ok(None) };
                    let t = arg(i).unwrap_or_default();
                    let (sign, t) = match t.strip_prefix('-') {
                        Some(t) if signed => (-1, t),
                        _ => (1, t),
                    };
                    hundredths(t).map(|v| Some(sign * v)).ok_or(i)
                };
                let (price, carbon) = match (value(price_at, false), value(carbon_at, true)) {
                    (Ok(a), Ok(b)) => (a, b),
                    (Err(i), _) | (_, Err(i)) => {
                        let (what, t) = (arg(i - 1).unwrap_or(""), arg(i).unwrap_or(""));
                        self.diags.push(
                            err(col(i), "E0201", format!("bad {what} {t}"))
                                .with_hint("a number with at most two decimals, e.g. 4200.50"),
                        );
                        return;
                    }
                };
                if !self.codes.insert(code.clone()) {
                    self.diags.push(err(
                        col(1),
                        "E0202",
                        format!("item {code} is defined twice"),
                    ));
                    return;
                }
                self.book.items.push(Item {
                    code,
                    description: arg(2).unwrap_or_default().to_string(),
                    unit: u,
                    price,
                    carbon,
                    from,
                    file: file.to_string(),
                    line: ln,
                });
            }
            "map" => self.map(file, ln, &w, text.len() + 1),
            "work" => self.work(file, ln, &w, text.len() + 1),
            "week" => match arg(1).and_then(|d| d.parse().ok()).filter(|_| w.len() == 2) {
                Some(d @ 1..=7) if self.book.week.is_none() => self.book.week = Some(d),
                Some(1..=7) => {
                    let msg = "second `week` line".to_string();
                    self.diags.push(err(*c0, "E0202", msg));
                }
                _ => self.diags.push(
                    err(
                        col(1),
                        "E0201",
                        "week takes the working days, 1 to 7".into(),
                    )
                    .with_hint("week 6"),
                ),
            },
            "energy" => self.energy(file, ln, &w),
            "price" => self.price(file, ln, &w, text.len() + 1),
            other => self.diags.push(
                err(*c0, "E0201", format!("unknown statement \"{other}\"")).with_hint(
                    "statements: currency, import, item, map, energy, work, week, price",
                ),
            ),
        }
    }

    /// `energy heat|power carbon <kg for a kWh> [from "<source>"]`
    fn energy(&mut self, file: &str, ln: u32, w: &[(usize, String)]) {
        let bad = |i: usize, code: &'static str, msg: String| {
            let col = w.get(i).map_or(1, |x| x.0) as u32;
            Diagnostic::error(file, ln, col, code, msg).with_hint(
                "energy heat carbon 0.2 from \"…\" (kg of CO2 for a kWh), energy power carbon 0.4",
            )
        };
        let words: Vec<&str> = w.iter().map(|x| x.1.as_str()).collect();
        let (of, value, from) = match words[1..] {
            [of, "carbon", v] => (of, v, None),
            [of, "carbon", v, "from", x] => (of, v, Some(x.to_string())),
            _ => {
                self.diags.push(bad(0, "E0201", "malformed energy".into()));
                return;
            }
        };
        let Some(of) = ["heat", "power"].into_iter().find(|x| *x == of) else {
            let msg = format!("energy is heat or power, not \"{of}\"");
            self.diags.push(bad(1, "E0201", msg));
            return;
        };
        let carbon = value
            .parse()
            .ok()
            .filter(|v: &f64| (0.0..=10.0).contains(v));
        let Some(carbon) = carbon else {
            self.diags
                .push(bad(3, "E0201", format!("bad carbon {value}")));
            return;
        };
        if self.book.energy.iter().any(|e| e.of == of) {
            self.diags
                .push(bad(1, "E0202", format!("energy {of} is given twice")));
            return;
        }
        self.book.energy.push(Energy { of, carbon, from });
    }

    /// `price home …`.
    fn price(&mut self, file: &str, ln: u32, w: &[(usize, String)], eol: usize) {
        let col = |i: usize| w.get(i).map_or(eol, |x| x.0) as u32;
        let bad = |i: usize, code: &'static str, msg: String| {
            Diagnostic::error(file, ln, col(i), code, msg).with_hint(
                "price home 60000 gross | 20000 balcony | +1% storey | +5% looks s [type A] [level L0*] [rooms 2+1] | round 1000",
            )
        };
        let words: Vec<&str> = w.iter().map(|x| x.1.as_str()).collect();
        match words[1..] {
            ["home", "round", to] => match hundredths(to) {
                Some(1..) if self.book.round.is_some() => {
                    let msg = "second `price home round` line".to_string();
                    self.diags.push(bad(0, "E0202", msg));
                }
                Some(v @ 1..) => self.book.round = Some(v),
                _ => self
                    .diags
                    .push(bad(3, "E0201", format!("cannot round to {to}"))),
            },
            ["home", ref rest @ ..] => match crate::sale::rule(rest, file, ln) {
                Ok(r) => self.book.sales.push(r),
                Err((i, msg)) => self.diags.push(bad(i + 2, "E0201", msg)),
            },
            _ => {
                let msg = "only a home has a `price` line".to_string();
                self.diags.push(bad(1, "E0201", msg));
            }
        }
    }

    fn work(&mut self, file: &str, ln: u32, w: &[(usize, String)], eol: usize) {
        let hint = "work frame CONC-SLAB 80, CONC-COL 20 [after piles all] [after frame gap 3]";
        let bad = |col: usize, code: &'static str, msg: String| {
            Diagnostic::error(file, ln, col as u32, code, msg).with_hint(hint)
        };
        let word = |i: usize| w.get(i).map(|x| x.1.trim_end_matches(','));
        let col = |i: usize| w.get(i).map_or(eol, |x| x.0);
        let Some(name) = word(1) else {
            self.diags
                .push(bad(eol, "E0201", "work needs a name".into()));
            return;
        };
        if self.book.works.iter().any(|x| x.name == name) {
            let msg = format!("work {name} is defined twice");
            self.diags.push(bad(col(1), "E0202", msg));
            return;
        }
        let mut out = Work {
            name: name.to_string(),
            items: Vec::new(),
            after: Vec::new(),
            file: file.to_string(),
            line: ln,
        };
        let mut i = 2;
        while let Some(code) = word(i).filter(|x| *x != "after") {
            let pace = word(i + 1).and_then(|x| x.parse::<f64>().ok());
            let Some(pace) = pace.filter(|x| *x > 0.0 && x.is_finite()) else {
                let msg = format!("{code} needs what is done in a day, in its unit");
                self.diags.push(bad(col(i + 1), "E0201", msg));
                return;
            };
            let mut all = self.book.works.iter().flat_map(|x| &x.items);
            if all.any(|x| x.0 == code) || out.items.iter().any(|x| x.0 == code) {
                let msg = format!("{code} is in two works");
                self.diags.push(bad(col(i), "E0202", msg));
                return;
            }
            out.items.push((code.to_string(), pace));
            i += 2;
        }
        if out.items.is_empty() {
            self.diags
                .push(bad(col(2), "E0201", "work needs items".into()));
            return;
        }
        while word(i).is_some() {
            if word(i) != Some("after") {
                self.diags
                    .push(bad(col(i), "E0201", "expected `after`".into()));
                return;
            }
            let of = word(i + 1).unwrap_or_default().to_string();
            if !self.book.works.iter().any(|x| x.name == of) {
                let msg = format!("no work \"{of}\" above this line");
                self.diags.push(bad(col(i + 1), "E0203", msg));
                return;
            }
            i += 2;
            let until = match word(i) {
                Some("all") => {
                    i += 1;
                    Until::All
                }
                Some("gap") => {
                    let Some(n) = word(i + 1).and_then(|x| x.parse().ok()) else {
                        let msg = "gap takes a number of levels".to_string();
                        self.diags.push(bad(col(i + 1), "E0201", msg));
                        return;
                    };
                    i += 2;
                    Until::Above(n)
                }
                _ => Until::Above(0),
            };
            out.after.push(After { work: of, until });
        }
        self.book.works.push(out);
    }

    fn map(&mut self, file: &str, ln: u32, w: &[(usize, String)], eol: usize) {
        let err = |col: usize, code: &'static str, msg: String| {
            Diagnostic::error(file, ln, col as u32, code, msg)
        };
        let hint = "map CONC-WALL wall material concrete measure volume";
        if w.len() < 3 {
            self.diags
                .push(err(w[0].0, "E0201", "malformed map".into()).with_hint(hint));
            return;
        }
        // `map BREAK down wall …`
        let down = w[2].1 == "down" && w.len() > 3;
        let rest: Vec<(usize, String)>;
        let w = match down {
            true => {
                rest = w
                    .iter()
                    .enumerate()
                    .filter(|x| x.0 != 2)
                    .map(|x| x.1.clone())
                    .collect();
                &rest[..]
            }
            false => w,
        };
        // `map GREEN hedge …`: a part of the site by its own name
        let garden: Vec<(usize, String)>;
        let w = match Sort::parse(&w[2].1).filter(|s| s.garden()) {
            Some(_) => {
                let more = (w[2].0, "terrace".to_string());
                garden = (w[..2].iter().cloned())
                    .chain([more])
                    .chain(w[2..].iter().cloned())
                    .collect();
                &garden[..]
            }
            None => w,
        };
        let layer = w[2].1 == "layer";
        // `map WALLS terrace wall …`: the part stands where other maps have their first clause
        let terrace = w[2].1 == "terrace";
        let site = w.get(3).filter(|_| terrace).and_then(|x| Sort::parse(&x.1));
        if terrace && site.is_none() {
            let c = w.get(3).map_or(eol, |x| x.0);
            let names: Vec<_> = Sort::ALL.iter().map(|x| x.name()).collect();
            let msg = "terrace needs what of it is priced".to_string();
            let hint = format!("map <item> terrace {} …", names.join("|"));
            self.diags.push(err(c, "E0204", msg).with_hint(hint));
            return;
        }
        let kind = Kind::parse(&w[2].1);
        if kind.is_none() && !layer && !terrace {
            self.diags.push(
                err(w[2].0, "E0204", format!("unknown kind \"{}\"", w[2].1)).with_hint(
                    "kinds: wall, slab, column, beam, opening, door, window, space, stair, railing, ramp, piece, parking, duct, pipe, tray, layer, terrace, hedge, fence, bed, light, tree",
                ),
            );
            return;
        }
        let measures = match (kind, site) {
            (Some(k), _) => Measure::of(k),
            (_, Some(x)) => Ground::measures(x),
            _ => &[Measure::Area, Measure::Volume, Measure::Length][..],
        };
        let mut m = Map {
            code: w[1].1.clone(),
            down,
            kind,
            face: None,
            site,
            type_pat: None,
            level_pat: None,
            material_pat: None,
            measure: Measure::Count,
            file: file.to_string(),
            line: ln,
        };
        let mut measure = None;
        let mut i = 3 + usize::from(terrace);
        while i < w.len() {
            let (c, key) = (w[i].0, w[i].1.as_str());
            let Some((vc, val)) = w.get(i + 1).map(|x| (x.0, x.1.clone())) else {
                self.diags
                    .push(err(eol, "E0201", format!("{key} needs a value")).with_hint(hint));
                return;
            };
            match key {
                "type" if !terrace => m.type_pat = Some(val),
                "on" if layer => match Face::ALL.iter().find(|f| f.name() == val) {
                    Some(f) => m.face = Some(*f),
                    None => {
                        let names: Vec<_> = Face::ALL.iter().map(|f| f.name()).collect();
                        self.diags.push(
                            err(vc, "E0201", format!("a layer is not on \"{val}\""))
                                .with_hint(format!("on: {}", names.join(", "))),
                        );
                        return;
                    }
                },
                "level" if !terrace => m.level_pat = Some(val),
                "material" => m.material_pat = Some(val),
                "measure" => match Measure::parse(&val) {
                    Some(x) if measures.contains(&x) => measure = Some(x),
                    _ => {
                        let names: Vec<_> = measures.iter().map(|x| x.name()).collect();
                        self.diags.push(
                            err(vc, "E0205", format!("{} has no measure \"{val}\"", w[2].1))
                                .with_hint(format!("measures: {}", names.join(", "))),
                        );
                        return;
                    }
                },
                _ => {
                    self.diags.push(
                        err(c, "E0201", format!("unknown map clause \"{key}\"")).with_hint(match (
                            layer, terrace,
                        ) {
                            (true, _) => "clauses: on, type, level, material, measure",
                            (_, true) => "clauses: material, measure",
                            _ => "clauses: type, level, material, measure",
                        }),
                    );
                    return;
                }
            }
            i += 2;
        }
        let Some(measure) = measure else {
            self.diags
                .push(err(eol, "E0201", "map needs a measure".into()).with_hint(hint));
            return;
        };
        m.measure = measure;
        self.book.maps.push(m);
    }
}

/// Parses the price book at `entry` and its imports. Checks needing the whole book (item
/// references, units) run here too.
pub fn parse(entry: &str, loader: &dyn Loader) -> (Book, Vec<Diagnostic>) {
    let mut p = Parser {
        loader,
        book: Book {
            file: entry.to_string(),
            ..Book::default()
        },
        diags: Vec::new(),
        seen: BTreeSet::new(),
        codes: BTreeSet::new(),
    };
    p.file(entry, None);
    let (mut book, mut diags) = (p.book, p.diags);
    let priced = book.items.is_empty() && book.energy.is_empty()
        || book.items.iter().any(|i| i.price.is_some());
    if priced && book.currency.is_empty() && !diags.iter().any(|d| d.code == "E0208") {
        diags.push(
            Diagnostic::error(entry, 1, 1, "E0207", "price book has no currency")
                .with_hint("add a first line: currency TRY"),
        );
    }
    let mut keep = Vec::new();
    for m in std::mem::take(&mut book.maps) {
        match book.item(&m.code) {
            None => diags.push(
                Diagnostic::error(
                    &m.file,
                    m.line,
                    5,
                    "E0203",
                    format!("unknown item {}", m.code),
                )
                .with_hint("define it with an item line"),
            ),
            Some(it) if it.unit != m.measure.unit() => diags.push(
                Diagnostic::error(
                    &m.file,
                    m.line,
                    5,
                    "E0206",
                    format!(
                        "item {} is priced per {}, measure {} is in {}",
                        m.code,
                        it.unit,
                        m.measure.name(),
                        m.measure.unit()
                    ),
                )
                .with_hint("use a measure in the item's unit"),
            ),
            Some(_) => keep.push(m),
        }
    }
    book.maps = keep;
    (book, diags)
}
