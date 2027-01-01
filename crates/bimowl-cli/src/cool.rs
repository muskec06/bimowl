// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl heat --cool`: what each room people stay in needs cooled on a hot clear day, and when.

use crate::load;
use bimowl_core::model::Project;
use bimowl_heat::{Brings, COOLED, Cool, SWING, compass, unit};
use std::process::ExitCode;

/// So many rooms are told one by one, those that need most for their size if there are more.
const ROOMS: usize = 20;

fn brings(x: Brings) -> String {
    match x {
        Brings::Sun(f) => format!("sun through glass, {}", compass(f)),
        Brings::Faces => "sun on walls and roof".into(),
        Brings::Through => "warm air outside, through walls and glass".into(),
        Brings::People => "people, lamps and machines".into(),
        Brings::Air => "the air it changes".into(),
    }
}

fn json(p: &Project, hot: f64, all: &[Cool], sum: &[f64; 24]) -> String {
    let hours = |v: &[f64; 24]| v.map(|w| format!("{w:.0}")).join(",");
    let rooms = all.iter().map(|c| {
        let (hour, watts) = c.peak();
        let most = c.most.map_or("null".into(), |m| {
            format!("{{\"by\":\"{}\",\"W\":{:.0}}}", brings(m.0), m.1)
        });
        format!(
            "{{\"room\":\"{}\",\"m2\":{:.2},\"W\":{watts:.0},\"hour\":{hour},\"has\":{},\"unit\":\"{}\",\"most\":{most},\"hours\":[{}]}}",
            p.elements[c.room].id(),
            c.area,
            c.has.map_or("null".into(), |w| format!("{w:.0}")),
            unit(watts),
            hours(&c.hours)
        )
    });
    let (hour, watts) = bimowl_heat::peak(sum);
    format!(
        "{{\"outside\":{hot},\"inside\":{COOLED},\"rooms\":[{}],\"W\":{watts:.0},\"hour\":{hour},\"hours\":[{}]}}",
        rooms.collect::<Vec<_>>().join(",\n"),
        hours(sum)
    )
}

pub fn run(path: &str, as_json: bool) -> ExitCode {
    let mut m = load::model(path);
    let Some(p) = m.project.take() else {
        return m.fail();
    };
    let g = m.geometry(&p);
    let nets = bimowl_homes::nets(&p, &g, None);
    let e = bimowl_heat::envelope(&p, &g);
    let net = |i: usize| nets.get(&i).copied().unwrap_or(0.0);
    let (Some(hot), Some(all)) = (p.site.hot, bimowl_heat::cool(&p, &g, &e, net)) else {
        eprintln!(
            "bimowl heat: the model does not say how hot it gets, or where it is\n  hint: site hot 36 (degrees outside at three on the day cooling is sized for), site latitude 41.01 longitude 28.98"
        );
        return ExitCode::FAILURE;
    };
    if all.is_empty() {
        eprintln!(
            "bimowl heat: no rooms to cool\n  hint: write the rooms: space living within A/1 .. B/2"
        );
        return ExitCode::FAILURE;
    }
    let mut sum = [0.0; 24];
    for c in &all {
        sum.iter_mut().zip(c.hours).for_each(|(s, w)| *s += w);
    }
    if as_json {
        println!("{}", json(&p, hot, &all, &sum));
        return ExitCode::SUCCESS;
    }
    println!(
        "{}: what rooms people stay in need cooled to {COOLED} C on a clear day of {hot} C, a first estimate in W",
        p.name
    );
    let each = |c: &Cool| c.peak().1 / c.area.max(0.1);
    let mut shown: Vec<&Cool> = all.iter().collect();
    if shown.len() > ROOMS {
        shown.sort_by(|a, b| each(b).total_cmp(&each(a)));
        shown.truncate(ROOMS);
        println!(
            "  the {ROOMS} of {} rooms that need most for their size; all of them with --json",
            all.len()
        );
    }
    let id = |c: &Cool| p.elements[c.room].id().to_string();
    let wide = shown.iter().map(|c| id(c).len()).max().unwrap_or(0).max(8);
    println!(
        "  {:<wide$}{:>8}{:>7}{:>7}{:>7}{:>8}{:>14}  most by",
        "", "m2", "W", "W/m2", "at", "has", "a unit of"
    );
    for c in &shown {
        let (hour, watts) = c.peak();
        let most = c
            .most
            .map_or(String::new(), |x| format!("{} {:.0} W", brings(x.0), x.1));
        println!(
            "  {:<wide$}{:>8.1}{watts:>7.0}{:>7.0}{:>7}{:>8}{:>14}  {most}",
            id(c),
            c.area,
            each(c),
            format!("{hour}:00"),
            c.has.map_or("-".into(), |w| format!("{w:.0}")),
            unit(watts)
        );
    }
    let (hour, watts) = bimowl_heat::peak(&sum);
    let area: f64 = all.iter().map(|c| c.area).sum();
    println!(
        "  {:<wide$}{area:>8.1}{watts:>7.0}{:>7.0}{:>7}",
        "together",
        watts / area.max(0.1),
        format!("{hour}:00")
    );
    if let Some((m3, w, back)) = crate::heat::brought(&p, &g, hot, COOLED).filter(|_| hot > COOLED)
    {
        println!(
            "  air that ducts bring: {} m3/h, {w:.0} W more to cool it from {hot} to {COOLED} C{back}, by its unit and not in the rooms",
            bimowl_services::say(m3)
        );
    }
    println!(
        "note: hours by the sun, 12 when it stands highest; {SWING} C cooler at night; what glass lets in is what `g` of its type says, with curtains half drawn; up to a third more than EnergyPlus says, no moisture; baths, halls and stores are not cooled (docs/HEAT.md)"
    );
    ExitCode::SUCCESS
}
