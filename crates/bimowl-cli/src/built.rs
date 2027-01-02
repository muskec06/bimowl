// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl areas`: what is built, level by level and by use (docs/RULES.md, Areas).

use crate::homes::sized;
use crate::load;
use bimowl_areas::ratio::{Counted, counted};
use bimowl_areas::sums::{Count, Dug, cars, dug, trees};
use bimowl_areas::units::{Unit, Units, units};
use bimowl_areas::{Level, What, areas, uses};
use bimowl_core::json::Json;
use bimowl_core::model::Most;
use bimowl_core::model::Project;
use bimowl_core::model::QuotaOf;
use std::process::ExitCode;

/// m² of a level by kind of part, then what nobody names and what is open.
fn row(l: &Level) -> Vec<String> {
    let of = |w: What| -> f64 {
        l.parts
            .iter()
            .filter(|x| x.what == w)
            .map(|x| x.gross)
            .sum()
    };
    let mut v = vec![l.built(), l.open];
    v.extend(
        [
            What::Home,
            What::Room,
            What::Stairs,
            What::Ramp,
            What::Lift,
            What::Shaft,
        ]
        .map(of),
    );
    v.push(l.nameless());
    // the sum of nothing is -0
    v.iter().map(|a| format!("{:.1}", a + 0.0)).collect()
}

const HEADS: [&str; 9] = [
    "built", "open", "homes", "rooms", "stairs", "ramps", "lifts", "shafts", "no name",
];

fn csv(all: &[Level]) -> String {
    let mut out = String::from("level,part,name,use,gross_m2\n");
    for l in all {
        for x in &l.parts {
            let (what, name) = (x.what.word(), &x.name);
            out += &format!("{},{what},{name},{},{:.2}\n", l.name, x.usage, x.gross);
        }
        if l.nameless() != 0.0 {
            out += &format!("{},no name,,,{:.2}\n", l.name, l.nameless());
        }
        if l.open > 0.0 {
            out += &format!("{},open,,,{:.2}\n", l.name, l.open);
        }
    }
    out
}

fn json(
    p: &Project,
    all: &[Level],
    counts: Option<&Counted>,
    plot: Option<f64>,
    s: &Sums,
) -> String {
    let q = |s: &str| Json::str(s).to_string();
    let levels = all.iter().map(|l| {
        let parts = l.parts.iter().map(|x| {
            format!(
                "{{\"part\":\"{}\",\"name\":{},\"use\":{},\"gross_m2\":{:.2}}}",
                x.what.word(),
                q(&x.name),
                q(&x.usage),
                x.gross
            )
        });
        format!(
            "{{\"level\":{},\"built_m2\":{:.2},\"open_m2\":{:.2},\"nameless_m2\":{:.2},\"parts\":[{}]}}",
            q(&l.name),
            l.built(),
            l.open,
            l.nameless(),
            parts.collect::<Vec<_>>().join(",")
        )
    });
    let left = |c: &Counted| {
        let one = c.left.iter().map(|x| {
            let r = &p.ratio[x.line];
            format!(
                "{{\"what\":{},\"below_ground\":{},\"apart\":{},\"out_m2\":{:.2},\"of_m2\":{:.2},\"by\":{}}}",
                q(&r.what.join(", ")),
                r.below,
                r.apart,
                x.out,
                x.of,
                r.by.as_ref().map_or("null".into(), |b| q(b))
            )
        });
        let or = |v: Option<f64>, n: usize| v.map_or("null".to_string(), |v| format!("{v:.n$}"));
        format!(
            ",\"counts_m2\":{:.2},\"plot_m2\":{},\"ratio\":{},\"left_out\":[{}],\"held_m2\":{:.2},\"at_most_m2\":{}",
            c.counts,
            or(plot, 2),
            or(plot.map(|a| c.counts / a), 3),
            one.collect::<Vec<_>>().join(","),
            c.held,
            or(c.most, 2)
        )
    };
    let counts = counts.map_or(String::new(), left);
    format!(
        "{{\"built_m2\":{:.2}{counts}{},\"levels\":[{}]}}",
        all.iter().map(Level::built).sum::<f64>(),
        sums_json(p, s),
        levels.collect::<Vec<_>>().join(",")
    )
}

/// Levels next to each other with the same figures are one row.
fn table(all: &[Level]) {
    let mut rows: Vec<(String, Vec<String>)> = Vec::new();
    let mut i = 0;
    while i < all.len() {
        let these = row(&all[i]);
        let n = all[i..].iter().take_while(|l| row(l) == these).count();
        let name = match n {
            1 => all[i].name.clone(),
            _ => format!("{}..{} each", all[i].name, all[i + n - 1].name),
        };
        rows.push((name, these));
        i += n;
    }
    // a column of nothing is left out
    let used: Vec<usize> = (0..HEADS.len())
        .filter(|k| *k == 0 || rows.iter().any(|r| r.1[*k] != "0.0"))
        .collect();
    let wide = rows.iter().map(|r| r.0.len()).max().unwrap_or(0).max(8);
    let line = |name: &str, v: Vec<&str>| {
        let cells: String = v.iter().map(|c| format!(" {c:>9}")).collect();
        println!("  {name:<wide$}{cells}");
    };
    line("level", used.iter().map(|k| HEADS[*k]).collect());
    for (name, v) in &rows {
        line(name, used.iter().map(|k| v[*k].as_str()).collect());
    }
}

fn hint(p: &Project, g: &bimowl_geom::Geometry, all: &[Level]) {
    let built: f64 = all.iter().map(Level::built).sum();
    let left: Vec<&Level> = all.iter().filter(|l| l.nameless() > 1.0).collect();
    let sum: f64 = left.iter().map(|l| l.nameless()).sum();
    // what walls take is not worth a line, a piece of a corridor is
    if sum < 5.0 && sum < 0.01 * built || sum == 0.0 {
        return;
    }
    let names: Vec<&str> = left.iter().map(|l| l.name.as_str()).collect();
    // the largest of the first level that has one
    let near = left.iter().find_map(|l| {
        let q = bimowl_areas::nameless_at(p, g, l)?;
        Some(format!(
            ", such as near {} on {}",
            bimowl_cars::place(p, q)?,
            l.name
        ))
    });
    let on = p.level_ranges(&names);
    println!(
        "{}",
        match near {
            Some(near) => format!(
                "  hint: {sum:.1} m2 on {on} have no `space` and no `shaft` that names them{near}"
            ),
            None => format!(
                "  hint: {sum:.1} m2 on {on} have no name, in strips no wider than a wall: no room is missing"
            ),
        }
    );
}

/// `out of` where a line leaves less out than there is.
fn ratio(p: &Project, c: &Counted, plot: Option<f64>) {
    let of = plot.map_or("no `site ground`, so no ratio".to_string(), |a| {
        format!("ratio {:.2} on a plot of {a:.1} m2", c.counts / a)
    });
    println!("  for the floor ratio {:.1} m2 count: {of}", c.counts);
    for x in &c.left {
        let r = &p.ratio[x.line];
        let mut words = r.what.join(", ");
        if r.below {
            words += " below ground";
        }
        let of = match x.of - x.out > 0.05 {
            true => format!(" of {:.1}", x.of),
            false => String::new(),
        };
        let most = match r.most {
            Some(Most::Area(a)) => format!(", at most {a} m2"),
            Some(Most::Share(a)) => format!(", at most {a} % of a home"),
            None => String::new(),
        };
        let apart = if r.apart { ", apart" } else { "" };
        let by = r.by.as_ref().map_or(String::new(), |b| format!(" ({b})"));
        println!("    left out {:.1}{of}: {words}{most}{apart}{by}", x.out);
    }
    if let Some(m) = c.most.filter(|_| c.held > 0.05) {
        let line = p.ratio.iter().find(|r| r.what.is_empty());
        let by = line.and_then(|r| r.by.as_ref());
        let by = by.map_or(String::new(), |b| format!(" ({b})"));
        let over = match c.over() > 0.05 {
            true => format!(", {:.1} more than that and counted after all", c.over()),
            false => String::new(),
        };
        println!(
            "    of these {:.1} are held to at most {m:.1}{over}{by}",
            c.held
        );
    }
}

/// Earth, cars and trees, where the model has a line for them.
struct Sums {
    earth: Option<Dug>,
    cars: Option<Count>,
    trees: Option<Count>,
}

/// What a line for cars or trees is for.
fn quota(p: &Project, i: usize) -> String {
    match &p.quotas[i].of {
        QuotaOf::Homes(None) => "homes".to_string(),
        QuotaOf::Homes(Some(m)) => format!("homes up to {m} m2"),
        QuotaOf::Uses(u) => format!("m2 of {}", u.join(", ")),
        QuotaOf::Garden => "m2 beside the building".to_string(),
    }
}

fn sums(p: &Project, s: &Sums) {
    if let (Some(x), Some(pit)) = (&s.earth, p.site.pit) {
        let sides = match pit.slope < 90.0 {
            true => format!("sides {} degrees", pit.slope),
            false => "upright sides".to_string(),
        };
        println!(
            "  earth: {:.1} m3 dug, {:.2} m deep at most; {:.1} filled back, {:.1} carried away (room {} mm, {sides})",
            x.cut,
            x.deep / 1000.0,
            x.back,
            x.away(),
            pit.room
        );
    }
    for (c, what, there) in [(&s.cars, "cars", "bays"), (&s.trees, "trees", "trees")] {
        let Some(c) = c else { continue };
        println!("  {what}: {} asked, {} {there} there", c.asked(), c.there);
        for (i, of, n) in &c.lines {
            let of = match p.quotas[*i].of {
                QuotaOf::Homes(_) => format!("{of}"),
                _ => format!("{of:.1}"),
            };
            let by = p.quotas[*i].by.as_ref();
            let by = by.map_or(String::new(), |b| format!(" ({b})"));
            println!("    {n:.2} for {of} {}{by}", quota(p, *i));
        }
    }
}

fn sums_json(p: &Project, s: &Sums) -> String {
    let earth = s.earth.map_or(String::new(), |x| {
        format!(
            ",\"earth\":{{\"dug_m3\":{:.2},\"back_m3\":{:.2},\"away_m3\":{:.2},\"deep_mm\":{:.0}}}",
            x.cut,
            x.back,
            x.away(),
            x.deep
        )
    });
    let count = |c: &Option<Count>, what: &str| {
        let Some(c) = c else { return String::new() };
        let lines = c.lines.iter().map(|(i, of, n)| {
            let q = &p.quotas[*i];
            format!(
                "{{\"for\":{},\"of\":{of:.2},\"asked\":{n:.3},\"by\":{}}}",
                Json::str(quota(p, *i)),
                q.by.as_ref()
                    .map_or("null".into(), |b| Json::str(b).to_string())
            )
        });
        format!(
            ",\"{what}\":{{\"asked\":{},\"there\":{},\"lines\":[{}]}}",
            c.asked(),
            c.there,
            lines.collect::<Vec<_>>().join(",")
        )
    };
    format!(
        "{earth}{}{}",
        count(&s.cars, "cars"),
        count(&s.trees, "trees")
    )
}

/// Units before the list says that there are more.
const LISTED: usize = 60;

/// `areas --units`.
fn owned(p: &Project, u: &Units, as_json: bool, to: Option<&str>) -> ExitCode {
    let cells = |x: &Unit| {
        [
            x.net,
            x.gross,
            x.open,
            x.with.0,
            x.with.1,
            x.total(),
            x.common,
            x.all(),
        ]
    };
    if let Some(file) = to {
        let mut out = String::from(
            "unit,use,net_m2,gross_m2,balcony_m2,with_net_m2,with_gross_m2,total_gross_m2,part_of_common_m2,all_m2,share\n",
        );
        for x in &u.list {
            let v: Vec<String> = cells(x).iter().map(|a| format!("{a:.2}")).collect();
            let share = p.shares.map_or(String::new(), |_| x.share.to_string());
            out += &format!("{},{},{},{share}\n", x.id, x.usage, v.join(","));
        }
        if let Err(e) = std::fs::write(file, out) {
            eprintln!("bimowl areas: cannot write {file}: {e}");
            return ExitCode::from(1);
        }
        println!("wrote {file}: {} units", u.list.len());
        return ExitCode::SUCCESS;
    }
    if as_json {
        let one = u.list.iter().map(|x| {
            format!(
                "{{\"id\":{},\"use\":{},\"net_m2\":{:.2},\"gross_m2\":{:.2},\"balcony_m2\":{:.2},\"with_net_m2\":{:.2},\"with_gross_m2\":{:.2},\"common_m2\":{:.2},\"all_m2\":{:.2},\"share\":{}}}",
                Json::str(&x.id),
                Json::str(&x.usage),
                x.net,
                x.gross,
                x.open,
                x.with.0,
                x.with.1,
                x.common,
                x.all(),
                p.shares.map_or("null".into(), |_| x.share.to_string())
            )
        });
        println!(
            "{{\"common_m2\":{:.2},\"shares\":{},\"units\":[{}]}}",
            u.common,
            p.shares.map_or("null".into(), |s| s.0.to_string()),
            one.collect::<Vec<_>>().join(",")
        );
        return ExitCode::SUCCESS;
    }
    let own: f64 = u.list.iter().map(Unit::total).sum();
    let n = match u.list.len() {
        0 => {
            println!(
                "units: none\n  hint: homes are units by themselves (bimowl forms homes); unit shop-1, office-2 for others"
            );
            return ExitCode::SUCCESS;
        }
        1 => "1".to_string(),
        n => n.to_string(),
    };
    println!(
        "units: {n} with {own:.1} m2 of their own and {:.1} in common, of {:.1} built",
        u.common,
        own + u.common
    );
    let wide = u.list.iter().map(|x| x.id.len()).max().unwrap_or(0).max(6);
    let stores = u.list.iter().any(|x| x.with.1 > 0.0);
    let mut heads = vec!["net", "gross", "balcony"];
    if stores {
        heads.push("stores");
    }
    heads.extend(["of common", "all"]);
    let share = p.shares.map(|(of, by)| (format!("of {of}"), by));
    let head: String = heads.iter().map(|h| format!(" {h:>9}")).collect();
    let last = share
        .as_ref()
        .map_or(String::new(), |s| format!(" {:>9}", s.0));
    println!("  {:<wide$}{head}{last}", "unit");
    for x in u.list.iter().take(LISTED) {
        let mut v = vec![x.net, x.gross, x.open];
        if stores {
            v.push(x.with.1);
        }
        v.extend([x.common, x.all()]);
        let v: String = v.iter().map(|a| format!(" {a:>9.1}")).collect();
        let last = share
            .as_ref()
            .map_or(String::new(), |_| format!(" {:>9}", x.share));
        println!("  {:<wide$}{v}{last}", x.id);
    }
    if u.list.len() > LISTED {
        println!("  and {} more: --csv units.csv", u.list.len() - LISTED);
    }
    match share {
        Some((of, by)) => println!(
            "  shares {of} by {}: a proposal by area; a deed goes by what each is worth",
            by.word()
        ),
        None => println!("  hint: `shares 1000 by gross` shares out the land"),
    }
    ExitCode::SUCCESS
}

pub fn run(path: &str, (as_json, by_unit): (bool, bool), to: Option<&str>) -> ExitCode {
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    let g = loaded.geometry(p);
    let homes = sized(p, &g);
    let bare: Vec<bimowl_homes::Home> = homes.iter().map(|h| h.0.clone()).collect();
    let all = areas(p, &g, &bare);
    let counts = counted(p, &all, &homes);
    let plot = p.plot().map(|(a, b)| (b.x - a.x) * (b.y - a.y) / 1e6);
    if by_unit {
        return owned(p, &units(p, &g, &all, &homes), as_json, to);
    }
    if let Some(file) = to {
        if let Err(e) = std::fs::write(file, csv(&all)) {
            eprintln!("bimowl areas: cannot write {file}: {e}");
            return ExitCode::from(1);
        }
        println!("wrote {file}");
        return ExitCode::SUCCESS;
    }
    let three = Sums {
        earth: dug(p, &g),
        cars: cars(p, &g, &all, &homes),
        trees: trees(p, &g),
    };
    if as_json {
        println!("{}", json(p, &all, counts.as_ref(), plot, &three));
        return ExitCode::SUCCESS;
    }
    let (roofed, open) = all
        .iter()
        .fold((0.0, 0.0), |s, l| (s.0 + l.roofed, s.1 + l.open));
    let levels = match all.len() {
        1 => "1 level".to_string(),
        n => format!("{n} levels"),
    };
    println!(
        "areas: {:.1} m2 built on {levels}: {roofed:.1} under a roof, {open:.1} of balconies and terraces",
        roofed + open
    );
    if all.is_empty() {
        return ExitCode::SUCCESS;
    }
    table(&all);
    let by = uses(&all);
    let by: Vec<String> = by
        .iter()
        .map(|(u, a, n)| match n {
            1 => format!("{u} {a:.1}"),
            n => format!("{u} {a:.1} ({n})"),
        })
        .collect();
    if !by.is_empty() {
        println!("  by use: {}", by.join(", "));
    }
    hint(p, &g, &all);
    if let Some(c) = &counts {
        ratio(p, c, plot);
    }
    sums(p, &three);
    ExitCode::SUCCESS
}
