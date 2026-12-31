// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Input for [EnergyPlus](https://energyplus.net) 24.2: every heated room kept at its temperature by an ideal
//! source of heat, no plant, no cooling. Same assumptions as `bimowl heat --year`, so that both may be laid
//! side by side; whoever knows better changes them there.

use crate::{Beyond, Hole, Layer, Make, Model, Surface};
use bimowl_core::model::Project;
use bimowl_heat::{GROUND, Part, assumed::PEOPLE};
use std::fmt::Write;

pub const VERSION: &str = "24.2";
/// m²K/W of air at both faces of a wall, that a U-value has in it and a layer has not.
const FACES: f64 = 0.17;

/// One object: its kind, then its fields, one a line.
fn object(out: &mut String, kind: &str, fields: &[&str]) {
    let _ = write!(out, "{kind}");
    for f in fields {
        let _ = write!(out, ",\n  {f}");
    }
    out.push_str(";\n\n");
}

/// A name without what ends a field.
fn plain(s: &str) -> String {
    s.replace([',', ';', '!'], " ")
}

fn number(v: f64) -> String {
    let t = format!("{v:.4}");
    let t = t.trim_end_matches('0').trim_end_matches('.');
    if t == "-0" { "0".into() } else { t.to_string() }
}

fn corners(v: &[[f64; 3]]) -> Vec<String> {
    v.iter().flatten().map(|c| number(*c)).collect()
}

fn name_of(f: (usize, usize)) -> String {
    format!("face {}{}", f.0 + 1, ["a", "b"][f.1])
}

fn material(out: &mut String, l: &Layer) {
    match l {
        Layer::Solid {
            name,
            thick,
            conducts,
            weighs,
            holds,
        } => {
            let v = [*thick, *conducts, *weighs, *holds].map(number);
            object(
                out,
                "Material",
                &[&plain(name), "MediumRough", &v[0], &v[1], &v[2], &v[3]],
            );
        }
        Layer::Thin { name, resists } => {
            let r = format!("{resists:.5}");
            object(out, "Material:NoMass", &[&plain(name), "MediumRough", &r]);
        }
    }
}

fn layer_name(l: &Layer) -> &str {
    match l {
        Layer::Solid { name, .. } | Layer::Thin { name, .. } => name,
    }
}

fn construction(out: &mut String, m: &Make) {
    let mut names: Vec<String> = m.layers.iter().map(|l| plain(layer_name(l))).collect();
    if let Some(u) = m.u {
        let name = format!("{} by its U", plain(&m.name));
        let r = format!("{:.5}", (1.0 / u - FACES).max(0.001));
        object(out, "Material:NoMass", &[&name, "MediumRough", &r]);
        names = vec![name];
    }
    for turned in [false, true] {
        let title = made_of(m, turned);
        let mut f = vec![title.as_str()];
        match turned {
            false => f.extend(names.iter().map(String::as_str)),
            true => f.extend(names.iter().rev().map(String::as_str)),
        }
        object(out, "Construction", &f);
    }
}

fn made_of(m: &Make, turned: bool) -> String {
    format!("{}{}", plain(&m.name), if turned { " turned" } else { "" })
}

/// Of a window or door type in one place of the facade: named by U and sun, since panes of a type differ.
fn pane(h: &Hole) -> String {
    match h.sun {
        Some(sun) => format!("{} u {} g {sun:.2}", plain(&h.type_name), number(h.u)),
        None => format!("{} u {}", plain(&h.type_name), number(h.u)),
    }
}

fn panes(out: &mut String, m: &Model) {
    let mut seen: Vec<String> = Vec::new();
    for h in m.surfaces.iter().flat_map(|s| &s.holes) {
        let name = pane(h);
        if seen.contains(&name) {
            continue;
        }
        let of = format!("{name} pane");
        match h.sun {
            Some(sun) => {
                let sun = format!("{sun:.2}");
                object(
                    out,
                    "WindowMaterial:SimpleGlazingSystem",
                    &[&of, &number(h.u), &sun],
                );
            }
            None => {
                let r = format!("{:.5}", (1.0 / h.u - FACES).max(0.001));
                object(out, "Material:NoMass", &[&of, "MediumRough", &r]);
            }
        }
        object(out, "Construction", &[&name, &of]);
        seen.push(name);
    }
}

fn surface(out: &mut String, m: &Model, s: &Surface) {
    let kind = match s.part {
        Part::Roof if s.beyond == Beyond::Out => "Roof",
        Part::Roof => "Ceiling",
        Part::Floor | Part::Over => "Floor",
        _ => "Wall",
    };
    let name = name_of(s.face);
    let other = name_of((s.face.0, 1 - s.face.1));
    let (beyond, of) = match s.beyond {
        Beyond::Zone(_) => ("Surface", other.as_str()),
        Beyond::Out => ("Outdoors", ""),
        Beyond::Earth => ("Ground", ""),
        Beyond::Same => ("Adiabatic", ""),
    };
    let weather = if s.beyond == Beyond::Out {
        ("SunExposed", "WindExposed")
    } else {
        ("NoSun", "NoWind")
    };
    // layers are told from outside; the room on the outer side of a wall inside sees them turned
    let slab = matches!(kind, "Roof" | "Ceiling" | "Floor");
    let turned = match slab {
        true => kind == "Floor",
        false => matches!(s.beyond, Beyond::Zone(_) | Beyond::Same) && s.face.1 == 0,
    };
    let made = made_of(&m.makes[s.make], turned);
    let v = corners(&s.corners);
    let zone = plain(&m.zones[s.zone].id);
    let count = s.corners.len().to_string();
    let mut f = vec![
        name.as_str(),
        kind,
        &made,
        &zone,
        "",
        beyond,
        of,
        weather.0,
        weather.1,
        "autocalculate",
        &count,
    ];
    f.extend(v.iter().map(String::as_str));
    object(out, "BuildingSurface:Detailed", &f);
    for (i, h) in s.holes.iter().enumerate() {
        let kind = if h.sun.is_some() { "Window" } else { "Door" };
        let id = format!("{} {}", plain(&h.id), i + 1);
        let title = pane(h);
        let v = corners(&h.corners);
        let mut f = vec![
            id.as_str(),
            kind,
            &title,
            &name,
            "",
            "autocalculate",
            "",
            "1",
            "4",
        ];
        f.extend(v.iter().map(String::as_str));
        object(out, "FenestrationSurface:Detailed", &f);
    }
}

fn zone(out: &mut String, z: &crate::Zone) {
    let id = plain(&z.id);
    let of = |what: &str| format!("{id} {what}");
    object(
        out,
        "Zone",
        &[
            &id,
            "0",
            "0",
            "0",
            "0",
            "1",
            "1",
            "autocalculate",
            &number(z.volume),
        ],
    );
    let Some((warm, changes)) = z.warm else {
        return;
    };
    let watts = number(z.area * PEOPLE);
    object(
        out,
        "OtherEquipment",
        &[
            &of("people and lamps"),
            "None",
            &id,
            "always",
            "EquipmentLevel",
            &watts,
            "",
            "",
            "0",
            "0",
            "0",
        ],
    );
    object(
        out,
        "ZoneInfiltration:DesignFlowRate",
        &[
            &of("air"),
            &id,
            "always",
            "AirChanges/Hour",
            "",
            "",
            "",
            &number(changes),
            "1",
            "0",
            "0",
            "0",
        ],
    );
    let degrees = format!("{} C", number(warm));
    object(
        out,
        "ZoneControl:Thermostat",
        &[
            &of("thermostat"),
            &id,
            "only heating",
            "ThermostatSetpoint:SingleHeating",
            &degrees,
        ],
    );
    object(
        out,
        "ZoneHVAC:IdealLoadsAirSystem",
        &[&of("source"), "always", &of("inlet")],
    );
    object(
        out,
        "ZoneHVAC:EquipmentList",
        &[
            &of("equipment"),
            "SequentialLoad",
            "ZoneHVAC:IdealLoadsAirSystem",
            &of("source"),
            "1",
            "1",
        ],
    );
    object(
        out,
        "ZoneHVAC:EquipmentConnections",
        &[
            &id,
            &of("equipment"),
            &of("inlet"),
            "",
            &of("node"),
            &of("return"),
        ],
    );
}

/// The whole file.
pub fn write(p: &Project, m: &Model) -> String {
    let mut s = String::new();
    let out = &mut s;
    let _ = writeln!(
        out,
        "! {}: written by bimowl for EnergyPlus {VERSION}. Rooms kept warm by an ideal source, no plant and no cooling.\n! What is assumed: docs/HEAT.md of bimowl. Weather is given on the command line: energyplus -w <file>.epw <this>\n",
        plain(&p.name)
    );
    object(out, "Version", &[VERSION]);
    object(out, "Timestep", &["4"]);
    let north = p.site.place.map_or(0.0, |x| (-x.north).rem_euclid(360.0));
    object(
        out,
        "Building",
        &[
            &plain(&p.name),
            &number(north),
            "Suburbs",
            "0.04",
            "0.4",
            "FullExterior",
            "25",
            "6",
        ],
    );
    object(
        out,
        "SimulationControl",
        &["No", "No", "No", "No", "Yes", "No", "1"],
    );
    object(
        out,
        "RunPeriod",
        &[
            "year", "1", "1", "", "12", "31", "", "Monday", "No", "No", "No", "Yes", "Yes",
        ],
    );
    if let Some(at) = &p.site.place {
        let v = [at.latitude, at.longitude, at.zone()].map(number);
        object(
            out,
            "Site:Location",
            &[&plain(&p.name), &v[0], &v[1], &v[2], "0"],
        );
    }
    let ground = number(GROUND);
    object(
        out,
        "Site:GroundTemperature:BuildingSurface",
        &[ground.as_str(); 12],
    );
    object(
        out,
        "GlobalGeometryRules",
        &[
            "UpperLeftCorner",
            "Counterclockwise",
            "Relative",
            "Relative",
            "Relative",
        ],
    );
    for (name, v) in [("fraction", ("0", "1")), ("any", ("-100", "100"))] {
        object(out, "ScheduleTypeLimits", &[name, v.0, v.1, "Continuous"]);
    }
    object(out, "Schedule:Constant", &["always", "fraction", "1"]);
    object(out, "Schedule:Constant", &["only heating", "any", "1"]);
    let mut warm: Vec<f64> = m.zones.iter().filter_map(|z| Some(z.warm?.0)).collect();
    warm.sort_by(f64::total_cmp);
    warm.dedup();
    for t in warm.into_iter().map(number) {
        let name = format!("{t} C");
        let of = format!("{t} C by the hour");
        object(out, "Schedule:Constant", &[&of, "any", &t]);
        object(out, "ThermostatSetpoint:SingleHeating", &[&name, &of]);
    }
    let mut seen: Vec<&str> = Vec::new();
    for l in m
        .makes
        .iter()
        .filter(|x| x.u.is_none())
        .flat_map(|x| &x.layers)
    {
        if !seen.contains(&layer_name(l)) {
            seen.push(layer_name(l));
            material(out, l);
        }
    }
    for x in &m.makes {
        construction(out, x);
    }
    panes(out, m);
    for z in &m.zones {
        zone(out, z);
    }
    for x in &m.surfaces {
        surface(out, m, x);
    }
    object(out, "Output:Meter", &["Heating:EnergyTransfer", "Monthly"]);
    let what = "Zone Ideal Loads Zone Sensible Heating Energy";
    object(out, "Output:Variable", &["*", what, "RunPeriod"]);
    object(
        out,
        "Output:Table:SummaryReports",
        &[
            "AnnualBuildingUtilityPerformanceSummary",
            "InputVerificationandResultsSummary",
        ],
    );
    object(out, "OutputControl:Table:Style", &["Comma", "JtoKWH"]);
    s
}
