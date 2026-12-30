// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl works`: what is taken down and what is built in a building that stands.

use crate::{compare, load};
use bimowl_changes::electric::Electric;
use bimowl_changes::works;
use bimowl_core::model::{ElementData, ElementId, Kind, Project};
use bimowl_core::resolve::count;
use bimowl_cost::{Cost, decimal, milli, money};
use bimowl_power::Sort;
use bimowl_qto::{Takeoff, describe, fmt3};
use std::collections::BTreeMap;
use std::process::ExitCode;

/// Rows of the elements of each part that are listed without `--all`.
const ROWS: usize = 20;
/// So many things without a price are named.
const BARE: usize = 8;

/// The takeoff with only one of the two parts.
fn half(t: &Takeoff, down: bool) -> Takeoff {
    let rows = t.rows.iter().filter(|r| r.down == down).cloned();
    let rows = rows.map(|r| bimowl_qto::Row { within: None, ..r });
    Takeoff {
        rows: rows.collect(),
        layers: (t.layers.iter())
            .filter(|(_, r)| r.down == down)
            .cloned()
            .collect(),
        site: t.site.iter().filter(|x| x.down == down).cloned().collect(),
    }
}

/// Doors and windows that come down: their level, their wall and what they are.
type Gone = Vec<(String, String, String)>;

fn gone(p: &Project, share: &[f64]) -> Gone {
    let all = p.elements.iter().zip(share).filter(|x| *x.1 == 1.0);
    all.filter_map(|(e, _)| {
        let wall = match &e.data {
            ElementData::Door(d) => &d.wall,
            ElementData::Window(w) => &w.wall,
            _ => return None,
        };
        let what = format!("{} {}", e.kind(), e.name);
        Some((e.level.clone(), wall.clone(), what))
    })
    .collect()
}

/// Elements of a state that go or are new, by type; the same on many levels in one row. A part of a
/// wall that is new says which doors were there.
fn listed(p: &Project, share: &[f64], gone: &Gone) -> Vec<String> {
    let mut rows: Vec<(String, Vec<&str>)> = Vec::new();
    let mut at = BTreeMap::new();
    for (e, v) in p.elements.iter().zip(share).filter(|x| *x.1 > 0.0) {
        let ty = match &e.data {
            ElementData::Space(s) => &s.usage,
            _ => e.type_name().unwrap_or(""),
        };
        let part = match *v < 1.0 {
            true => {
                let was = gone.iter().filter(|x| x.0 == e.level && x.1 == e.name);
                let was: Vec<&str> = was.map(|x| x.2.as_str()).collect();
                let was = match was.is_empty() {
                    true => String::new(),
                    false => format!(", where {} was", was.join(" and ")),
                };
                format!(" ({:.0} % of it{was})", (v * 100.0).clamp(1.0, 99.0))
            }
            false => String::new(),
        };
        let what = format!("{} {} {ty}", e.kind(), e.name);
        let key = format!("{}{part}", what.trim_end());
        let i = *at.entry(key.clone()).or_insert_with(|| {
            rows.push((key, Vec::new()));
            rows.len() - 1
        });
        rows[i].1.push(&e.level);
    }
    let rows = rows.into_iter();
    rows.map(|(what, on)| format!("{} {what}", p.level_ranges(&on)))
        .collect()
}

/// Rooms that stand, with what comes off their floor, walls and ceiling or is new there:
/// `L00 finish house.hall: ceiling board`.
fn anew(p: &Project, share: &[f64], t: &Takeoff) -> Vec<String> {
    let mut out: Vec<(usize, Vec<String>)> = Vec::new();
    let at: BTreeMap<String, usize> = (p.elements.iter().enumerate())
        .filter(|(i, e)| e.kind() == Kind::Space && share[*i] == 0.0)
        .map(|(i, e)| (e.id().to_string(), i))
        .collect();
    for (face, r) in &t.layers {
        let Some(&i) = at.get(&r.id.to_string()) else {
            continue;
        };
        let what = format!("{} {}", face.name(), r.material);
        match out.iter_mut().find(|o| o.0 == i) {
            Some(o) => o.1.push(what),
            None => out.push((i, vec![what])),
        }
    }
    let rows = out.into_iter().map(|(i, what)| {
        let e = &p.elements[i];
        format!("{} finish {}: {}", e.level, e.name, what.join(", "))
    });
    rows.collect()
}

fn words(all: &[String]) -> Vec<&str> {
    all.iter().map(String::as_str).collect()
}

/// A row for each terrace with something to do: `terrace 2: south, east, fill`.
fn terraces(t: &Takeoff) -> Vec<String> {
    let mut out: Vec<(&str, Vec<String>)> = Vec::new();
    for x in &t.site {
        let part = x.name.splitn(3, '.').nth(2).unwrap_or_default();
        let part = match x.name.split('.').next() {
            None | Some("terrace") => part.to_string(),
            Some(sort) => format!("{sort} {part}"),
        };
        match out.iter_mut().find(|o| o.0 == x.number()) {
            Some(o) => o.1.push(part),
            None => out.push((x.number(), vec![part])),
        }
    }
    let rows = out.into_iter();
    rows.map(|(n, parts)| format!("terrace {n}: {}", parts.join(", ")))
        .collect()
}

pub fn run(path: &str, prices: Option<&str>, all: bool, json: bool) -> ExitCode {
    let mut m = load::model(path);
    let Some(p) = m.project.take() else {
        return m.fail();
    };
    let g = m.geometry(&p);
    let (Some(other), Some(w)) = (p.works.as_deref(), works::of(&p, &g)) else {
        println!(
            "bimowl works: the model does not say what stands\n  hint: a line `works` in the main file: what is above it stands, what follows is done to it"
        );
        return ExitCode::from(1);
    };
    let (before, after) = match other {
        bimowl_core::model::Works::Before(x) => (x, &p),
        bimowl_core::model::Works::After(x) => (&p, x),
    };
    let book = match compare::rules(path, prices, None) {
        Ok(r) => r.book,
        Err(d) => {
            d.iter().for_each(|d| eprintln!("{d}"));
            if prices.is_some() {
                return ExitCode::from(1);
            }
            None
        }
    };
    let parts = [true, false].map(|down| half(&w.t, down));
    // things without a price: one line says so after the answer, all of them come with `--all`
    let mut bare: Vec<bimowl_core::diag::Diagnostic> = Vec::new();
    let costs: Option<Vec<Cost>> = book.map(|book| {
        let book = bimowl_cost::with_products(&book, after, &w.t);
        let of = |t: &Takeoff| {
            let (c, d) = bimowl_cost::cost(&book, t);
            // what has no price; maps without an element belong to `cost`
            let mut d: Vec<_> = d.into_iter().filter(|d| d.code == "W0201").collect();
            for d in d.drain(..) {
                match all {
                    true => eprintln!("{d}"),
                    false => bare.push(d),
                }
            }
            c
        };
        parts.iter().map(of).collect()
    });
    let sides = [(before, &w.down, &w.pipes[0]), (after, &w.new, &w.pipes[1])];
    if json {
        let more = (&w.altered[..], &w.power);
        println!("{}", to_json(&sides, &parts, costs.as_deref(), more));
        return ExitCode::SUCCESS;
    }
    // rooms are not built
    let real = |p: &Project, v: &[f64], f: &dyn Fn(f64) -> bool| {
        let all = p.elements.iter().zip(v);
        let all =
            all.filter(|(e, _)| !matches!(e.kind(), Kind::Space | Kind::Opening | Kind::Parking));
        all.filter(|x| f(*x.1)).count()
    };
    println!(
        "{}: {} stand, {} of them cut into, {} come down, {} are new",
        p.name,
        count(real(before, &w.down, &|v| v < 1.0), "element"),
        real(before, &w.down, &|v| v > 0.0 && v < 1.0),
        real(before, &w.down, &|v| v == 1.0),
        real(after, &w.new, &|v| v == 1.0),
    );
    if !w.altered.is_empty() {
        println!("altered");
        for x in &w.altered {
            let (a, b) = (
                before.level_ranges(&words(&x.levels.0)),
                after.level_ranges(&words(&x.levels.1)),
            );
            let what = if x.kind == "lift" { "stops" } else { "levels" };
            println!("  {} {}: {what} {a} -> {b}", x.kind, x.name);
        }
    }
    for (i, title) in ["down", "new"].into_iter().enumerate() {
        println!("{title}");
        let (p, v, _) = sides[i];
        let was = match title {
            "new" => gone(before, &w.down),
            _ => Gone::new(),
        };
        let mut rows = listed(p, v, &was);
        rows.extend(anew(p, v, &parts[i]));
        rows.extend(terraces(&parts[i]));
        let n = if all { rows.len() } else { ROWS };
        rows.iter().take(n).for_each(|r| println!("  {r}"));
        if rows.len() > n {
            println!("  … and {} more: --all", rows.len() - n);
        }
        let sums = parts[i].by_type();
        if !sums.is_empty() || !parts[i].layers.is_empty() {
            println!("  quantities");
        }
        // pipes by what they carry, all sizes together
        let mut pipes: Vec<(String, f64)> = Vec::new();
        for ((kind, ty), t) in &sums {
            let word = ty.split('-').next().unwrap_or("");
            let found = ["heating", "cold", "hot", "waste", "stack"].contains(&word);
            let long = t.q.iter().find(|q| q.0.name() == "length").map(|q| *q.1);
            if let (true, Some(v)) = (kind.to_string() == "pipe" && found, long) {
                match pipes.iter_mut().find(|x| x.0 == word) {
                    Some(x) => x.1 += v,
                    None => pipes.push((word.to_string(), v)),
                }
            }
        }
        for ((kind, ty), t) in sums {
            let ty = if ty == "-" { "" } else { &ty };
            println!(
                "    {}: {}",
                format!("{kind} {ty}").trim_end(),
                describe(&t.q)
            );
        }
        if !pipes.is_empty() {
            let all = pipes.iter().map(|(w, v)| format!("{w} {v:.1} m"));
            println!("    pipes in all: {}", all.collect::<Vec<_>>().join(", "));
        }
        for ((material, face), t, _) in parts[i].by_layer() {
            println!("    {material} on {}: {}", face.name(), describe(&t.q));
        }
        for x in &parts[i].site {
            let q = describe(x.q.iter().map(|(m, v)| (m, v)));
            println!("    {}: {q}", x.name);
        }
        if let Some(c) = costs.as_ref().map(|c| &c[i]) {
            println!("  cost {} {}", c.currency, money(c.total));
            for l in &c.lines {
                let (q, a) = (milli(l.quantity), money(l.amount));
                println!("    {} {q} {}: {a}", l.code, l.unit);
            }
        }
    }
    electric(&w.power);
    if let Some(c) = &costs {
        if !w.power.new.is_empty() {
            println!("not in the cost: lamps, switches and cables for the electrician");
        }
        let total = c[0].total + c[1].total;
        println!("cost of the works {} {}", c[0].currency, money(total));
        if !bare.is_empty() {
            let named = |d: &bimowl_core::diag::Diagnostic| {
                d.message.trim_start_matches("no price for ").to_string()
            };
            let first: Vec<String> = bare.iter().take(BARE).map(named).collect();
            let more = if bare.len() > BARE { ", …" } else { "" };
            println!(
                "without a price: {}: {}{more}\n  hint: --all has a line for each",
                count(bare.len(), "thing"),
                first.join(", ")
            );
        }
    }
    ExitCode::SUCCESS
}

/// `3 sockets`
fn things(n: u32, sort: &str) -> String {
    match sort {
        "power" => count(n as usize, "fixed connection"),
        "switch" if n > 1 => format!("{n} switches"),
        w => count(n as usize, w),
    }
}

/// What the works ask of the electrician, circuit by circuit.
fn electric(w: &Electric) {
    if w.new.is_empty() && w.gone.is_empty() {
        return;
    }
    println!("for the electrician");
    if !w.gone.is_empty() {
        let gone = w.gone.iter().map(|(sort, n)| things(*n, sort));
        println!("  gone: {}", gone.collect::<Vec<_>>().join(", "));
    }
    for f in w.new.iter().take(ROWS) {
        let sort = match f.sort {
            Sort::Lights => "light",
            Sort::Sockets => "socket",
            Sort::Own => "machine",
        };
        let mut what = Vec::new();
        if f.count > 0 {
            what.push(things(f.count, sort));
        }
        if f.switches > 0 {
            what.push(things(f.switches, "switch"));
        }
        if what.is_empty() {
            what.push("cable to a new board".to_string());
        }
        let cable = match f.cable > 0.0 {
            true => format!("; {:.0} m of cable", (f.cable / 1000.0).max(1.0)),
            false => String::new(),
        };
        println!(
            "  {} {}{}: {} in {}{cable}",
            f.board,
            f.circuit,
            if f.whole { ", a new circuit" } else { "" },
            what.join(", "),
            f.rooms.join(", ")
        );
    }
    if w.new.len() > ROWS {
        println!("  … and {} more circuits: --json", w.new.len() - ROWS);
    }
    if w.new.iter().all(|f| f.cable == 0.0) && !w.new.is_empty() {
        println!(
            "  no board is written: metres of cable begin at one (`furnish hall: fuseboard on <side>`)"
        );
    }
}

fn electric_json(w: &Electric) -> String {
    let names = |v: &[String]| {
        let all: Vec<String> = v.iter().map(|r| format!("\"{r}\"")).collect();
        all.join(",")
    };
    let new = w.new.iter().map(|f| {
        format!(
            "{{\"board\":\"{}\",\"circuit\":\"{}\",\"sort\":\"{}\",\"count\":{},\"switches\":{},\"rooms\":[{}],\"cable\":{:.0},\"whole\":{}}}",
            f.board,
            f.circuit,
            f.sort.word(),
            f.count,
            f.switches,
            names(&f.rooms),
            f.cable,
            f.whole
        )
    });
    let gone = w.gone.iter().map(|(s, n)| format!("\"{s}\":{n}"));
    format!(
        "{{\"new\":[{}],\"gone\":{{{}}}}}",
        new.collect::<Vec<_>>().join(","),
        gone.collect::<Vec<_>>().join(",")
    )
}

/// A state of the model with how much of its elements and found pipes goes or is new.
type Side<'a> = (&'a Project, &'a Vec<f64>, &'a Vec<(ElementId, f64)>);

fn to_json(
    sides: &[Side; 2],
    parts: &[Takeoff],
    costs: Option<&[Cost]>,
    (altered, power): (&[works::Altered], &Electric),
) -> String {
    let mut out = Vec::new();
    if !power.new.is_empty() || !power.gone.is_empty() {
        out.push(format!("\"electric\":{}", electric_json(power)));
    }
    if !altered.is_empty() {
        let list = |v: &[String]| format!("[\"{}\"]", v.join("\",\""));
        let all = altered.iter().map(|x| {
            let (kind, name, (a, b)) = (x.kind, &x.name, &x.levels);
            let (a, b) = (list(a), list(b));
            format!("{{\"kind\":\"{kind}\",\"name\":\"{name}\",\"levels\":[{a},{b}]}}")
        });
        out.push(format!(
            "\"altered\":[{}]",
            all.collect::<Vec<_>>().join(",\n")
        ));
    }
    for (i, name) in ["down", "new"].into_iter().enumerate() {
        let (p, v, pipes) = sides[i];
        let all = p.elements.iter().map(|e| e.id()).zip(v.iter().copied());
        let all = all.chain(pipes.iter().cloned()).filter(|x| x.1 > 0.0);
        let all = all.map(|(id, v)| format!("{{\"id\":\"{id}\",\"share\":{}}}", fmt3(v)));
        let sums = parts[i].by_type().into_iter().map(|((k, ty), t)| {
            let q = t.q.iter();
            let q = q.map(|(m, v)| format!("\"{}\":{}", m.name(), fmt3(*v)));
            let q = q.collect::<Vec<_>>().join(",");
            format!("{{\"kind\":\"{k}\",\"type\":\"{ty}\",\"q\":{{{q}}}}}")
        });
        let site = match parts[i].site.is_empty() {
            true => String::new(),
            false => format!("\"site\":[{}],\n", crate::site_json(&parts[i].site)),
        };
        let cost = costs.map_or("null".into(), |c| {
            let lines = c[i].lines.iter().map(|l| {
                format!(
                    "{{\"code\":\"{}\",\"unit\":\"{}\",\"quantity\":{},\"amount\":{}}}",
                    l.code,
                    l.unit,
                    milli(l.quantity),
                    decimal(l.amount)
                )
            });
            let lines = lines.collect::<Vec<_>>().join(",");
            format!(
                "{{\"currency\":\"{}\",\"total\":{},\"lines\":[{lines}]}}",
                c[i].currency,
                decimal(c[i].total)
            )
        });
        out.push(format!(
            "\"{name}\":{{\"elements\":[{}],\n\"quantities\":[{}],\n{site}\"cost\":{cost}}}",
            all.collect::<Vec<_>>().join(",\n"),
            sums.collect::<Vec<_>>().join(",\n")
        ));
    }
    format!("{{{}}}", out.join(",\n"))
}
