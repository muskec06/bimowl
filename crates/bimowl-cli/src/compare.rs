// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl compare`: variants of a building side by side.

use crate::load::{self, entry};
use bimowl_brief::Brief;
use bimowl_brief::eval::{evaluate, grouped};
use bimowl_core::diag::{Diagnostic, Severity};
use bimowl_core::resolve::{FsLoader, join};
use bimowl_cost::Book;
use bimowl_qto::summary::{Summary, summary};
use std::process::ExitCode;

/// One variant. `None`: not known for it.
struct Column {
    name: String,
    s: Summary,
    /// Levels that are still massing or empty.
    open: String,
    /// Total in minor units.
    cost: Option<i64>,
    /// kg of CO2 of what is built, in hundredths, where the book has values.
    carbon: Option<i64>,
    /// kWh that heating takes in a year, where the model says how cold the months are.
    heat: Option<f64>,
    /// How many, their net and gross area.
    homes: Option<(usize, f64, f64)>,
    /// What they are offered for, in minor units.
    sale: Option<i64>,
    brief: Option<Judged>,
    clashes: Option<usize>,
}

struct Judged {
    passed: usize,
    later: usize,
    /// Requirement and what the model has instead.
    failed: Vec<(String, String)>,
}

/// What every column is measured with.
pub struct Rules {
    pub book: Option<Book>,
    brief: Option<(String, Brief)>,
}

/// Failed requirements listed per variant.
const FAILED: usize = 5;

fn column(name: &str, path: &str, m: load::Model, rules: &Rules) -> Option<Column> {
    let mut m = m;
    let p = m.project.take()?;
    let g = m.geometry(&p);
    let t = bimowl_qto::takeoff(&p, &g);
    let foreign = load::is_ifc(path);
    let brief = rules.brief.as_ref().filter(|_| !foreign).map(|(file, b)| {
        let structure = || bimowl_structure::warnings(&p, &g, &m.origins).len();
        let total = crate::brief_total(b, file, &p, &t).0.map(|c| c.0);
        let gross = || summary(&p, &g, &t).gross;
        let flats = || crate::homes::sized(&p, &g);
        let out = evaluate(
            b,
            &p,
            &t,
            total,
            &bimowl_brief::eval::Ask {
                structure: &structure,
                gross: &gross,
                homes: &flats,
                plot: &|| bimowl_areas::ratio::plot(&p, &g),
                carbon: &|| crate::brief_carbon(b, file, &p, &g).map(|c| c.0),
            },
        );
        let bad = |o: &&bimowl_brief::eval::Outcome| !o.pass && !o.later;
        let all = b.reqs.iter().zip(&out);
        Judged {
            passed: out.iter().filter(|o| o.pass).count(),
            later: out.iter().filter(|o| o.later).count(),
            failed: all
                .filter(|(_, o)| bad(o))
                .map(|(r, o)| (r.to_string(), o.got.clone()))
                .collect(),
        }
    });
    let book = rules.book.as_ref().filter(|_| !foreign);
    let homes = (!foreign).then(|| crate::homes::sized(&p, &g));
    Some(Column {
        name: name.to_string(),
        s: summary(&p, &g, &t),
        open: p.level_ranges(&p.open_levels()),
        cost: book.map(|b| {
            let b = bimowl_cost::with_products(b, &p, &t);
            let done = bimowl_changes::works::done(&p, &g);
            bimowl_cost::cost(&b, &done).0.total
        }),
        carbon: book
            .filter(|b| b.items.iter().any(|i| i.carbon.is_some()))
            .map(|b| {
                let done = bimowl_changes::works::done(&p, &g);
                bimowl_cost::carbon::carbon(b, &done).of.total
            }),
        heat: p.site.months.filter(|_| !foreign).and_then(|_| {
            let e = bimowl_heat::envelope(&p, &g);
            let nets = bimowl_homes::nets(&p, &g, None);
            let net = |i: usize| nets.get(&i).copied().unwrap_or(0.0);
            Some(bimowl_heat::year(&p, &g, &e, net, &[])?.0.needs())
        }),
        homes: homes.map(|v| {
            let sum = |f: fn(&bimowl_homes::Size) -> f64| v.iter().map(|x| f(&x.1)).sum::<f64>();
            (v.len(), sum(|s| s.net), sum(|s| s.gross))
        }),
        sale: book
            .and_then(|b| crate::homes::offered(&p, &g, b))
            .map(|x| x.1.total),
        brief,
        clashes: (!foreign).then(|| bimowl_lint::clashes(&p, &g).len()),
    })
}

/// Reads the brief and the price book. `Err`: what is wrong with them.
pub fn rules(
    path: &str,
    prices: Option<&str>,
    brief: Option<&str>,
) -> Result<Rules, Vec<Diagnostic>> {
    let bad = |d: &[Diagnostic]| d.iter().any(|d| d.severity == Severity::Error);
    let file = brief.map_or_else(|| join(&entry(path), "brief.req"), str::to_string);
    let brief = match std::fs::read_to_string(&file) {
        Ok(src) => {
            let (b, d) = bimowl_brief::parse(&file, &src);
            if bad(&d) {
                return Err(d);
            }
            Some((file, b))
        }
        Err(e) if brief.is_some() => {
            let why = format!("cannot read file: {e}");
            return Err(vec![Diagnostic::error(&file, 1, 1, "E0115", why)]);
        }
        Err(_) => None,
    };
    let named = brief
        .as_ref()
        .and_then(|(f, b)| b.prices.as_ref().map(|(rel, _)| join(f, rel)));
    let book = match prices.map(str::to_string).or(named) {
        Some(file) => {
            let (book, d) = bimowl_cost::parse(&file, &FsLoader);
            if bad(&d) {
                return Err(d);
            }
            Some(book)
        }
        None => None,
    };
    Ok(Rules { book, brief })
}

/// Short names for the files of a comparison: the directory or file name.
fn short(path: &str) -> String {
    let p = std::path::Path::new(path);
    let name = match p.file_name().and_then(|f| f.to_str()) {
        Some("main.bimowl") => p.parent().and_then(|d| d.file_name()?.to_str()),
        other => other,
    };
    name.unwrap_or(path).to_string()
}

/// What `--swap W30=W30T,S20=S22` asks for. `Err`: what is wrong with it, for a model with these types.
fn swaps(asked: &str, t: &bimowl_core::model::Types) -> Result<Vec<(String, String)>, String> {
    let kinds = |n: &str| {
        let has = [
            ("wall", t.wall.contains_key(n)),
            ("slab", t.slab.contains_key(n)),
            ("column", t.column.contains_key(n)),
            ("beam", t.beam.contains_key(n)),
            ("door", t.door.contains_key(n)),
            ("window", t.window.contains_key(n)),
            ("railing", t.railing.contains_key(n)),
            ("footing", t.footing.contains_key(n)),
            ("lift", t.lift.contains_key(n)),
        ];
        has.into_iter()
            .filter(|x| x.1)
            .map(|x| x.0)
            .collect::<Vec<_>>()
    };
    let one = |pair: &str| {
        let Some((a, b)) = pair.split_once('=').map(|(a, b)| (a.trim(), b.trim())) else {
            return Err(format!("--swap needs <type>=<type>, found \"{pair}\""));
        };
        let (of, to) = (kinds(a), kinds(b));
        for (name, k) in [(a, &of), (b, &to)] {
            if k.is_empty() {
                return Err(format!(
                    "no type {name} of a wall, slab, column, beam, door, window, railing, footing or lift"
                ));
            }
        }
        match of.iter().find(|k| !to.contains(k)) {
            Some(k) => Err(format!("{a} is a {k}, {b} a {}", to.join(", "))),
            None => Ok((a.to_string(), b.to_string())),
        }
    };
    asked.split(',').map(one).collect()
}

/// How many lines of the files name the types to go, and the first of them.
fn lines(files: &[(String, usize)], words: &[(String, String)]) -> (usize, Option<String>) {
    let (mut n, mut first) = (0, None);
    for (file, _) in files {
        let text = std::fs::read_to_string(file).unwrap_or_default();
        for (i, l) in text.lines().enumerate() {
            if bimowl_core::resolve::swap(l, words).1 {
                n += 1;
                first.get_or_insert_with(|| format!("{file}:{}", i + 1));
            }
        }
    }
    (n, first)
}

/// `models[0]` against its options, against itself with other types, or against the other models.
pub fn run(
    models: &[&str],
    (options, swap): (Option<&str>, &[&str]),
    prices: Option<&str>,
    brief: Option<&str>,
    json: bool,
) -> ExitCode {
    let path = models[0];
    let given = load::given();
    let base = match load::is_ifc(path) {
        true => load::ifc(path),
        false => load::variant(path, &given),
    };
    let names: Vec<String> = match options {
        Some(list) => list.split(',').map(|o| o.trim().to_string()).collect(),
        None if models.len() > 1 || !swap.is_empty() => Vec::new(),
        None => base.options.clone(),
    };
    if base.project.is_none() {
        return base.fail();
    }
    if names.is_empty() && models.len() == 1 && swap.is_empty() {
        println!(
            "bimowl compare: {path} has no options\n  hint: add `option <name>` with indented let and level lines, name a second model, or --swap W30=W30T: one type for another"
        );
        return ExitCode::from(1);
    }
    let rules = match rules(path, prices, brief) {
        Ok(r) => r,
        Err(d) => {
            d.iter().for_each(|d| println!("{d}"));
            return ExitCode::from(1);
        }
    };
    let building = base.project.as_ref().map_or("", |p| &p.name).to_string();
    let first = match (&given.option, models.len()) {
        (Some(o), _) => o.clone(),
        (None, 1) => "base".to_string(),
        _ => short(path),
    };
    let known = base.diags.clone();
    let mut other: Vec<(String, Vec<(String, String)>)> = Vec::new();
    for s in swap {
        match base.project.as_ref().map(|p| swaps(s, &p.types)) {
            Some(Ok(words)) => other.push((s.to_string(), words)),
            Some(Err(why)) => {
                println!(
                    "bimowl compare: {why}\n  hint: both are `type` lines of the model: --swap W30=W30T; several at once: --swap W30=W30T,S20=S22"
                );
                return ExitCode::from(1);
            }
            None => {}
        }
    }
    let files = base.files.clone();
    let mut todo = vec![(first, path, base)];
    for o in &names {
        let mut v = given.clone();
        v.option = Some(o.clone());
        todo.push((o.clone(), path, load::variant(path, &v)));
    }
    for (name, words) in &other {
        todo.push((name.clone(), path, load::swapped(path, &given, words)));
    }
    for other in &models[1..] {
        let m = match load::is_ifc(other) {
            true => load::ifc(other),
            // parameter values and options belong to the first model
            false => load::variant(other, &Default::default()),
        };
        todo.push((short(other), other, m));
    }
    for (name, _, m) in &todo[1..] {
        let new: Vec<&Diagnostic> = m.diags.iter().filter(|d| !known.contains(d)).collect();
        for d in &new {
            if json && m.project.is_some() {
                eprintln!("{d}");
            } else {
                println!("{d}");
            }
        }
        if m.project.is_none() {
            println!("bimowl compare: {name} does not resolve");
            return ExitCode::from(1);
        }
    }
    let columns: Vec<Column> = std::thread::scope(|s| {
        let rules = &rules;
        let work: Vec<_> = todo
            .into_iter()
            .map(|(name, path, m)| s.spawn(move || column(&name, path, m, rules)))
            .collect();
        work.into_iter()
            .filter_map(|w| w.join().ok().flatten())
            .collect()
    });
    let currency = rules.book.as_ref().map_or("", |b| &b.currency);
    if json {
        println!("{}", to_json(&building, currency, &columns));
    } else {
        print!("{}", to_text(&building, currency, &columns));
        for (name, words) in &other {
            let (n, first) = lines(&files, words);
            let many = if n == 1 { "" } else { "s" };
            println!(
                "{name}: nothing is written; to take it change the word in {n} line{many}, the first {}",
                first.unwrap_or_default()
            );
        }
    }
    ExitCode::SUCCESS
}

/// `(+11.1 %)` after a value that differs from the first column.
fn percent(v: f64, base: f64) -> String {
    let d = (v / base - 1.0) * 100.0;
    match base > 0.0 && d.abs() >= 0.05 {
        true => format!(" ({d:+.1} %)"),
        false => String::new(),
    }
}

fn to_text(building: &str, currency: &str, columns: &[Column]) -> String {
    let base = &columns[0];
    let whole = |v: f64| grouped(v.round());
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row = |title: &str, cell: &dyn Fn(&Column) -> String| {
        let mut r = vec![title.to_string()];
        r.extend(columns.iter().map(cell));
        rows.push(r);
    };
    let step = |v: usize, b: usize| match v as i64 - b as i64 {
        0 => v.to_string(),
        d => format!("{v} ({d:+})"),
    };
    row("", &|c| c.name.clone());
    row("levels", &|c| step(c.s.levels, base.s.levels));
    type Of = fn(&Summary) -> f64;
    let measures: [(&str, Of); 5] = [
        ("gross m2", |s| s.gross),
        ("net m2", |s| s.net),
        ("balcony m2", |s| s.balcony),
        ("facade m2", |s| s.facade),
        ("concrete m3", |s| s.concrete),
    ];
    for (title, of) in measures {
        if title == "balcony m2" && columns.iter().all(|c| c.s.balcony == 0.0) {
            continue;
        }
        row(title, &|c| match of(&c.s) {
            0.0 => "-".into(),
            v => whole(v) + &percent(v, of(&base.s)),
        });
    }
    if columns.iter().any(|c| c.cost.is_some()) {
        row(
            &format!("cost {currency}"),
            &|c| match (c.cost, base.cost) {
                (Some(v), b) => {
                    let v = v as f64;
                    whole(v / 100.0) + &b.map_or(String::new(), |b| percent(v, b as f64))
                }
                _ => "-".into(),
            },
        );
    }
    if columns.iter().any(|c| c.carbon.is_some()) {
        row("CO2 kg, built", &|c| match c.carbon {
            Some(v) => {
                let of = base
                    .carbon
                    .map_or(String::new(), |b| percent(v as f64, b as f64));
                whole(v as f64 / 100.0) + &of
            }
            None => "-".into(),
        });
    }
    if columns.iter().any(|c| c.heat.is_some()) {
        row("heating kWh/year", &|c| match c.heat {
            Some(v) => whole(v) + &base.heat.map_or(String::new(), |b| percent(v, b)),
            None => "-".into(),
        });
    }
    if columns.iter().any(|c| c.homes.is_some_and(|h| h.0 > 0)) {
        row("homes", &|c| match (c.homes, base.homes) {
            (Some(h), Some(b)) => step(h.0, b.0),
            (Some(h), None) => h.0.to_string(),
            _ => "-".into(),
        });
        row("homes net %", &|c| match c.homes {
            Some((_, net, gross)) if gross > 0.0 => format!("{:.1}", net / gross * 100.0),
            _ => "-".into(),
        });
    }
    if columns.iter().any(|c| c.sale.is_some()) {
        row(&format!("homes {currency}"), &|c| match c.sale {
            Some(v) => {
                let v = v as f64;
                let of = base.sale.map_or(String::new(), |b| percent(v, b as f64));
                whole(v / 100.0) + &of
            }
            None => "-".into(),
        });
    }
    if columns.iter().any(|c| c.brief.is_some()) {
        row("brief", &|c| match &c.brief {
            Some(j) => {
                let all = j.passed + j.failed.len() + j.later;
                let later = match j.later {
                    0 => String::new(),
                    n => format!(" ({n} later)"),
                };
                format!("{}/{all}{later}", j.passed)
            }
            None => "-".into(),
        });
    }
    row("clashes", &|c| {
        c.clashes.map_or("-".into(), |n| n.to_string())
    });
    let width = |i: usize| rows.iter().map(|r| r[i].len()).max().unwrap_or(0);
    let widths: Vec<usize> = (0..=columns.len()).map(width).collect();
    let mut out = format!("{building}: {} variants\n", columns.len());
    for r in &rows {
        let mut line = format!("{:w$}", r[0], w = widths[0]);
        for (c, w) in r.iter().zip(&widths).skip(1) {
            line += &format!("  {c:>w$}");
        }
        out += line.trim_end();
        out.push('\n');
    }
    for c in columns {
        if !c.open.is_empty() {
            out += &format!(
                "{}: {} not laid out yet, so areas are massing and cost is partial\n",
                c.name, c.open
            );
        }
        let failed = c.brief.as_ref().map_or(&[][..], |j| &j.failed);
        for (r, got) in failed.iter().take(FAILED) {
            out += &format!("{} fails: {r} (now {got})\n", c.name);
        }
        if failed.len() > FAILED {
            out += &format!("{}: {} more fail\n", c.name, failed.len() - FAILED);
        }
    }
    out
}

fn to_json(building: &str, currency: &str, columns: &[Column]) -> String {
    let text = |s: &str| s.replace('\\', "/").replace('"', "'");
    let null = || "null".to_string();
    let items: Vec<String> = columns
        .iter()
        .map(|c| {
            let brief = c.brief.as_ref().map_or_else(null, |j| {
                let failed = j.failed.iter();
                let failed: Vec<String> = failed
                    .map(|(r, got)| {
                        let (r, got) = (text(r), text(got));
                        format!("{{\"requirement\":\"{r}\",\"got\":\"{got}\"}}")
                    })
                    .collect();
                format!(
                    "{{\"passed\":{},\"later\":{},\"failed\":[{}]}}",
                    j.passed,
                    j.later,
                    failed.join(",")
                )
            });
            format!(
                "{{\"name\":\"{}\",\"levels\":{},\"gross_m2\":{},\"net_m2\":{},\"balcony_m2\":{},\"facade_m2\":{},\"concrete_m3\":{},\"cost\":{},\"carbon_kg\":{},\"heating_kwh\":{},\"homes\":{},\"homes_net_m2\":{},\"homes_gross_m2\":{},\"homes_sum\":{},\"brief\":{brief},\"clashes\":{},\"open\":\"{}\"}}",
                text(&c.name),
                c.s.levels,
                bimowl_qto::fmt3(c.s.gross),
                bimowl_qto::fmt3(c.s.net),
                bimowl_qto::fmt3(c.s.balcony),
                bimowl_qto::fmt3(c.s.facade),
                bimowl_qto::fmt3(c.s.concrete),
                c.cost.map_or_else(null, bimowl_cost::decimal),
                c.carbon.map_or_else(null, bimowl_cost::decimal),
                c.heat.map_or_else(null, |v| format!("{v:.1}")),
                c.homes.map_or_else(null, |h| h.0.to_string()),
                c.homes.map_or_else(null, |h| bimowl_qto::fmt3(h.1)),
                c.homes.map_or_else(null, |h| bimowl_qto::fmt3(h.2)),
                c.sale.map_or_else(null, bimowl_cost::decimal),
                c.clashes.map_or_else(null, |n| n.to_string()),
                c.open
            )
        })
        .collect();
    format!(
        "{{\"building\":\"{}\",\"currency\":\"{currency}\",\"variants\":[\n{}\n]}}",
        text(building),
        items.join(",\n")
    )
}
