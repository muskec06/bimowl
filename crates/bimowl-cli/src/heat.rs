// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl heat`: U-values of the envelope with their areas, what rooms need, and the pipes of the
//! radiators (docs/LANGUAGE.md, Heat).

use crate::load;
use bimowl_core::model::Project;
use bimowl_geom::Geometry;
use bimowl_heat::{Envelope, From, Heat, Need, envelope, limit, need};
use bimowl_homes::homes;
use std::process::ExitCode;

fn json(p: &Project, e: &Envelope) -> String {
    let lines = e.lines.iter().map(|l| {
        let (u, from) = match &l.u {
            Ok((u, from)) => (
                format!("{u:.3}"),
                match from {
                    From::Own => "type",
                    From::Layers => "layers",
                    From::Usual => "usual",
                }
                .to_string(),
            ),
            Err(word) => ("null".to_string(), format!("unknown: {word}")),
        };
        format!(
            "{{\"part\":\"{}\",\"type\":\"{}\",\"u\":{u},\"from\":\"{from}\",\"area\":{:.2},\"loss\":{:.2},\"max\":{}}}",
            l.part.name(),
            l.type_name,
            l.area,
            l.loss(),
            limit(p, l).map_or("null".into(), |m| m.to_string())
        )
    });
    let (area, loss) = e.sums();
    format!(
        "{{\"lines\":[{}],\"area\":{area:.2},\"loss\":{loss:.2},\"mean\":{}}}",
        lines.collect::<Vec<_>>().join(","),
        e.mean().map_or("null".into(), |m| format!("{m:.3}"))
    )
}

/// So many rooms are listed; of more only those that need most for their size.
const ROOMS: usize = 40;
const HUNGRY: usize = 20;
/// Rooms whose radiators do not fit.
const FITS: usize = 12;

/// Homes with what their rooms need, in W, and their m².
fn by_home(p: &Project, g: &Geometry, h: &Heat) -> Vec<(String, f64, f64)> {
    let all = homes(p, g);
    let sum = |rooms: &[usize]| {
        let of = h.rooms.iter().filter(|n| rooms.contains(&n.room));
        of.fold((0.0, 0.0), |(w, a), n| (w + n.watts(), a + n.area))
    };
    all.iter()
        .map(|x| {
            let (w, a) = sum(&x.rooms);
            (x.id(), w, a)
        })
        .filter(|x| x.1 > 0.0)
        .collect()
}

/// The warm floor of a room in JSON; nothing without one.
fn floor(n: &Need) -> String {
    n.floor.as_ref().map_or(String::new(), |f| {
        let asks = n.watts();
        let (metres, loops) = f.pipe();
        format!(
            ",\"floor\":{{\"area\":{:.2},\"every\":{},\"most_W\":{:.0},\"water_C\":{:.1},\"m\":{metres:.1},\"loops\":{loops}}}",
            f.area,
            f.every,
            f.watts(),
            f.water(asks)
        )
    })
}

fn rooms_json(
    p: &Project,
    homes: &[(String, f64, f64)],
    h: &Heat,
    air: Option<(f64, f64, String)>,
) -> String {
    let air = air.map_or(String::new(), |(m3, w, _)| {
        format!(",\"brought\":{{\"m3/h\":{m3:.0},\"watts\":{w:.0}}}")
    });
    let rooms = h.rooms.iter().map(|n| {
        let e = &p.elements[n.room];
        format!(
            "{{\"room\":\"{}\",\"inside\":{},\"area\":{:.2},\"volume\":{:.2},\"loss\":{:.2},\"outside\":{:.0},\"ground\":{:.0},\"unheated\":{:.0},\"air\":{:.0},\"watts\":{:.0},\"radiators\":{}{}}}",
            e.id(), n.inside, n.area, n.volume, n.loss, n.outside, n.ground, n.cold, n.air, n.watts(), n.has.map_or("null".into(), |w| format!("{w:.0}")), floor(n)
        )
    });
    let homes = homes
        .iter()
        .map(|(id, w, a)| format!("{{\"home\":\"{id}\",\"area\":{a:.2},\"watts\":{w:.0}}}"));
    format!(
        "{{\"at\":{},\"rooms\":[{}],\"homes\":[{}],\"watts\":{:.0}{air}}}",
        h.at,
        rooms.collect::<Vec<_>>().join(","),
        homes.collect::<Vec<_>>().join(","),
        h.watts()
    )
}

/// The air ducts bring from outside, m³ an hour and what it takes to have it at `inside` °C, and what
/// gets heat back: `, after L01/piece/plant.ahu gets 75 % back`.
pub fn brought(p: &Project, g: &Geometry, at: f64, inside: f64) -> Option<(f64, f64, String)> {
    let rooms = bimowl_services::rooms(p, g);
    let f = bimowl_services::fresh(p, g, &rooms, &bimowl_services::takes(p, g))?;
    let who = f.units.first().filter(|_| f.back > 0.0).map(|i| {
        let more = match f.units.len() {
            1 => "gets".to_string(),
            n => format!("and {} more get", n - 1),
        };
        format!(
            ", after {} {more} {:.0} % back",
            p.elements[*i].id(),
            f.back * 100.0
        )
    });
    Some((f.outside(), f.watts(at, inside), who.unwrap_or_default()))
}

fn by_room(p: &Project, g: &Geometry, e: &Envelope, as_json: bool) -> ExitCode {
    let Some(at) = p.site.cold else {
        eprintln!(
            "bimowl heat: the model does not say how cold it gets\n  hint: site cold -12 (degrees outside that heating is sized for there)"
        );
        return ExitCode::FAILURE;
    };
    let nets = bimowl_homes::nets(p, g, None);
    let mut h = need(p, g, e, at, |i| nets.get(&i).copied().unwrap_or(0.0));
    bimowl_heat::as_laid(&mut h, p, g);
    let homes = by_home(p, g, &h);
    if as_json {
        let air = brought(p, g, at, bimowl_heat::WARM);
        println!("{}", rooms_json(p, &homes, &h, air));
        return ExitCode::SUCCESS;
    }
    if h.rooms.is_empty() {
        eprintln!(
            "bimowl heat: no rooms to heat\n  hint: write the rooms: space living within A/1 .. B/2"
        );
        return ExitCode::FAILURE;
    }
    println!(
        "{}: what each room needs at {at} C outside, a first estimate in W",
        p.name
    );
    let each = |n: &Need| n.watts() / n.area.max(0.1);
    let mut shown: Vec<&Need> = h.rooms.iter().collect();
    if shown.len() > ROOMS {
        shown.sort_by(|a, b| each(b).total_cmp(&each(a)));
        shown.truncate(HUNGRY);
        println!(
            "  the {HUNGRY} of {} rooms that need most for their size; all of them with --json",
            h.rooms.len()
        );
    }
    let id = |n: &Need| p.elements[n.room].id().to_string();
    let wide = shown.iter().map(|n| id(n).len()).max().unwrap_or(0).max(8);
    // how much the radiators give, if there are any
    let any = h.rooms.iter().any(|n| n.gives().is_some());
    let has = |w: Option<f64>| match (any, w) {
        (false, _) => String::new(),
        (_, None) => format!("{:>8}", "-"),
        (_, Some(w)) => format!("{w:>8.0}"),
    };
    let word = if any {
        format!("{:>8}", "has")
    } else {
        String::new()
    };
    println!(
        "  {:<wide$}{:>4}{:>8}{:>9}{:>8}{:>10}{:>7}{:>8}{word}{:>7}  most by",
        "", "C", "m2", "outside", "ground", "unheated", "air", "all", "W/m2"
    );
    for n in &shown {
        let most = n.most.as_ref().map_or(String::new(), |m| {
            let share = 100.0 * m.2 / n.watts();
            format!("{} {} {share:.0} %", m.0.name(), m.1)
        });
        println!(
            "  {:<wide$}{:>4}{:>8.1}{:>9.0}{:>8.0}{:>10.0}{:>7.0}{:>8.0}{}{:>7.0}  {most}",
            id(n),
            n.inside,
            n.area,
            n.outside,
            n.ground,
            n.cold,
            n.air,
            n.watts(),
            has(n.gives()),
            each(n)
        );
    }
    let sum = |f: fn(&Need) -> f64| h.rooms.iter().map(f).sum::<f64>();
    let area = sum(|n| n.area);
    println!(
        "  {:<wide$}{:>4}{area:>8.1}{:>9.0}{:>8.0}{:>10.0}{:>7.0}{:>8.0}{}{:>7.0}",
        "all",
        "",
        sum(|n| n.outside),
        sum(|n| n.ground),
        sum(|n| n.cold),
        sum(|n| n.air),
        h.watts(),
        has(Some(h.rooms.iter().filter_map(Need::gives).sum())),
        h.watts() / area.max(0.1)
    );
    if let Some((m3, w, back)) = brought(p, g, at, bimowl_heat::WARM) {
        println!(
            "  air that ducts bring: {} m3/h, {w:.0} W more to warm it to {} C{back}, by its unit and not by radiators",
            bimowl_services::say(m3),
            bimowl_heat::WARM
        );
        if back.is_empty() {
            println!(
                "  hint: a unit gets most of it back: type piece AHU shape air-unit size 1800x900 height 1500 air {:.0} recovers 75 percent, furnish plant: AHU on north",
                (m3 / 50.0).ceil() * 50.0
            );
        }
    }
    for n in &h.rooms {
        if let Some(f) = &n.floor {
            // the floor first, radiators give the rest
            let asks = n.watts();
            let (metres, loops) = f.pipe();
            let many = if loops == 1 { "" } else { "s" };
            println!(
                "  {}: warm floor of {:.1} m2, pipes every {:.0}: {:.0} W/m2 with water of {:.0} C ({:.0} at most), {metres:.0} m in {loops} loop{many}",
                id(n),
                f.area,
                f.every,
                (asks / f.area.max(0.1)).min(f.most()),
                f.water(asks),
                f.most()
            );
        }
    }
    // which radiators would fit
    let fits = bimowl_heat::fits(p, g, &h);
    for x in fits.iter().take(FITS) {
        let has = match x.has {
            Some(w) if w > x.needs => format!("{:.1} times what it needs", w / x.needs),
            Some(w) => format!("{:.0} W too little", x.needs - w),
            None => "no radiator".to_string(),
        };
        println!("  {}: {has}: {}", p.elements[x.room].id(), x.would);
    }
    if fits.len() > FITS {
        println!("  and {} more rooms", fits.len() - FITS);
    }
    if !fits.is_empty() {
        println!(
            "note: W as the types have them; water of 55 degrees gives about half of what one of 75 does, and nothing is added for heating up"
        );
    }
    if homes.len() > 1 {
        let mut homes = homes;
        homes.sort_by(|a, b| b.1.total_cmp(&a.1));
        let of = |x: &(String, f64, f64)| format!("{} {:.1} kW", x.0, x.1 / 1000.0);
        let first: Vec<String> = homes.iter().take(5).map(of).collect();
        println!("  homes: {}, most: {}", homes.len(), first.join(", "));
    }
    println!(
        "note: {:.1} W/K through the envelope, as in `bimowl heat`; the ground counts {} C, rooms nobody heats halfway, air {} volumes an hour",
        sum(|n| n.loss),
        bimowl_heat::GROUND,
        bimowl_heat::AIR
    );
    let mut types = p.elements.iter().filter_map(|e| e.type_name());
    if let Some(t) = types.find(|t| matches!(p.types.heats(t), Some((_, false)))) {
        println!(
            "note: {t} counts as usual for its size with water of 75 degrees\n  hint: `watts 1900` on its type, as its maker says for the water you have"
        );
    }
    let all = e.lines.iter().chain(&e.between).chain(&e.beside);
    let unknown: Vec<&bimowl_heat::Line> = all.filter(|l| l.u.is_err()).collect();
    if let Some(Err(word)) = unknown.first().map(|l| &l.u) {
        println!(
            "note: what is lost through {} is missing: nobody knows what {word} conducts\n  hint: conducts {word} 0.04 (W/mK), or `u` on the type",
            unknown[0].type_name
        );
    }
    ExitCode::SUCCESS
}

pub fn run(path: &str, rooms: bool, as_json: bool) -> ExitCode {
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    let g = loaded.geometry(p);
    let e = envelope(p, &g);
    if rooms {
        return by_room(p, &g, &e, as_json);
    }
    if as_json {
        println!("{}", json(p, &e));
        return ExitCode::SUCCESS;
    }
    let Some(mean) = e.mean() else {
        eprintln!(
            "bimowl heat: no wall, floor or roof between a room and outside\n  hint: write the rooms: space living within A/1 .. B/2"
        );
        return ExitCode::FAILURE;
    };
    let (area, loss) = e.sums();
    println!(
        "{}: what the envelope lets through, a first estimate (no certificate)",
        p.name
    );
    println!(
        "  {:<19}{:<12}{:>8}{:>10}{:>9}{:>7}",
        "", "type", "U W/m2K", "m2", "W/K", "share"
    );
    for l in &e.lines {
        let (u, note) = match &l.u {
            Ok((u, From::Usual)) => (format!("{u:.2}"), "  usual, not known"),
            Ok((u, _)) => (format!("{u:.2}"), ""),
            Err(_) => ("?".into(), "  not in the sum"),
        };
        let max = match (limit(p, l), &l.u) {
            (Some(m), Ok((u, _))) if *u > m + 0.005 => format!("  over {m}"),
            (Some(m), _) => format!("  max {m}"),
            _ => String::new(),
        };
        let share = format!("{:.0} %", 100.0 * l.loss() / loss.max(1e-9));
        println!(
            "  {:<19}{:<12}{u:>8}{:>10.1}{:>9.1}{share:>7}{max}{note}",
            l.part.name(),
            l.type_name,
            l.area,
            l.loss()
        );
    }
    println!(
        "  {:<19}{:<12}{mean:>8.2}{area:>10.1}{loss:>9.1}",
        "all", ""
    );
    let counted = bimowl_heat::counted(p, &e);
    if !counted.is_empty() {
        println!("  counted in W/mK: {}", counted.join(", "));
    }
    let mut unknown: Vec<&str> = (e.lines.iter())
        .filter_map(|l| l.u.as_ref().err().map(String::as_str))
        .collect();
    unknown.sort_unstable();
    unknown.dedup();
    for w in unknown {
        println!(
            "note: nobody knows what {w} conducts\n  hint: conducts {w} 0.04 (W/mK), or `u` on the type"
        );
    }
    if let Some(l) = (e.lines.iter()).find(|l| matches!(l.u, Ok((_, From::Usual)))) {
        println!(
            "note: {} {} has no U-value of its own\n  hint: `u 1.1` on its type, as its maker says",
            l.part.name(),
            l.type_name
        );
    }
    if p.heat.is_empty() {
        println!(
            "note: no limits\n  hint: `rules tr` and the zone of the place, site climate 3; or rule heat wall max 0.4"
        );
    }
    if !e.cold.is_empty() {
        println!("note: not heated and left out: {}", e.cold.join(", "));
    }
    if e.open > 1.0 {
        let of = |(i, up, m2): &(usize, bool, f64)| {
            let side = if *up { "over" } else { "under" };
            format!("{side} {} ({m2:.0} m2)", p.elements[*i].id())
        };
        let mut all: Vec<_> = e.gaps.iter().filter(|x| x.2 > 0.5).collect();
        all.sort_by(|a, b| b.2.total_cmp(&a.2));
        let mut said: Vec<String> = all.iter().take(4).map(|x| of(x)).collect();
        if all.len() > 4 {
            said.push(format!("{} more", all.len() - 4));
        }
        println!(
            "note: no slab {}\n  hint: over a stair or a void a room of its own, `space stair within …` on the level above, or it has no roof",
            said.join(", ")
        );
    }
    ExitCode::SUCCESS
}

/// `bimowl heat --damp`: whether water gathers inside outer walls and roofs.
pub fn damp(path: &str, as_json: bool) -> ExitCode {
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    let g = loaded.geometry(p);
    let all = bimowl_heat::damp(p, &envelope(p, &g));
    if as_json {
        let one = |d: &bimowl_heat::Damp| {
            let wet = match &d.wet {
                Err(w) => format!("\"unknown\":\"{w}\""),
                Ok(None) => "\"gathers\":0".into(),
                Ok(Some(w)) => format!(
                    "\"gathers\":{:.3},\"days\":{:.1},\"most\":{},\"between\":[\"{}\",\"{}\"]",
                    w.gathers,
                    w.days.min(9999.0),
                    w.most,
                    w.between[0],
                    w.between[1]
                ),
            };
            format!(
                "{{\"part\":\"{}\",\"type\":\"{}\",\"face\":{},{wet}}}",
                d.part.name(),
                d.type_name,
                d.face.map_or("null".into(), |t| format!("{t:.1}"))
            )
        };
        let rows: Vec<String> = all.iter().map(one).collect();
        println!("[{}]", rows.join(","));
        return ExitCode::SUCCESS;
    }
    if all.is_empty() {
        eprintln!(
            "bimowl heat: no wall or roof between a room and outside\n  hint: write the rooms: space living within A/1 .. B/2"
        );
        return ExitCode::FAILURE;
    }
    println!(
        "{}: water that gathers inside in 90 cold days, kg/m2, and whether 90 warm ones dry it, a first look (Glaser)",
        p.name
    );
    for d in &all {
        let said = match &d.wet {
            Err(w) => format!("nobody knows how vapour gets through {w}"),
            Ok(None) => "stays dry inside it".into(),
            Ok(Some(w)) => {
                let at = match w.between[0] == w.between[1] {
                    true => format!("in the {}", w.between[0]),
                    false => format!("between {} and {}", w.between[0], w.between[1]),
                };
                let fine = match (w.gathers <= w.most, w.days <= bimowl_heat::DAYS) {
                    (true, true) => "",
                    (_, false) => "  too long",
                    (false, _) => "  too much",
                };
                let dry = match w.days {
                    d if d <= 365.0 => format!("dry again after {d:.0} days"),
                    _ => "never dry again".into(),
                };
                format!(
                    "{:.2} gathers {at} (max {:.1}), {dry}{fine}",
                    w.gathers, w.most
                )
            }
        };
        let cold = match d.face {
            Some(t) if d.cold() => {
                format!(
                    "; its inner face has {t:.0} C on a day of -5: mould from {} down",
                    bimowl_heat::MOULD
                )
            }
            _ => String::new(),
        };
        println!("  {:<19}{:<12}{said}{cold}", d.part.name(), d.type_name);
    }
    if let Some(Err(w)) = all.iter().map(|d| &d.wet).find(|w| w.is_err()) {
        println!("  hint: vapour {w} 10 (mu), or vapour {w} sd 100 (metres of air)");
    }
    println!(
        "note: rooms of 20 C and half full of vapour; baths, pools, rain and gaps in a foil are not in it"
    );
    ExitCode::SUCCESS
}

/// `bimowl heat --pipes`
/// What stands behind the pipes of a heating: boiler, tank and vessel.
fn behind(p: &Project, x: &bimowl_plant::Plant) {
    use bimowl_plant::HOURS;
    let kw = |w: f64| format!("{:.1} kW", w / 1000.0);
    let cold = match (x.coldest, p.site.cold) {
        (Some(w), Some(at)) => format!("{} for its rooms at {at} C outside", kw(w)),
        _ => "what its rooms need nobody knows (`site cold -12`)".into(),
    };
    let hot = match x.persons {
        0 => String::new(),
        n => format!(
            "; hot water for {n} persons: {} as it runs, or a tank of {} ({} l each a day) with {} in {HOURS} hours",
            kw(x.runs()),
            x.tank_name(),
            x.each,
            kw(x.warms())
        ),
    };
    let air = match x.air > 0.0 {
        true => format!(" and {} for the air that ducts bring", kw(x.air)),
        false => String::new(),
    };
    println!("  boiler: {cold}{air}{hot}");
    match (x.vessel(), x.vessel_name()) {
        (Some(v), Some(name)) => println!(
            "  vessel: {name} with {:.1} bar before filling, for {:.0} l of water up to {:.1} m over it",
            v.bar, x.water, x.high
        ),
        _ => println!(
            "  vessel: none for {:.0} m of water over it with a valve of 3 bar: heat the upper levels by a loop of their own",
            x.high
        ),
    }
}

/// How many of what a boiler feeds are manifolds.
fn manifolds(p: &Project, n: &bimowl_pipes::Net) -> usize {
    let is = |i: usize| {
        let t = p.elements[i].type_name().and_then(|t| p.types.piece(t));
        t.is_some_and(|t| t.shape == "manifold")
    };
    n.fed.iter().filter(|f| is(f.0)).count()
}

/// The loops of warm floors by manifold.
fn loops(p: &Project, g: &bimowl_geom::Geometry) {
    let f = bimowl_pipes::floors::floors(p, g);
    for (m, _) in &f.ways {
        let its = || f.loops.iter().filter(|l| l.manifold == *m);
        let all: Vec<f64> = its().map(bimowl_pipes::floors::Loop::metres).collect();
        let Some(most) = all.iter().copied().reduce(f64::max) else {
            println!("{}: no floor for a loop", p.elements[*m].id());
            continue;
        };
        let mut rooms: Vec<usize> = its().map(|l| l.room).collect();
        rooms.dedup();
        let names: Vec<&str> = rooms.iter().map(|r| p.elements[*r].name.as_str()).collect();
        println!(
            "{}: {} loop{} of a warm floor in {}, {:.0} m of 16x2 with the ways to them, the longest {most:.0} m",
            p.elements[*m].id(),
            all.len(),
            if all.len() == 1 { "" } else { "s" },
            names.join(", "),
            all.iter().sum::<f64>()
        );
        let flow: f64 = its().map(bimowl_pipes::floors::Loop::flow).sum();
        let asks = its().map(bimowl_pipes::floors::Loop::asks);
        println!(
            "  pump of its own, behind a valve that mixes: {:.2} m3/h at {:.0} kPa",
            flow / bimowl_pipes::press::DENSITY * 3600.0,
            asks.fold(0.0, f64::max) / 1000.0
        );
        let far = its().filter(|l| l.lead.is_none()).count();
        if far > 0 {
            println!("  no way to {far} of them");
        }
        if most > bimowl_pipes::floors::LONGEST + 0.5 {
            println!(
                "  longer than {:.0} m: a manifold nearer to it",
                bimowl_pipes::floors::LONGEST
            );
        }
    }
}

/// Cold water as input for EPANET in `to`, hot in `<to>-hot.inp` beside it.
pub fn epanet(path: &str, to: &str) -> ExitCode {
    use bimowl_pipes::Medium;
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    let g = loaded.geometry(p);
    let nets = bimowl_pipes::water(p, &g);
    let stem = to.strip_suffix(".inp").unwrap_or(to);
    let mut any = false;
    for (medium, name) in [
        (Medium::Cold, to.to_string()),
        (Medium::Hot, format!("{stem}-hot.inp")),
    ] {
        let Some((text, taps)) = bimowl_epanet::file(p, &nets, medium) else {
            continue;
        };
        if let Err(e) = std::fs::write(&name, text) {
            eprintln!("bimowl heat: cannot write {name}: {e}");
            return ExitCode::from(1);
        }
        println!(
            "wrote {name}: {} water to {taps} taps (docs/PIPES.md)",
            medium.word()
        );
        any = true;
    }
    if !any {
        eprintln!(
            "bimowl heat: no fresh water is found\n  hint: furnish laundry: meter on north, boiler on east"
        );
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}

/// The cold water a building keeps, and what the fullest of its tanks presses on the floor.
fn cold(p: &Project, k: &bimowl_plant::Kept) {
    let each = match k.persons {
        0 => String::new(),
        n => format!(" for {n} persons, {:.0} l each", k.litres() / n as f64),
    };
    let asked = k.least.filter(|_| k.persons > 0);
    let asked = asked.map_or(String::new(), |l| format!(" (the rule: {l:.0})"));
    let presses = k.tanks.iter().filter_map(|(i, l)| {
        let t = p.types.piece(p.elements[*i].type_name()?)?;
        Some(l * 9.81e-3 / (t.width * t.depth / 1e6))
    });
    let most = presses.fold(0.0, f64::max);
    let on = match k.tanks.len() {
        0 => "; no `tank` stands anywhere".to_string(),
        _ => format!("; a full one presses {most:.1} kN/m2 on what is under it"),
    };
    let many = if k.tanks.len() == 1 { "" } else { "s" };
    println!(
        "cold water kept: {:.0} l in {} tank{many}{each}{asked}{on}",
        k.litres(),
        k.tanks.len()
    );
}

pub fn pipes(path: &str, json: bool) -> ExitCode {
    use bimowl_pipes::{COOLS, FALL, Medium, RUNS, SPEED, nets, water};
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    let g = loaded.geometry(p);
    let (mut all, taps) = (nets(p, &g), water(p, &g));
    let plants = bimowl_plant::plants(p, &g, &all, &taps);
    all.extend(taps);
    let id = |i: usize| p.elements[i].id().to_string();
    let sizes = |n: &bimowl_pipes::Net, on: Option<&str>| -> Vec<(String, f64)> {
        let m = n.metres(on).into_iter();
        m.map(|(k, v)| (n.medium.name(k), v)).collect()
    };
    if json {
        let floors = bimowl_pipes::floors::floors(p, &g);
        let each = all.iter().map(|n| {
            let list = |v: Vec<(String, f64)>| {
                let v = v.iter().map(|(s, m)| format!("\"{s}\":{m:.2}"));
                v.collect::<Vec<_>>().join(",")
            };
            let levels = n.levels.iter().map(|l| {
                let m = list(sizes(n, Some(&l.level)));
                format!("{{\"level\":\"{}\",\"m\":{{{m}}},\"holes\":{}}}", l.level, l.holes)
            });
            let fed = n.fed.iter();
            let fed = fed.map(|(i, d)| format!("\"{}\":{:.2}", id(*i), d / 1000.0));
            let lost = n.lost.iter().map(|i| format!("\"{}\"", id(*i)));
            let (from, load, to) = match n.medium {
                Medium::Heating => ("boiler", format!("\"watts\":{:.0}", n.watts), "radiators"),
                Medium::Waste | Medium::Stack => {
                    ("to", format!("\"units\":{:.1}", n.watts), "points")
                }
                _ => ("from", format!("\"l/s\":{:.2}", n.watts), "taps"),
            };
            let pump = bimowl_pipes::press::ways(n).first().map(|w| {
                let flow = bimowl_pipes::press::cubic(n.watts);
                let (kpa, pipes) = (w.all() / 1000.0, w.pipes / 1000.0);
                format!(
                    ",\"pump\":{{\"m3/h\":{flow:.3},\"kPa\":{kpa:.2},\"pipes_kPa\":{pipes:.2},\"to\":\"{}\"}}",
                    id(w.to)
                )
            });
            let tap = bimowl_pipes::press::taps(p, n).first().map(|t| {
                let (all, pipes) = (t.all() / 1000.0, t.pipes / 1000.0);
                format!(
                    ",\"asks\":{{\"kPa\":{all:.2},\"pipes_kPa\":{pipes:.2},\"height_m\":{:.2},\"to\":\"{}\"}}",
                    t.high,
                    id(t.to)
                )
            });
            let mut pump = pump.or(tap).unwrap_or_default();
            let of = |x: &&bimowl_plant::Plant| n.source.piece() == Some(x.boiler);
            if n.medium == Medium::Heating
                && let Some(x) = plants.iter().find(of)
            {
                let num = |v: Option<f64>| v.map_or("null".into(), |v| format!("{v:.1}"));
                let v = x.vessel();
                pump += &format!(
                    ",\"plant\":{{\"coldest_W\":{},\"air_W\":{:.0},\"persons\":{},\"hot_l\":{},\"runs_W\":{:.0},\"tank_W\":{:.0},\"water_l\":{:.1},\"high_m\":{:.2},\"vessel_l\":{},\"vessel_bar\":{}}}",
                    num(x.coldest),
                    x.air,
                    x.persons,
                    x.hot(),
                    x.runs(),
                    x.warms(),
                    x.water,
                    x.high,
                    num(v.map(|v| v.litres)),
                    num(v.map(|v| v.bar))
                );
            }
            let warm = floors.ways.iter().map(|w| w.0);
            let warm = warm.filter(|m| n.fed.iter().any(|f| f.0 == *m)).map(|m| {
                let its = || floors.loops.iter().filter(|l| l.manifold == m);
                let long = its().map(bimowl_pipes::floors::Loop::metres);
                format!(
                    "{{\"manifold\":\"{}\",\"loops\":{},\"m\":{:.2},\"longest\":{:.2}}}",
                    id(m),
                    its().count(),
                    long.clone().sum::<f64>(),
                    long.fold(0.0, f64::max)
                )
            });
            let warm: Vec<String> = warm.collect();
            if !warm.is_empty() {
                pump += &format!(",\"floors\":[{}]", warm.join(","));
            }
            format!(
                "{{\"medium\":\"{}\",\"{from}\":\"{}\",{load}{pump},\"m\":{{{}}},\"levels\":[{}],\"{to}\":{{{}}},\"lost\":[{}]}}",
                n.medium.word(),
                n.source.label(p),
                list(sizes(n, None)),
                levels.collect::<Vec<_>>().join(","),
                fed.collect::<Vec<_>>().join(","),
                lost.collect::<Vec<_>>().join(",")
            )
        });
        println!("[{}]", each.collect::<Vec<_>>().join(","));
        return ExitCode::SUCCESS;
    }
    if let Some(k) = bimowl_plant::kept(p, &g) {
        cold(p, &k);
    }
    if all.is_empty() {
        println!(
            "pipes: nothing feeds the radiators or taps\n  hint: furnish laundry: boiler on east, meter on north"
        );
        return ExitCode::SUCCESS;
    }
    let say = |v: Vec<(String, f64)>| {
        let v = v.iter().map(|(s, m)| format!("{s} {m:.1} m"));
        v.collect::<Vec<_>>().join(", ")
    };
    const SHOWN: usize = 12;
    for n in all.iter().take(SHOWN) {
        let from = n.source.label(p);
        if n.medium == Medium::Stack {
            let size = n.risers.iter().map(|r| r.size(n.medium)).max();
            let tall = n.risers.iter().map(|r| r.height).sum::<f64>() / 1000.0;
            let on = n.onto.map_or(String::new(), |k| {
                format!(" on in shaft {}", p.shafts[k].name)
            });
            println!(
                "stack in {from}: {}, {:.1} units, {tall:.1} m with its vent, from {}{on}",
                n.medium.name(size.unwrap_or(0)),
                n.watts,
                n.risers.first().map_or("", |r| &r.from)
            );
            continue;
        }
        let many = if n.fed.len() == 1 { "" } else { "s" };
        let what = match n.medium {
            Medium::Heating => "radiator",
            Medium::Waste | Medium::Stack => "point",
            _ => "tap",
        };
        let mut count = format!("{} {what}{many}", n.fed.len());
        let some = manifolds(p, n);
        if some > 0 {
            let s = |k: usize| if k == 1 { "" } else { "s" };
            let rest = n.fed.len() - some;
            count = format!("{rest} radiator{} and {some} manifold{}", s(rest), s(some));
        }
        match n.medium {
            Medium::Heating => println!("{from}: {:.1} kW to {count}", n.watts / 1000.0),
            Medium::Waste => println!("waste water to {from}: {count}, {:.1} units", n.watts),
            m => println!(
                "{} water from {from}: {count}, {:.2} l/s in all",
                m.word(),
                n.watts
            ),
        }
        for l in &n.levels {
            let holes = match l.holes {
                0 => String::new(),
                1 => "; through 1 wall without a door".to_string(),
                k => format!("; through {k} walls without a door"),
            };
            // under the lowest level nobody looks
            let hangs = p.levels.first().is_none_or(|x| x.name != l.level);
            let under = bimowl_pipes::least(p, n, l).filter(|_| hangs);
            let under = under.map_or(String::new(), |mm| format!("; {mm:.0} mm under the slab"));
            println!(
                "  {}: {}{under}{holes}",
                l.level,
                say(sizes(n, Some(&l.level)))
            );
        }
        if let (Some(a), Some(b)) = (n.risers.first(), n.risers.last()) {
            let most = n.risers.iter().map(|r| r.size(n.medium)).max();
            let tall = n.risers.iter().map(|r| r.height).sum::<f64>() / 1000.0;
            println!(
                "  riser {}..{}: {}, {tall:.1} m high",
                a.from,
                b.to,
                n.medium.name(most.unwrap_or(0))
            );
        }
        println!("  in all: {}", say(sizes(n, None)));
        for (has, k, m) in n.thin() {
            println!(
                "  too thin for what joins it: {m:.1} m of {} that stand become {}",
                n.medium.name(has),
                n.medium.name(k)
            );
        }
        let of = if n.medium == Medium::Heating {
            " of flow"
        } else {
            ""
        };
        let mut far: Vec<(usize, f64)> = n.fed.clone();
        far.sort_by(|a, b| b.1.total_cmp(&a.1));
        if let Some((i, long)) = far.first() {
            // waste falls all the way: which of them to bring nearer
            let next = far.iter().skip(1).filter(|_| n.medium == Medium::Waste);
            let next = next.take(3).map(|(i, long)| {
                let name = p.elements[*i].name.as_str();
                format!(", {name} {:.1}", long / 1000.0)
            });
            let next: String = next.collect();
            println!("  farthest: {}, {:.1} m{of}{next}", id(*i), long / 1000.0);
        }
        if let Some(w) = bimowl_pipes::press::ways(n).first() {
            println!(
                "  pump: {:.2} m3/h at {:.0} kPa; {:.1} kPa of them in the pipes to {} and back, the way that takes most",
                bimowl_pipes::press::cubic(n.watts),
                w.all() / 1000.0,
                w.pipes / 1000.0,
                id(w.to)
            );
        }
        let of = |x: &&bimowl_plant::Plant| n.source.piece() == Some(x.boiler);
        if n.medium == Medium::Heating
            && let Some(x) = plants.iter().find(of)
        {
            behind(p, x);
        }
        if let Some(t) = bimowl_pipes::press::taps(p, n).first() {
            use bimowl_pipes::press::{HEATER, METER, TAP};
            let kpa = |pa: f64| pa / 1000.0;
            let (hot, piece) = (n.medium == Medium::Hot, n.source.piece().is_some());
            let (what, own) = match (piece, hot) {
                (false, _) => (" in the shaft at each level", 0.0),
                (_, true) => (" before the boiler", HEATER),
                (_, false) => (" before the meter", METER),
            };
            println!(
                "  asks for {:.0} kPa{what}: {:.0} in the pipes to {}, {:.0} for {:.1} m of height, {:.0} before the tap{}",
                kpa(t.all() + own),
                kpa(t.pipes),
                id(t.to),
                kpa(t.all() - t.pipes - TAP),
                t.high,
                kpa(TAP),
                match piece {
                    true => format!(", {:.0} in what it begins at", kpa(own)),
                    false => String::new(),
                }
            );
        }
        for x in bimowl_pipes::steep(p, &g, n) {
            println!(
                "  {}: {} falls {:.0} mm and needs {:.0} mm under the slab, {}",
                x.level,
                id(x.who),
                FALL * x.far,
                x.needs,
                x.there()
            );
        }
        for i in n.lost.iter().take(4) {
            println!("  no way to {}", id(*i));
        }
        if n.lost.len() > 4 {
            println!("  no way to {} more", n.lost.len() - 4);
        }
    }
    loops(p, &g);
    // what covers them
    let mut pipes_on_top: Vec<f64> = Vec::new();
    let bare: std::collections::BTreeSet<_> = (all.iter())
        .filter(|n| n.source.piece().is_some())
        .flat_map(|n| bimowl_pipes::bare(p, &g, n))
        .map(|(level, slab, mm)| {
            pipes_on_top.push(mm);
            format!("{level}: slab {slab} has no layer of {mm:.0} mm on top to take them")
        })
        .collect();
    for x in bare.iter().take(6) {
        println!("  {x}");
    }
    if !bare.is_empty() {
        let most = pipes_on_top.iter().fold(0.0, |a: f64, x| a.max(*x));
        println!("  hint: type slab … layers screed {most:.0}, concrete 200");
    }
    for x in bimowl_pipes::crossed(p, &bimowl_pipes::parts_of(p, &all)) {
        if x.under > 0 {
            let has = match x.has {
                Some(mm) if mm + 0.5 < x.deep => format!(
                    ", but its slab has {mm:.0} on top of the core: screed of {:.0} there, or another way",
                    (x.deep / 10.0).ceil() * 10.0
                ),
                _ => String::new(),
            };
            println!(
                "  {}: one pipe goes under another in {} places, down to {:.0} mm{has}",
                x.level, x.under, x.deep
            );
        }
        for (a, b, at) in x.touch.iter().take(3) {
            println!(
                "  {}: {} and {} touch in {} where one comes up; no fault, whoever lays them bends one",
                x.level,
                a.word(),
                b.word(),
                crate::room_at(p, &g, &x.level, *at).unwrap_or_else(|| "a wall".into())
            );
        }
        if x.touch.len() > 3 {
            println!("  {}: and in {} more places", x.level, x.touch.len() - 3);
        }
    }
    // one ceiling hides what else is there too
    let drops = bimowl_ceilings::drops(&bimowl_ceilings::over(p, &g));
    for x in all
        .iter()
        .flat_map(|n| bimowl_pipes::seen(p, &g, n))
        .take(6)
    {
        println!(
            "  {}: {:.1} m of waste under its slab{} are seen in {}: {}",
            x.level,
            x.long / 1000.0,
            x.from
                .map_or(String::new(), |r| format!(", from {},", id(r))),
            id(x.room),
            bimowl_pipes::cover(
                p,
                &g,
                x.room,
                drops.get(&x.room).map_or(x.needs, |d| d.0.max(x.needs)),
                drops.get(&x.room).and_then(|d| d.1)
            )
        );
    }
    for (room, drop, needs) in all
        .iter()
        .flat_map(|n| bimowl_pipes::loose(p, &g, n))
        .filter(|(room, drop, _)| drops.get(room).is_none_or(|d| *drop > d.0))
        .take(4)
    {
        println!(
            "  {}: its ceiling hangs {drop:.0}, the waste over it needs {needs:.0}",
            id(room)
        );
    }
    if all.len() > SHOWN {
        println!("  and {} more; all of them with --json", all.len() - SHOWN);
    }
    if all.iter().any(|n| n.medium == Medium::Heating) {
        println!(
            "note: metres of flow and return together, on the floor and in risers; sized for water that cools {COOLS} degrees and runs {SPEED} m/s at most, a first estimate; what supply air needs to be warmed is not in it"
        );
    }
    if all.iter().any(|n| n.medium == Medium::Waste) {
        println!(
            "note: waste hangs under the slab, not in its layers, and falls {:.0} mm on a metre; a stack has one size from its foot to {:.0} mm over the roof, its own vent; sizes as handbooks quote EN 12056-2",
            FALL * 1000.0,
            bimowl_pipes::OUT
        );
    }
    if all
        .iter()
        .any(|n| matches!(n.medium, Medium::Cold | Medium::Hot))
    {
        println!(
            "note: water runs {RUNS:.0} m/s at most where not all taps are open at once; pressures are a first estimate (docs/PIPES.md)"
        );
    }
    ExitCode::SUCCESS
}
