// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl light --day`: how much of the light outside comes to the rooms.

use crate::{light, load};
use bimowl_core::model::{ElementData, Point2, Project};
use bimowl_day::{Day, LIT};
use bimowl_homes::sun::Sun;
use std::process::ExitCode;

/// So many rooms of a level are told one by one.
const SHOWN: usize = 12;

const NOTE: &str = "note: percent of the light outside at the height of a table, under an overcast sky; glass lets 70 % through, ground gives back 20 %, houses 12 (bimowl's own numbers). No trees, curtains or furniture; what a room needs is for you to say";

fn usage(p: &Project, i: usize) -> &str {
    match &p.elements[i].data {
        ElementData::Space(s) => &s.usage,
        _ => "",
    }
}

fn line(p: &Project, d: &Day) -> String {
    format!(
        "{} ({}): half of it has {:.1} % or more, the darkest place {:.1}; {:.0} of 100 places have {LIT:.0} %; {:.1} m2 of openings",
        p.elements[d.room].name,
        usage(p, d.room),
        d.median(),
        d.least(),
        100.0 * d.over(LIT),
        d.glass
    )
}

fn json(p: &Project, all: &[Day]) -> String {
    let one = |d: &Day| {
        let at = |x: &(Point2, f64)| format!("[{:.0},{:.0},{:.2}]", x.0.x, x.0.y, x.1);
        let at: Vec<String> = d.points.iter().map(at).collect();
        format!(
            "{{\"room\":\"{}\",\"least\":{:.2},\"median\":{:.2},\"lit\":{:.3},\"openings\":{:.2},\"step\":{:.0},\"points\":[{}]}}",
            p.elements[d.room].id(),
            d.least(),
            d.median(),
            d.over(LIT),
            d.glass,
            d.step,
            at.join(",")
        )
    };
    let all: Vec<String> = all.iter().map(one).collect();
    format!("{{\"rooms\":[{}]}}", all.join(",\n"))
}

pub fn run(path: &str, room: Option<&str>, as_json: bool) -> ExitCode {
    let mut m = load::model(path);
    let Some(p) = m.project.take() else {
        return m.fail();
    };
    let g = m.geometry(&p);
    let all = bimowl_day::days(&p, &g, |i| room.is_none_or(|r| light::called(&p, i, r)));
    if as_json {
        println!("{}", json(&p, &all));
        return ExitCode::SUCCESS;
    }
    if all.is_empty() {
        let which = room.map_or("no room".into(), |r| format!("no room {r}"));
        println!(
            "light: {which} with a window to the open air\n  hint: `bimowl light {path} --day` lists those that have one"
        );
        return ExitCode::from(u8::from(room.is_some()));
    }
    println!("{}: daylight", p.name);
    for l in &p.levels {
        let here = |d: &&Day| p.elements[d.room].level == l.name;
        let mut here: Vec<&Day> = all.iter().filter(here).collect();
        if here.is_empty() {
            continue;
        }
        println!("{}", l.name);
        // the darkest come first where not all are told
        let n = here.len();
        if n > SHOWN {
            here.sort_by(|a, b| a.median().total_cmp(&b.median()));
        }
        for d in here.iter().take(SHOWN) {
            println!("  {}", line(&p, d));
            if room.is_some() && all.len() == 1 {
                let corner = light::corner(&p, &g, d.room);
                for row in light::map(&d.points, d.step, corner, 1) {
                    println!("  {row}");
                }
            }
        }
        if n > SHOWN {
            println!("  and {} more, all brighter", n - SHOWN);
        }
    }
    println!("{NOTE}");
    ExitCode::SUCCESS
}

const SUN_NOTE: &str = "note: a clear sky, by geometry: what stands, neighbours included, is in the way; no trees, no railings. Of a room the middle of each metre of its glass, 1.2 m up; of paving and pools the hours half of them have";

/// `12-21,03-21` in the order written.
fn dates(text: &str) -> Option<Vec<(u32, u32)>> {
    let one = |t: &str| {
        let (m, d) = t.split_once('-')?;
        let (m, d) = (m.parse().ok()?, d.parse().ok()?);
        ((1..=12).contains(&m) && (1..=31).contains(&d)).then_some((m, d))
    };
    text.split(',').map(|t| one(t.trim())).collect()
}

/// `bimowl light --sun`: hours of sun of each room, of paving and of pools.
pub fn sun(path: &str, room: Option<&str>, on: Option<&str>, as_json: bool) -> ExitCode {
    let Some(days) = on.map_or(Some(bimowl_homes::sun::DAYS.to_vec()), dates) else {
        eprintln!("bimowl light: --on takes days as month-day\n  hint: --on 03-21,06-21");
        return ExitCode::from(2);
    };
    let mut m = load::model(path);
    let Some(p) = m.project.take() else {
        return m.fail();
    };
    let g = m.geometry(&p);
    let wanted = |i| room.is_none_or(|r| light::called(&p, i, r));
    let Some(all) = bimowl_day::sun::rooms(&p, &g, &days, wanted) else {
        println!(
            "light: the model does not say where it stands\n  hint: site latitude 41.0 longitude 29.0 zone 3"
        );
        return ExitCode::from(1);
    };
    let grounds = match room {
        None => bimowl_day::sun::grounds(&p, &g, &days).unwrap_or_default(),
        Some(_) => Vec::new(),
    };
    let called: Vec<String> = days
        .iter()
        .map(|d| format!("{:02}-{:02}", d.0, d.1))
        .collect();
    if as_json {
        let hours = |v: Vec<f64>| {
            let v = called.iter().zip(v).map(|(d, h)| format!("\"{d}\":{h:.2}"));
            v.collect::<Vec<_>>().join(",")
        };
        let rooms = all.iter().map(|(i, s)| {
            let h = hours(s.iter().map(|x| x.hours).collect());
            format!("{{\"room\":\"{}\",{h}}}", p.elements[*i].id())
        });
        let rooms: Vec<String> = rooms.collect();
        let open = grounds.iter().map(|x| {
            let h = hours(x.days.iter().map(|d| d.0).collect());
            format!("{{\"name\":\"{}\",{h}}}", x.name)
        });
        let open: Vec<String> = open.collect();
        println!(
            "{{\"rooms\":[{}],\n\"open\":[{}]}}",
            rooms.join(",\n"),
            open.join(",\n")
        );
        return ExitCode::SUCCESS;
    }
    if all.is_empty() && room.is_some() {
        println!(
            "light: no room {} with a window to the open air\n  hint: `bimowl light {path} --sun` lists those that have one",
            room.unwrap_or_default()
        );
        return ExitCode::from(1);
    }
    println!("{}: hours of sun on {}", p.name, called.join(", "));
    let hours = |v: &[f64]| {
        let v: Vec<String> = v.iter().map(|h| format!("{h:.1}")).collect();
        v.join(", ")
    };
    for l in &p.levels {
        let here = |x: &&(usize, Vec<Sun>)| p.elements[x.0].level == l.name;
        let mut here: Vec<_> = all.iter().filter(here).collect();
        if here.is_empty() {
            continue;
        }
        println!("{}", l.name);
        let n = here.len();
        let sum = |x: &(usize, Vec<Sun>)| x.1.iter().map(|s| s.hours).sum::<f64>();
        if n > SHOWN {
            here.sort_by(|a, b| sum(a).total_cmp(&sum(b)));
        }
        for (i, s) in here.into_iter().take(SHOWN) {
            let h: Vec<f64> = s.iter().map(|x| x.hours).collect();
            println!(
                "  {} ({}): {}",
                p.elements[*i].name,
                usage(&p, *i),
                hours(&h)
            );
            if room.is_some() {
                s.iter()
                    .zip(&called)
                    .for_each(|(s, d)| println!("    {d}: {}", told(s)));
            }
        }
        if n > SHOWN {
            println!("  and {} more with more sun", n - SHOWN);
        }
    }
    for x in &grounds {
        let h: Vec<f64> = x.days.iter().map(|d| d.0).collect();
        println!("{}: {}", x.name, hours(&h));
    }
    println!("{SUN_NOTE}");
    ExitCode::SUCCESS
}

/// When the sun shines in on one day, and what keeps it out longest.
fn told(s: &Sun) -> String {
    let at = |m: u32| format!("{:02}:{:02}", m / 60, m % 60);
    let when: Vec<String> = s
        .when
        .iter()
        .map(|w| format!("{} to {}", at(w.0), at(w.1)))
        .collect();
    let when = if when.is_empty() {
        "none".to_string()
    } else {
        when.join(", ")
    };
    let lost = match &s.by {
        Some(by) => format!(", mostly {by} in the way"),
        None => String::new(),
    };
    format!(
        "{when}; its windows face the sun for {:.1} h{lost}",
        s.faces
    )
}

const YEAR_NOTE: &str = "note: a first estimate: the lamps of a room are all off while the sky makes half of it bright enough (`rule room light min`, else what its lamps make) and all on else; the light of a middling day of each month from `site sun`, 115 lumens a watt; the sun itself, blinds, and lamps that burn for nobody are not in it";

/// `bimowl light --year`: what the lamps take in a year, and what daylight saves of it.
pub fn year(path: &str, hours: Option<&str>, as_json: bool) -> ExitCode {
    use bimowl_day::lamps::{self, Lacks, Lamps};
    let read = |t: &str| {
        let (a, b) = t.split_once('-')?;
        let (a, b): (u32, u32) = (a.trim().parse().ok()?, b.trim().parse().ok()?);
        (a < b && b <= 24).then_some((a, b))
    };
    let Some((from, to)) = hours.map_or(Some(lamps::HOURS), read) else {
        eprintln!("bimowl light: --hours takes from and to o'clock\n  hint: --hours 8-18");
        return ExitCode::from(2);
    };
    let mut m = load::model(path);
    let Some(p) = m.project.take() else {
        return m.fail();
    };
    let g = m.geometry(&p);
    let mut all = match lamps::year(&p, &g, (from, to)) {
        Ok(all) => all,
        Err(lacks) => {
            println!(
                "light: {}",
                match lacks {
                    Lacks::Place =>
                        "the model does not say where it stands\n  hint: site latitude 41.0 longitude 29.0 zone 3",
                    Lacks::Sun =>
                        "nobody says how much sun the months have there\n  hint: site sun 50 70 115 145 185 200 215 190 150 100 60 45 (kWh/m2 on level ground, from January); `bimowl heat <weather>.epw` writes the line",
                    Lacks::Watts =>
                        "no lamp says what it takes\n  hint: type lamp light lumens 1200 watts 10",
                }
            );
            return ExitCode::from(1);
        }
    };
    let (takes, saves) = (
        all.iter().map(Lamps::all).sum::<f64>(),
        all.iter().map(Lamps::saved).sum::<f64>(),
    );
    if as_json {
        let months = |v: &[f64; 12]| {
            let v: Vec<String> = v.iter().map(|h| format!("{h:.1}")).collect();
            v.join(",")
        };
        let one = |r: &Lamps| {
            format!(
                "{{\"room\":\"{}\",\"watts\":{:.1},\"enough\":{:.0},\"asked\":{},\"percent\":{:.2},\"kwh\":{:.1},\"saved\":{:.1},\"bright\":[{}]}}",
                p.elements[r.room].id(),
                r.watts,
                r.enough,
                r.asked,
                r.percent,
                r.all(),
                r.saved(),
                months(&r.bright)
            )
        };
        let rooms: Vec<String> = all.iter().map(one).collect();
        println!(
            "{{\"hours\":[{from},{to}],\"kwh\":{takes:.1},\"saved\":{saves:.1},\"rooms\":[{}]}}",
            rooms.join(",\n")
        );
        return ExitCode::SUCCESS;
    }
    let part = |a: f64, b: f64| 100.0 * a / b.max(1e-9);
    println!(
        "{}: lamps of {} rooms take {takes:.0} kWh a year if they burn every day from {from} to {to} o'clock; daylight saves {saves:.0} of them, {:.0} %",
        p.name,
        all.len(),
        part(saves, takes)
    );
    all.sort_by(|a, b| b.all().total_cmp(&a.all()));
    for r in all.iter().take(SHOWN) {
        println!(
            "  {} ({}): {:.0} W, {:.0} kWh, {:.0} % saved; {:.0} lx are enough, half of it has {:.1} % of the light outside",
            p.elements[r.room].id(),
            usage(&p, r.room),
            r.watts,
            r.all(),
            part(r.saved(), r.all()),
            r.enough,
            r.percent
        );
    }
    if all.len() > SHOWN {
        println!(
            "  and {} more that take less (--json lists all)",
            all.len() - SHOWN
        );
    }
    let silent = all.iter().filter(|r| !r.asked).count();
    if silent > 0 {
        println!(
            "note: {silent} rooms have no `rule room light min`: as much as their own lamps make counts as enough there, however dim"
        );
    }
    println!("{YEAR_NOTE}");
    ExitCode::SUCCESS
}
