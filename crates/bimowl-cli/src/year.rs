// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl heat --year`: what heating takes in a year, and `bimowl heat <weather>.epw`: the two lines of a
//! model that say it what the weather is (docs/HEAT.md).

use crate::load;
use bimowl_core::model::Project;
use bimowl_geom::Geometry;
use bimowl_heat::{Part, Year, assumed, envelope, year};
use bimowl_homes::{homes, nets};
use std::process::ExitCode;

const NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
/// So many homes are listed, those that need most for their size.
const HOMES: usize = 12;

fn json(y: &Year) -> String {
    let month = |m: &bimowl_heat::Month| {
        format!(
            "{{\"at\":{},\"lost\":{:.1},\"sun\":{:.1},\"people\":{:.1},\"of_use\":{:.3},\"needs\":{:.1}}}",
            m.at,
            m.lost,
            m.sun,
            m.people,
            m.of_use,
            m.needs()
        )
    };
    let through = |(part, v): &(Option<Part>, f64)| {
        format!("{{\"part\":\"{}\",\"lost\":{v:.1}}}", name(*part))
    };
    format!(
        "\"area\":{:.2},\"needs\":{:.1},\"hours\":{:.1},\"months\":[{}],\"through\":[{}]",
        y.area,
        y.needs(),
        y.hours,
        y.months.iter().map(month).collect::<Vec<_>>().join(","),
        y.through.iter().map(through).collect::<Vec<_>>().join(",")
    )
}

fn name(part: Option<Part>) -> &'static str {
    part.map_or("air", Part::name)
}

fn by_area(y: &Year) -> f64 {
    y.needs() / y.area.max(1e-9)
}

/// What ducts bring from outside through a year, run every day for so many hours.
pub struct Brought {
    /// kWh that warm it to what rooms have, after what units get back.
    pub heat: f64,
    /// kWh of the fans, those that take air out included.
    pub fans: f64,
}

/// `None` without `site months`, or where neither ducts nor fans are.
pub fn brought(p: &Project, g: &Geometry, hours: f64) -> Option<Brought> {
    let months = p.site.months?;
    let rooms = bimowl_services::rooms(p, g);
    let fresh = bimowl_services::fresh(p, g, &rooms, &bimowl_services::takes(p, g));
    let watts: f64 = bimowl_air::fans(p, &bimowl_air::ways(p, g))
        .iter()
        .map(|f| f.watts())
        .sum();
    if fresh.is_none() && watts <= 0.0 {
        return None;
    }
    let month = |(at, days): (&f64, &f64)| {
        let cold = at.min(bimowl_heat::WARM);
        fresh
            .as_ref()
            .map_or(0.0, |f| f.watts(cold, bimowl_heat::WARM))
            * days
    };
    let heat = months
        .iter()
        .zip(&bimowl_heat::LONG)
        .map(month)
        .sum::<f64>();
    Some(Brought {
        heat: heat * hours / 1000.0,
        fans: watts * 365.0 * hours / 1000.0,
    })
}

/// `--hours 8-18`, how long that is; all day without a word.
pub fn long(hours: Option<&str>) -> Option<f64> {
    let Some(t) = hours else { return Some(24.0) };
    let (a, b) = t.split_once('-')?;
    let (a, b): (u32, u32) = (a.trim().parse().ok()?, b.trim().parse().ok()?);
    (a < b && b <= 24).then(|| f64::from(b - a))
}

pub fn run(path: &str, hours: Option<&str>, as_json: bool) -> ExitCode {
    let Some(hours) = long(hours) else {
        eprintln!("bimowl heat: --hours takes from and to o'clock\n  hint: --hours 8-18");
        return ExitCode::from(2);
    };
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    let g = loaded.geometry(p);
    let e = envelope(p, &g);
    let net = nets(p, &g, None);
    let all = homes(p, &g);
    let rooms: Vec<Vec<usize>> = all.iter().map(|h| h.rooms.clone()).collect();
    let of = |i: usize| net.get(&i).copied().unwrap_or(0.0);
    let Some((whole, each)) = year(p, &g, &e, of, &rooms) else {
        eprintln!(
            "bimowl heat: nobody says how cold the months are there\n  hint: site months -1 1 6 11 16 20 23 23 18 13 7 2 (mean degrees outside, from January); `bimowl heat <weather>.epw` writes the line"
        );
        return ExitCode::FAILURE;
    };
    let air = brought(p, &g, hours);
    let mut homes: Vec<(String, &Year)> = all.iter().map(|h| h.id()).zip(&each).collect();
    homes.retain(|h| h.1.area > 0.0);
    if as_json {
        let one = |(id, y): &(String, &Year)| format!("{{\"home\":\"{id}\",{}}}", json(y));
        let homes: Vec<String> = homes.iter().map(one).collect();
        let air = air.map_or(String::new(), |a| {
            format!(
                ",\"brought\":{{\"hours\":{hours},\"heat\":{:.1},\"fans\":{:.1}}}",
                a.heat, a.fans
            )
        });
        println!("{{{}{air},\"homes\":[{}]}}", json(&whole), homes.join(","));
        return ExitCode::SUCCESS;
    }
    if whole.area <= 0.0 {
        eprintln!(
            "bimowl heat: no room to heat\n  hint: write the rooms: space living within A/1 .. B/2"
        );
        return ExitCode::FAILURE;
    }
    println!(
        "{}: heating takes {:.0} kWh a year, {:.0} kWh/m2 of {:.0} m2 between walls, a first estimate and no certificate",
        p.name,
        whole.needs(),
        by_area(&whole),
        whole.area
    );
    let lost: f64 = whole.months.iter().map(|m| m.lost).sum();
    let shares: Vec<String> = whole
        .through
        .iter()
        .map(|(part, v)| (name(*part), 100.0 * v / lost.max(1e-9)))
        .filter(|x| x.1 >= 0.5)
        .map(|(n, v)| format!("{n} {v:.0} %"))
        .collect();
    println!("  goes out: {}", shares.join(", "));
    if let Some(a) = air {
        println!(
            "  beside it, not in these numbers: air that ducts bring takes {:.0} kWh to warm after what units get back, fans {:.0} kWh of current, {hours:.0} hours a day{}",
            a.heat,
            a.fans,
            if hours < 24.0 {
                ""
            } else {
                " (--hours 8-18: fewer)"
            }
        );
    }
    println!("  kWh     outside     lost      sun   people  of use    needs");
    for (m, name) in whole.months.iter().zip(NAMES) {
        println!(
            "  {name}   {:>7.1} C {:>8.0} {:>8.0} {:>8.0} {:>5.0} % {:>8.0}",
            m.at,
            m.lost,
            m.sun,
            m.people,
            100.0 * m.of_use,
            m.needs()
        );
    }
    homes.sort_by(|a, b| by_area(b.1).total_cmp(&by_area(a.1)));
    if homes.len() > 1 {
        println!("  each home by itself, kWh/m2 a year:");
        for (id, y) in homes.iter().take(HOMES) {
            println!("  {:>6.0}  {id}, {:.0} m2", by_area(y), y.area);
        }
        if homes.len() > HOMES {
            let last = homes.last().map_or(0.0, |h| by_area(h.1));
            println!(
                "  and {} more, the least {last:.0} (--json lists all)",
                homes.len() - HOMES
            );
        }
    }
    if p.site.sun.is_none() || p.site.place.is_none() {
        println!(
            "note: no sun is in it, so it is too much: `site sun 45 65 110 …` (kWh/m2 on level ground, twelve months) and `site latitude …` tell it"
        );
    }
    println!(
        "note: assumed: {} W/m2 from people and lamps; glass that says no `g` lets {} of the sun through, trees and curtains leave {} of that; {} Wh/m2K held by floors and walls",
        assumed::PEOPLE,
        assumed::PASSES,
        assumed::SHADE.0,
        assumed::HOLDS
    );
    println!("note: cold bridges, heat given back by fans, hot water and the boiler are not in it");
    ExitCode::SUCCESS
}

/// `bimowl heat --idf <file> --gbxml <file>`.
pub fn files(path: &str, idf: Option<&str>, gbxml: Option<&str>) -> ExitCode {
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    let g = loaded.geometry(p);
    let net = nets(p, &g, None);
    let of = |i: usize| net.get(&i).copied().unwrap_or(0.0);
    let m = bimowl_energy::model(p, &g, &envelope(p, &g), of);
    if m.zones.is_empty() {
        eprintln!(
            "bimowl heat: no room to write\n  hint: write the rooms: space living within A/1 .. B/2"
        );
        return ExitCode::FAILURE;
    }
    if let Some(word) = m.unknown.first() {
        eprintln!(
            "bimowl heat: nobody knows how warmth gets through {}\n  hint: conducts {word} 0.5",
            m.unknown.join(", ")
        );
        return ExitCode::FAILURE;
    }
    let texts = [
        (idf, bimowl_energy::idf::write as fn(&_, &_) -> String),
        (gbxml, bimowl_energy::gbxml::write),
    ];
    for (to, write) in texts {
        let Some(to) = to else { continue };
        if let Err(e) = std::fs::write(to, write(p, &m)) {
            eprintln!("bimowl heat: {to}: {e}");
            return ExitCode::FAILURE;
        }
        let warm = m.zones.iter().filter(|z| z.warm.is_some()).count();
        println!(
            "wrote {to}: {} rooms, {warm} of them heated, {} faces, {} windows and doors",
            m.zones.len(),
            m.surfaces.len(),
            m.surfaces.iter().map(|s| s.holes.len()).sum::<usize>()
        );
    }
    ExitCode::SUCCESS
}

/// `site months` and `site sun` from a file of weather for EnergyPlus, hour by hour (EPW).
pub fn weather(path: &str) -> ExitCode {
    let fail = |why: String| {
        eprintln!(
            "bimowl heat: {why}\n  hint: an EPW file has 8 lines of heading and 8760 of hours"
        );
        ExitCode::FAILURE
    };
    let text = match std::fs::read(path) {
        Ok(t) => String::from_utf8_lossy(&t).into_owned(),
        Err(e) => return fail(format!("{path}: {e}")),
    };
    match months(&text) {
        Ok(lines) => {
            println!("{lines}");
            ExitCode::SUCCESS
        }
        Err(line) => fail(format!("{path}:{line}: no hour of weather")),
    }
}

/// The lines of the site, or the line of the file that cannot be read.
fn months(text: &str) -> Result<String, usize> {
    // sum of degrees, hours, Wh/m2
    let mut all = [(0.0, 0.0, 0.0); 12];
    for (i, line) in text.lines().enumerate().skip(8) {
        if line.trim().is_empty() {
            continue;
        }
        let of = |k: usize| -> Option<f64> { line.split(',').nth(k)?.trim().parse().ok() };
        // month, dry bulb in C, global horizontal radiation in Wh/m2; 99.9 and 9999 are holes
        let (Some(m), Some(t), Some(sun)) = (of(1), of(6), of(13)) else {
            return Err(i + 1);
        };
        let m = m as usize;
        if !(1..=12).contains(&m) {
            return Err(i + 1);
        }
        let x = &mut all[m - 1];
        if t < 99.0 {
            x.0 += t;
            x.1 += 1.0;
        }
        x.2 += if sun < 9999.0 { sun } else { 0.0 };
    }
    if all.iter().any(|x| x.1 < 24.0) {
        return Err(9);
    }
    let row =
        |of: &dyn Fn(&(f64, f64, f64)) -> String| all.iter().map(of).collect::<Vec<_>>().join(" ");
    let degrees = row(&|x| {
        let t = (x.0 / x.1 * 10.0).round() / 10.0;
        format!("{}", t + 0.0)
    });
    let sun = row(&|x| format!("{:.0}", x.2 / 1000.0));
    let mut out = String::new();
    // LOCATION,city,region,country,source,station,latitude,longitude,zone,height
    let head: Vec<&str> = text.lines().next().unwrap_or("").split(',').collect();
    if let [_, _, _, _, _, _, lat, long, zone, ..] = head[..] {
        let is = |x: &str| x.trim().parse::<f64>().ok();
        if let (Some(lat), Some(long), Some(zone)) = (is(lat), is(long), is(zone)) {
            out = format!("site latitude {lat} longitude {long} zone {zone}\n");
        }
    }
    Ok(format!("{out}site months {degrees}\nsite sun {sun}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weather_becomes_two_lines() {
        let mut text = "LOCATION,Here,-,-,made up,0,39.9,32.9,3.0,900\n".to_string();
        text += &"x\n".repeat(7);
        for m in 1..=12 {
            for h in 1..=48 {
                let sun = if h % 24 == 12 { 5000 } else { 0 };
                text += &format!(
                    "2026,{m},{},{},0,?,{}.5,0,0,0,0,0,0,{sun},0,0\n",
                    h / 25 + 1,
                    h % 24,
                    m - 3
                );
            }
        }
        let said = months(&text).unwrap();
        assert_eq!(
            said,
            "site latitude 39.9 longitude 32.9 zone 3\nsite months -2.5 -1.5 0.5 1.5 2.5 3.5 4.5 5.5 6.5 7.5 8.5 9.5\nsite sun 10 10 10 10 10 10 10 10 10 10 10 10"
        );
        assert_eq!(
            months(&text.replacen("2026,5,", "2026,x,", 1)),
            Err(9 + 4 * 48)
        );
    }
}
