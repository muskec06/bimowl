// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl carbon`: kg of CO2 of what is built, from the values in the user's book.

use crate::load;
use bimowl_core::model::Project;
use bimowl_cost::{decimal, milli, money};
use bimowl_geom::Geometry;
use std::process::ExitCode;

/// Kinds and items told by name.
const SHOWN: usize = 8;

/// What takes energy through a year.
struct Takes {
    what: &'static str,
    /// Of the book: `heat` or `power`.
    of: &'static str,
    /// kWh a year, or what the model lacks for it.
    kwh: Result<f64, &'static str>,
}

/// Heating, the air ducts bring, fans and lamps; `hours` are those of ducts and lamps.
fn takes(p: &Project, g: &Geometry, hours: Option<&str>) -> Option<Vec<Takes>> {
    use bimowl_day::lamps::{self, Lacks};
    let long = crate::year::long(hours)?;
    let (from, to) = match hours.and_then(|t| t.split_once('-')) {
        Some((a, b)) => (a.trim().parse().ok()?, b.trim().parse().ok()?),
        None => lamps::HOURS,
    };
    let e = bimowl_heat::envelope(p, g);
    let nets = bimowl_homes::nets(p, g, None);
    let net = |i: usize| nets.get(&i).copied().unwrap_or(0.0);
    let heat = bimowl_heat::year(p, g, &e, net, &[]).map(|y| y.0.needs());
    let air = crate::year::brought(p, g, long);
    let lit =
        lamps::year(p, g, (from, to)).map(|all| all.iter().map(|r| r.all() - r.saved()).sum());
    let mut out = vec![Takes {
        what: "heating",
        of: "heat",
        kwh: heat.ok_or("site months -1 1 6 11 16 20 23 23 18 13 7 2"),
    }];
    if let Some(a) = air {
        for (what, of, v) in [
            ("air that ducts bring", "heat", a.heat),
            ("fans", "power", a.fans),
        ] {
            if v > 0.0 {
                out.push(Takes {
                    what,
                    of,
                    kwh: Ok(v),
                });
            }
        }
    }
    out.push(Takes {
        what: "lamps",
        of: "power",
        kwh: lit.map_err(|lacks| match lacks {
            Lacks::Place => "site latitude 41.0 longitude 29.0 zone 3",
            Lacks::Sun => "site sun 50 70 115 145 185 200 215 190 150 100 60 45",
            Lacks::Watts => "type lamp light lumens 1200 watts 10",
        }),
    });
    Some(out)
}

pub fn carbon(
    path: &str,
    prices: &str,
    (years, hours): (Option<&str>, Option<&str>),
    as_json: bool,
) -> ExitCode {
    let years: Option<u32> = match years.map(str::parse) {
        None => None,
        Some(Ok(n @ 1..=200)) => Some(n),
        Some(_) => {
            eprintln!("bimowl carbon: --years takes a number of years\n  hint: --years 50");
            return ExitCode::from(2);
        }
    };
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
    let used = match years.map(|n| (n, takes(&p, &g, hours))) {
        None => None,
        Some((n, Some(all))) => Some((n, all)),
        Some((_, None)) => {
            eprintln!("bimowl carbon: --hours takes from and to o'clock\n  hint: --hours 8-18");
            return ExitCode::from(2);
        }
    };
    let by = |of: &str| book.energy.iter().find(|e| e.of == of);
    let kg = |t: &Takes| Some(t.kwh.ok()? * by(t.of)?.carbon);
    let a_year: f64 = used.iter().flat_map(|u| &u.1).filter_map(kg).sum();
    let bare = bare(&c.of);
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
        let years = used.as_ref().map_or(String::new(), |(n, all)| {
            let one = |t: &Takes| {
                let num = |v: Option<f64>| v.map_or("null".into(), |v| format!("{v:.1}"));
                format!(
                    "{{\"what\":\"{}\",\"kwh\":{},\"kg\":{}}}",
                    t.what,
                    num(t.kwh.ok()),
                    num(kg(t))
                )
            };
            let all: Vec<String> = all.iter().map(one).collect();
            format!(
                "\"years\":{n},\"kg_a_year\":{a_year:.1},\"takes\":[{}],",
                all.join(",")
            )
        });
        println!(
            "{{\"building\":\"{}\",\"kg\":{},\"m2\":{area:.1},{years}\"lines\":[\n{}\n],\"without\":[{}],\"elements\":[{}]}}",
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
    if let Some((n, all)) = &used {
        println!("what it takes each year, as `heat --year` and `light --year` estimate it:");
        for t in all {
            let (of, e) = (t.of, by(t.of));
            match (t.kwh, e) {
                (Err(hint), _) => println!(
                    "  {}: not in it, the model does not say enough\n  hint: {hint}",
                    t.what
                ),
                (Ok(v), None) => println!(
                    "  {}: {v:.0} kWh, not in it\n  hint: energy {of} carbon <kg for a kWh> from \"<source>\" in the book",
                    t.what
                ),
                (Ok(v), Some(e)) => println!(
                    "  {}: {v:.0} kWh of {of} x {} = {:.0} kg{}",
                    t.what,
                    e.carbon,
                    v * e.carbon,
                    e.from.as_ref().map_or(String::new(), |x| format!(" [{x}]"))
                ),
            }
        }
        let built = c.of.total as f64 / 100.0;
        let whole = |v: f64| whole((v * 100.0).round() as i64);
        println!(
            "in {n} years {} kg, with what is built {} kg{}",
            whole(a_year * f64::from(*n)),
            whole(a_year * f64::from(*n) + built),
            match a_year > 0.0 && built > 0.0 {
                true => format!("; building it is worth {:.0} years of use", built / a_year),
                false => String::new(),
            }
        );
    }
    let more = match used {
        Some(_) => "the same values for all the years; no cooling, no hot water, no repairs",
        None => "what a year gives off is not in it (--years 50)",
    };
    println!(
        "note: a sum, no certificate: what the book says of each item, so its sources count (a whole life or only the making); {more}"
    );
    ExitCode::SUCCESS
}

/// What no item with a value takes, and how many of each. A room is no thing one builds.
fn bare(of: &bimowl_cost::Cost) -> Vec<(String, usize)> {
    let built = of
        .unpriced
        .iter()
        .filter(|x| x.0 != bimowl_core::model::Kind::Space);
    let built = built.map(|(k, ty, n)| match ty.as_str() {
        "-" => (k.as_str().to_string(), *n),
        ty => (format!("{} {ty}", k.as_str()), *n),
    });
    let layers = of.unpriced_layers.iter();
    let layers = layers.map(|(m, f, n)| (format!("{m} on {}", f.name()), *n));
    let site = of.unpriced_site.iter();
    let site = site.map(|(x, n)| (format!("terrace {}", x.name()), *n));
    built.chain(layers).chain(site).collect()
}

/// What the building itself is of: a sum without them says little.
fn stands(k: bimowl_core::model::Kind) -> bool {
    use bimowl_core::model::Kind::{Beam, Column, Door, Footing, Slab, Stair, Wall, Window};
    [Wall, Slab, Column, Beam, Stair, Footing, Door, Window].contains(&k)
}

/// Whether whole walls, floors or the like are in no item.
pub fn lacks(of: &bimowl_cost::Cost) -> bool {
    of.unpriced.iter().any(|x| stands(x.0))
}

/// The walls, floors and the like that a cost leaves out; empty if none.
pub fn unpaid(of: &bimowl_cost::Cost) -> String {
    let all = (of.unpriced.iter()).filter(|x| stands(x.0));
    named(all.map(|(k, ty, n)| match ty.as_str() {
        "-" => format!("{n} {}", k.as_str()),
        ty => format!("{n} {} {ty}", k.as_str()),
    }))
}

/// What a sum leaves out, in a few words; empty if nothing.
pub fn left_out(c: &bimowl_cost::carbon::Carbon) -> String {
    let items = c.silent.iter().map(|x| format!("item {}", x.0));
    named((bare(&c.of).iter().map(|(x, n)| format!("{n} {x}"))).chain(items))
}

fn named(all: impl Iterator<Item = String>) -> String {
    let all: Vec<String> = all.collect();
    let more = match all.len().saturating_sub(SHOWN) {
        0 => String::new(),
        n => format!(" and {n} more"),
    };
    let first: Vec<&str> = all.iter().take(SHOWN).map(String::as_str).collect();
    format!("{}{more}", first.join(", "))
}

/// The sheet of it. `Err`: what the book lacks.
pub fn sheet(p: &Project, g: &Geometry, prices: &str) -> Result<bimowl_draw::lists::List, String> {
    let (book, diags) = bimowl_cost::parse(prices, &bimowl_core::resolve::FsLoader);
    if let Some(d) = diags
        .iter()
        .find(|d| d.severity == bimowl_core::diag::Severity::Error)
    {
        return Err(d.to_string());
    }
    let t = bimowl_changes::works::done(p, g);
    let c = bimowl_cost::carbon::carbon(&book, &t).of;
    if c.lines.is_empty() {
        return Err(format!(
            "bimowl draw: no item of {prices} says what it gives off\n  hint: item CONC-WALL \"Concrete walls\" unit m3 price 4000 carbon 250 from \"EPD …\""
        ));
    }
    let area = bimowl_qto::summary::summary(p, g, &t).gross;
    let rows = c.lines.iter().map(|l| bimowl_draw::carbon::Row {
        what: l.description.clone(),
        quantity: l.quantity as f64 / 1000.0,
        unit: l.unit,
        kg: l.amount as f64 / 100.0,
        from: book
            .item(&l.code)
            .and_then(|i| i.from.clone())
            .unwrap_or_default(),
    });
    Ok(bimowl_draw::carbon::list(p, rows.collect(), area))
}
