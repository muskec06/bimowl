// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl changes`: what an issue of a building has that the one before had not.

use crate::compare;
use crate::load;
use bimowl_changes::{Changes, LevelChange, Note, Quantity, State, changes, far};
use bimowl_core::model::{Kind, Mm, Project};
use bimowl_core::resolve::thousands;
use bimowl_cost::{Cost, decimal, milli, money};
use bimowl_qto::{Measure, fmt3};
use std::collections::BTreeMap;
use std::process::ExitCode;

/// Rows of each part that are listed without `--all`.
const ROWS: usize = 20;

/// Quantity and amount of an item before and after.
struct Item {
    code: String,
    unit: &'static str,
    quantity: (i64, i64),
    amount: (i64, i64),
}

pub fn run(old: &str, new: &str, prices: Option<&str>, all: bool, json: bool) -> ExitCode {
    if load::is_ifc(old) != load::is_ifc(new) {
        println!(
            "bimowl changes: one state is an IFC file, which does not say all a model says\n  hint: build both as IFC, or bimowl compare {new} {old}"
        );
        return ExitCode::from(1);
    }
    let book = match compare::rules(new, prices, None) {
        Ok(r) => r.book,
        Err(d) => {
            d.iter().for_each(|d| eprintln!("{d}"));
            if prices.is_some() {
                return ExitCode::from(1);
            }
            // the book the brief names is not there: the rest can be said
            None
        }
    };
    let mut both = Vec::new();
    for (path, which) in [(old, "old"), (new, "new")] {
        let mut m = load::model(path);
        let Some(p) = m.project.take() else {
            println!("bimowl changes: the {which} state does not resolve");
            return m.fail();
        };
        let g = m.geometry(&p);
        let t = bimowl_qto::takeoff(&p, &g);
        both.push((p, g, t));
    }
    let state = |i: usize| {
        let (p, g, t) = &both[i];
        State { p, g, t }
    };
    let (a, b) = (state(0), state(1));
    let c = changes(a, b);
    let costs = book.as_ref().map(|book| {
        let of = |s: State| {
            let done = bimowl_changes::works::done(s.p, s.g);
            let own = bimowl_cost::with_products(book, s.p, &done);
            bimowl_cost::cost(&own, &done).0
        };
        (of(a), of(b))
    });
    match json {
        true => println!("{}", to_json(a.p, b.p, &c, costs.as_ref())),
        false => print!("{}", to_text(a.p, b.p, &c, costs.as_ref(), all)),
    }
    ExitCode::SUCCESS
}

fn items((a, b): &(Cost, Cost)) -> Vec<Item> {
    let mut out: BTreeMap<&str, Item> = BTreeMap::new();
    for (lines, new) in [(&a.lines, false), (&b.lines, true)] {
        for l in lines {
            let x = out.entry(&l.code).or_insert(Item {
                code: l.code.clone(),
                unit: l.unit,
                quantity: (0, 0),
                amount: (0, 0),
            });
            match new {
                false => {
                    x.quantity.0 += l.quantity;
                    x.amount.0 += l.amount;
                }
                true => {
                    x.quantity.1 += l.quantity;
                    x.amount.1 += l.amount;
                }
            }
        }
    }
    let differs = |x: &Item| x.quantity.0 != x.quantity.1 || x.amount.0 != x.amount.1;
    out.into_values().filter(differs).collect()
}

fn metres(z: Mm) -> String {
    format!("{:+.3}", z / 1000.0)
}

fn level(l: &LevelChange) -> String {
    match (&l.was, &l.now) {
        (Some(a), Some(b)) if a.0 != b.0 => format!("{} is now {}", a.0, b.0),
        (Some(a), Some(b)) => format!("{} {} -> {}", b.0, metres(a.1), metres(b.1)),
        (None, Some(b)) => format!("{} {} new", b.0, metres(b.1)),
        (Some(a), None) => format!("{} {} gone", a.0, metres(a.1)),
        (None, None) => String::new(),
    }
}

fn note(n: &Note, kind: Kind) -> String {
    match n {
        Note::Type(a, b) if kind == Kind::Space => format!("use {a} -> {b}"),
        Note::Type(a, b) => format!("type {a} -> {b}"),
        Note::Defined => "its type is defined anew".into(),
        Note::Moved(d) => {
            let mm = |v: Mm| thousands(v.abs().round() as usize);
            let mut ways = Vec::new();
            // along the axes a direction says more than a distance
            for (v, words) in d
                .iter()
                .zip([["east", "west"], ["north", "south"], ["up", "down"]])
            {
                if v.abs() >= 0.5 {
                    ways.push(format!("{} mm {}", mm(*v), words[usize::from(*v < 0.0)]));
                }
            }
            format!("moved {}", ways.join(", "))
        }
        Note::Size(m) => {
            // length, height and area say why the others differ
            let says = |m: Measure| match m {
                Measure::Length | Measure::Height | Measure::Risers => true,
                Measure::Area => !matches!(kind, Kind::Door | Kind::Window),
                _ => false,
            };
            let enough = m.iter().any(|x| says(x.0));
            let m = m
                .iter()
                .filter(|x| !enough || says(x.0))
                .map(|(m, a, b)| match m.unit() {
                    "pcs" => format!("{} {a:.0} -> {b:.0}", m.name()),
                    u => format!("{} {a:.2} -> {b:.2} {u}", m.name()),
                });
            m.collect::<Vec<_>>().join(", ")
        }
        Note::Shape => "another shape".into(),
        Note::Leaf => "opens the other way".into(),
        Note::Holes(a, b) if a == b => "holes for runs elsewhere".into(),
        Note::Holes(a, b) => format!("holes for runs {a} -> {b}"),
        Note::Balcony(true) => "a balcony now".into(),
        Note::Balcony(false) => "no balcony any more".into(),
    }
}

/// Rows of a part, and how many more there are.
fn some(out: &mut String, rows: &[String], all: bool) {
    let n = if all { rows.len() } else { ROWS };
    for r in rows.iter().take(n) {
        *out += &format!("  {r}\n");
    }
    if rows.len() > n {
        *out += &format!("  … and {} more: --all\n", rows.len() - n);
    }
}

fn to_text(
    a: &Project,
    b: &Project,
    c: &Changes,
    costs: Option<&(Cost, Cost)>,
    all: bool,
) -> String {
    let of = |f: &dyn Fn(&&bimowl_changes::Change) -> bool| c.elements.iter().filter(f).count();
    let (new, gone) = (of(&|x| x.was.is_none()), of(&|x| x.now.is_none()));
    let changed = of(&|x| !x.notes.is_empty());
    let renamed = of(&|x| x.renamed.is_some());
    let mut out = format!(
        "{}: {new} new, {gone} gone, {changed} changed, {renamed} renamed, {} the same\n",
        b.name, c.same
    );
    if c.is_empty() && costs.is_none_or(|x| items(x).is_empty()) {
        return out + "nothing one would see or count is different\n";
    }
    if !c.levels.is_empty() {
        out += "levels\n";
        some(
            &mut out,
            &c.levels.iter().map(level).collect::<Vec<_>>(),
            all,
        );
    }
    if !c.axes.is_empty() {
        out += "axes\n";
        let mm = |v: Mm| format!("{v:.0}");
        let rows = c.axes.iter().map(|(n, x, y)| match (x, y) {
            (Some(x), Some(y)) => format!("{n} at {} -> {}", mm(*x), mm(*y)),
            (None, Some(y)) => format!("{n} at {} new", mm(*y)),
            (x, _) => format!("{n} at {} gone", mm(x.unwrap_or(0.0))),
        });
        some(&mut out, &rows.collect::<Vec<_>>(), all);
    }
    if !c.defined.is_empty() {
        out += "defined anew\n";
        let rows = c.defined.iter().map(|(what, n)| match n {
            0 => what.clone(),
            1 => format!("{what} (1 element)"),
            n => format!("{what} ({n} elements)"),
        });
        some(&mut out, &rows.collect::<Vec<_>>(), all);
    }
    // the same on many levels is one row
    let mut rows: Vec<([String; 4], bool, Vec<&str>)> = Vec::new();
    let mut at = BTreeMap::new();
    for x in c.elements.iter().filter(|x| !x.by_type()) {
        let is_gone = x.now.is_none();
        let Some(e) = (x.now.map(|i| &b.elements[i])).or(x.was.map(|i| &a.elements[i])) else {
            continue;
        };
        let what = match (x.was, x.now) {
            (None, _) => "new",
            (_, None) => "gone",
            _ if x.notes.is_empty() => "renamed",
            _ => "changed",
        };
        let type_name = match &e.data {
            bimowl_core::model::ElementData::Space(s) => &s.usage,
            _ => e.type_name().unwrap_or(""),
        };
        let mut said: Vec<String> = x.renamed.iter().map(|n| format!("was {n}")).collect();
        said.extend(x.notes.iter().map(|n| note(n, e.kind())));
        let name = format!("{} {}", e.kind().as_str(), e.name);
        let key = [what.into(), name, type_name.to_string(), said.join("; ")];
        let row = *at.entry(key.clone()).or_insert_with(|| {
            rows.push((key, is_gone, Vec::new()));
            rows.len() - 1
        });
        rows[row].2.push(&e.level);
    }
    let order = ["new", "gone", "changed", "renamed"];
    rows.sort_by_key(|r| order.iter().position(|o| *o == r.0[0]));
    if !rows.is_empty() {
        out += "elements\n";
        let lines = rows.iter().map(|([what, name, ty, said], is_gone, on)| {
            let on = if *is_gone { a } else { b }.level_ranges(on);
            let head = format!("{what:<7}  {on} {name} {ty}");
            let head = head.trim_end();
            match said.is_empty() {
                true => head.to_string(),
                false => format!("{head}: {said}"),
            }
        });
        some(&mut out, &lines.collect::<Vec<_>>(), all);
    }
    if !c.quantities.is_empty() || !c.layers.is_empty() {
        out += "quantities\n";
        let layers = c.layers.iter().map(|(what, m)| {
            let m = m.iter();
            let m = m.map(|(m, x, y)| format!("{} {x:.2} -> {y:.2} {}", m.name(), m.unit()));
            format!("{what}: {}", m.collect::<Vec<_>>().join(", "))
        });
        let rows = c.quantities.iter().map(sums).chain(layers);
        some(&mut out, &rows.collect::<Vec<_>>(), all);
    }
    if let Some(both) = costs {
        let rows = items(both).into_iter().map(|x| {
            let more = x.amount.1 - x.amount.0;
            format!(
                "{} {} -> {} {}: {}{}",
                x.code,
                milli(x.quantity.0),
                milli(x.quantity.1),
                x.unit,
                if more > 0 { "+" } else { "" },
                money(more)
            )
        });
        let (x, y) = (both.0.total, both.1.total);
        let sign = if y > x { "+" } else { "" };
        out += &format!(
            "cost {} {} -> {} ({sign}{})\n",
            both.1.currency,
            money(x),
            money(y),
            money(y - x)
        );
        some(&mut out, &rows.collect::<Vec<_>>(), all);
    }
    out
}

fn sums(q: &Quantity) -> String {
    let mut parts = Vec::new();
    if q.elements.0 != q.elements.1 {
        parts.push(format!("elements {} -> {}", q.elements.0, q.elements.1));
    }
    // a count of pieces says that again
    let rest = q.measures.iter().filter(|m| m.0.name() != "count");
    parts.extend(rest.map(|(m, x, y)| match m.unit() {
        "pcs" => format!("{} {x:.0} -> {y:.0}", m.name()),
        u => format!("{} {x:.2} -> {y:.2} {u}", m.name()),
    }));
    let ty = match q.type_name.as_str() {
        "-" => "",
        t => t,
    };
    format!("{} {ty}", q.kind.as_str()).trim_end().to_string() + ": " + &parts.join(", ")
}

fn to_json(a: &Project, b: &Project, c: &Changes, costs: Option<&(Cost, Cost)>) -> String {
    let text = |s: &str| format!("\"{}\"", s.replace('\\', "/").replace('"', "'"));
    let null = || "null".to_string();
    let levels = c.levels.iter().map(|l| {
        let one = |x: &Option<(String, Mm)>| {
            x.as_ref().map_or_else(null, |(n, z)| {
                format!("{{\"name\":{},\"elevation\":{z}}}", text(n))
            })
        };
        format!("{{\"was\":{},\"now\":{}}}", one(&l.was), one(&l.now))
    });
    let axes = c.axes.iter().map(|(n, x, y)| {
        let at = |v: &Option<Mm>| v.map_or_else(null, |v| v.to_string());
        format!("{{\"name\":{},\"at\":[{},{}]}}", text(n), at(x), at(y))
    });
    let defined = c
        .defined
        .iter()
        .map(|(what, n)| format!("{{\"what\":{},\"elements\":{n}}}", text(what)));
    let measured = |all: &[(Measure, f64, f64)]| {
        let all = all
            .iter()
            .map(|(m, x, y)| format!("\"{}\":[{},{}]", m.name(), fmt3(*x), fmt3(*y)));
        all.collect::<Vec<_>>().join(",")
    };
    let elements = c.elements.iter().map(|x| {
        let id = |p: &Project, i: Option<usize>| {
            i.map_or_else(null, |i| text(p.elements[i].id().as_str()))
        };
        let mut s = format!("{{\"was\":{},\"now\":{}", id(a, x.was), id(b, x.now));
        for n in &x.notes {
            s += &match n {
                Note::Type(t, u) => format!(",\"type\":[{},{}]", text(t), text(u)),
                Note::Defined => ",\"type_defined_anew\":true".into(),
                Note::Moved(d) => format!(
                    ",\"moved_mm\":[{:.0},{:.0},{:.0}],\"far_mm\":{:.0}",
                    d[0] + 0.0,
                    d[1] + 0.0,
                    d[2] + 0.0,
                    far(d)
                ),
                Note::Size(m) => format!(",\"measures\":{{{}}}", measured(m)),
                Note::Shape => ",\"another_shape\":true".into(),
                Note::Leaf => ",\"opens_to_the_other_side\":true".into(),
                Note::Holes(a, b) => format!(",\"holes_for_runs\":[{a},{b}]"),
                Note::Balcony(x) => format!(",\"balcony\":[{},{x}]", !x),
            };
        }
        s + "}"
    });
    let quantities = c.quantities.iter().map(|q| {
        format!(
            "{{\"kind\":\"{}\",\"type\":{},\"elements\":[{},{}],\"measures\":{{{}}}}}",
            q.kind.as_str(),
            text(&q.type_name),
            q.elements.0,
            q.elements.1,
            measured(&q.measures)
        )
    });
    let cost = costs.map_or_else(null, |both| {
        let rows = items(both).into_iter().map(|x| {
            format!(
                "{{\"code\":{},\"unit\":\"{}\",\"quantity\":[{},{}],\"amount\":[{},{}]}}",
                text(&x.code),
                x.unit,
                milli(x.quantity.0),
                milli(x.quantity.1),
                decimal(x.amount.0),
                decimal(x.amount.1)
            )
        });
        format!(
            "{{\"currency\":{},\"total\":[{},{}],\"items\":[{}]}}",
            text(&both.1.currency),
            decimal(both.0.total),
            decimal(both.1.total),
            rows.collect::<Vec<_>>().join(",")
        )
    });
    let list = |x: Vec<String>| x.join(",\n");
    format!(
        "{{\"building\":{},\"same\":{},\"levels\":[{}],\"axes\":[{}],\"defined\":[{}],\"elements\":[\n{}\n],\"quantities\":[\n{}\n],\"cost\":{cost}}}",
        text(&b.name),
        c.same,
        list(levels.collect()),
        list(axes.collect()),
        list(defined.collect()),
        list(elements.collect()),
        list(quantities.collect())
    )
}
