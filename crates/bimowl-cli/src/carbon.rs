// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl carbon`: kg of CO2 of what is built, from the values in the user's book.

use crate::load;
use bimowl_cost::{decimal, milli, money};
use std::process::ExitCode;

/// Kinds and items told by name.
const SHOWN: usize = 8;

pub fn carbon(path: &str, prices: &str, as_json: bool) -> ExitCode {
    use bimowl_core::diag::{Severity, summary};
    let (book, diags) = bimowl_cost::parse(prices, &bimowl_core::resolve::FsLoader);
    if diags.iter().any(|d| d.severity == Severity::Error) {
        diags.iter().for_each(|d| println!("{d}"));
        println!("{}", summary(&diags));
        return ExitCode::from(1);
    }
    if book.items.iter().all(|i| i.carbon.is_none()) {
        println!(
            "carbon: no item of {prices} says what it gives off\n  hint: item CONC-WALL \"Concrete walls\" unit m3 price 4000 carbon 250 from \"EPD …\" (kg of CO2 for one unit)"
        );
        return ExitCode::from(1);
    }
    let mut m = load::model(path);
    let Some(p) = m.project.take() else {
        return m.fail();
    };
    let g = m.geometry(&p);
    let t = bimowl_changes::works::done(&p, &g);
    let c = bimowl_cost::carbon::carbon(&book, &t);
    let area = bimowl_qto::summary::summary(&p, &g, &t).gross;
    let of = |code: &str| book.item(code).and_then(|i| i.from.as_deref());
    let each = c.of.total as f64 / 100.0 / area.max(1e-9);
    let bare = (c.of.unpriced.iter()).map(|(k, ty, n)| {
        let ty = if ty == "-" {
            String::new()
        } else {
            format!(" {ty}")
        };
        (format!("{}{ty}", k.as_str()), *n)
    });
    let bare = bare
        .chain((c.of.unpriced_layers.iter()).map(|(m, f, n)| (format!("{m} on {}", f.name()), *n)));
    let bare =
        bare.chain((c.of.unpriced_site.iter()).map(|(x, n)| (format!("terrace {}", x.name()), *n)));
    let bare: Vec<(String, usize)> = bare.collect();
    if as_json {
        let text = |s: &str| s.replace('"', "'");
        let lines = c.of.lines.iter().map(|l| {
            format!(
                "{{\"code\":\"{}\",\"description\":\"{}\",\"unit\":\"{}\",\"quantity\":{},\"each\":{},\"kg\":{}{}}}",
                l.code,
                text(&l.description),
                l.unit,
                milli(l.quantity),
                decimal(l.price),
                decimal(l.amount),
                of(&l.code).map_or(String::new(), |x| format!(",\"from\":\"{}\"", text(x)))
            )
        });
        let silent = c.silent.iter().map(|x| format!("\"{}\"", x.0));
        let bare = bare
            .iter()
            .map(|(x, n)| format!("{{\"what\":\"{}\",\"elements\":{n}}}", text(x)));
        println!(
            "{{\"building\":\"{}\",\"kg\":{},\"m2\":{area:.1},\"lines\":[\n{}\n],\"without\":[{}],\"elements\":[{}]}}",
            text(&p.name),
            decimal(c.of.total),
            lines.collect::<Vec<_>>().join(",\n"),
            silent.collect::<Vec<_>>().join(","),
            bare.collect::<Vec<_>>().join(",")
        );
        return ExitCode::SUCCESS;
    }
    let whole = |v: i64| money((v + v.signum() * 50) / 100 * 100).replace(".00", "");
    println!(
        "{}: what is built{} gives off {} kg of CO2{}, by the values of {} items",
        p.name,
        if p.works.is_some() {
            " by the works"
        } else {
            ""
        },
        whole(c.of.total),
        if area > 0.0 {
            format!(", {each:.0} kg/m2 of {area:.0} m2 gross")
        } else {
            String::new()
        },
        c.of.lines.len()
    );
    let mut lines: Vec<_> = c.of.lines.iter().collect();
    lines.sort_by(|a, b| b.amount.cmp(&a.amount).then_with(|| a.code.cmp(&b.code)));
    let w = lines.iter().map(|l| l.code.len()).max().unwrap_or(0);
    for l in lines {
        println!(
            "{:w$}  {:>12} kg {:>3.0} %  {:>12} {:<3} x {:>9}  {}{}",
            l.code,
            whole(l.amount),
            100.0 * l.amount as f64 / (c.of.total as f64).abs().max(1.0),
            milli(l.quantity),
            l.unit,
            money(l.price),
            l.description,
            of(&l.code).map_or(String::new(), |x| format!(" [{x}]"))
        );
    }
    let tell = |what: &str, all: Vec<String>, hint: &str| {
        if all.is_empty() {
            return;
        }
        let more = match all.len().saturating_sub(SHOWN) {
            0 => String::new(),
            n => format!(" and {n} more"),
        };
        let first: Vec<&str> = all.iter().take(SHOWN).map(String::as_str).collect();
        println!("{what}: {}{more}\n  hint: {hint}", first.join(", "));
    };
    tell(
        "not in it, items without a value",
        c.silent
            .iter()
            .map(|(code, _, q, unit)| format!("{code} ({} {unit})", milli(*q)))
            .collect(),
        "`carbon <kg for one unit> from \"<source>\"` at the end of their line",
    );
    tell(
        "not in it, no item with a value takes them",
        bare.iter().map(|(x, n)| format!("{n} {x}")).collect(),
        "a `map` line for an item that has `carbon`",
    );
    println!(
        "note: a sum, no certificate: what the book says of each item, so its sources count (a whole life or only the making); what a year gives off is not in it"
    );
    ExitCode::SUCCESS
}
