// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The same building as [gbXML](https://www.gbxml.org) 6.01, which many programs of building services read:
//! spaces, surfaces with openings, constructions and their layers.

use crate::{Beyond, Layer, Make, Model, Surface};
use bimowl_core::model::Project;
use bimowl_heat::{Part, assumed::PEOPLE};
use std::fmt::Write;

pub const VERSION: &str = "6.01";
/// m²K/W of air at both faces of a wall.
const FACES: f64 = 0.17;

fn plain(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn number(v: f64) -> String {
    let t = format!("{v:.4}");
    let t = t.trim_end_matches('0').trim_end_matches('.');
    if t == "-0" { "0".into() } else { t.to_string() }
}

fn polygon(out: &mut String, pad: &str, v: &[[f64; 3]]) {
    let _ = writeln!(out, "{pad}<PlanarGeometry><PolyLoop>");
    for q in v {
        let c = q
            .map(|c| format!("<Coordinate>{}</Coordinate>", number(c)))
            .concat();
        let _ = writeln!(out, "{pad}  <CartesianPoint>{c}</CartesianPoint>");
    }
    let _ = writeln!(out, "{pad}</PolyLoop></PlanarGeometry>");
}

/// Of a face between two rooms this side is written: the outer one of a wall comes second, the upper one of a slab.
fn told(s: &Surface) -> bool {
    let slab = matches!(s.part, Part::Roof | Part::Floor | Part::Over);
    !matches!(s.beyond, Beyond::Zone(_)) || s.face.1 == usize::from(!slab)
}

/// Whether its layers are told from inside to outside.
fn turned(s: &Surface) -> bool {
    match s.part {
        Part::Roof => false,
        Part::Floor | Part::Over => true,
        _ => s.beyond == Beyond::Same && s.face.1 == 0,
    }
}

fn kind(s: &Surface) -> &'static str {
    match (s.part, s.beyond) {
        (Part::Roof, Beyond::Out) => "Roof",
        (Part::Roof, Beyond::Earth) => "UndergroundCeiling",
        (Part::Roof, _) => "Ceiling",
        (Part::Over, _) => "RaisedFloor",
        (Part::Floor, Beyond::Earth) => "SlabOnGrade",
        (Part::Floor, _) => "InteriorFloor",
        (_, Beyond::Out) => "ExteriorWall",
        (_, Beyond::Earth) => "UndergroundWall",
        _ => "InteriorWall",
    }
}

fn surface(out: &mut String, n: usize, s: &Surface) {
    let _ = writeln!(
        out,
        "    <Surface id=\"surface-{n}\" surfaceType=\"{}\" constructionIdRef=\"construction-{}{}\" exposedToSun=\"{}\">",
        kind(s),
        s.make + 1,
        if turned(s) { "-turned" } else { "" },
        s.beyond == Beyond::Out
    );
    let _ = writeln!(
        out,
        "      <AdjacentSpaceId spaceIdRef=\"space-{}\"/>",
        s.zone + 1
    );
    if let Beyond::Zone(z) = s.beyond {
        let _ = writeln!(
            out,
            "      <AdjacentSpaceId spaceIdRef=\"space-{}\"/>",
            z + 1
        );
    }
    polygon(out, "      ", &s.corners);
    for (i, h) in s.holes.iter().enumerate() {
        let what = if h.sun.is_some() {
            "FixedWindow"
        } else {
            "NonSlidingDoor"
        };
        let _ = writeln!(
            out,
            "      <Opening id=\"opening-{n}-{}\" openingType=\"{what}\">\n        <Name>{}</Name>\n        <U-value unit=\"WPerSquareMeterK\">{}</U-value>",
            i + 1,
            plain(&h.id),
            number(h.u)
        );
        if let Some(sun) = h.sun {
            let _ = writeln!(
                out,
                "        <SolarHeatGainCoeff unit=\"Fraction\">{sun:.2}</SolarHeatGainCoeff>"
            );
        }
        polygon(out, "        ", &h.corners);
        out.push_str("      </Opening>\n");
    }
    out.push_str("    </Surface>\n");
}

fn name_of(l: &Layer) -> &str {
    match l {
        Layer::Solid { name, .. } | Layer::Thin { name, .. } => name,
    }
}

/// Makes with their layers; a layer is the place of its material, one list for all.
fn makes(out: &mut String, m: &Model) {
    let mut seen: Vec<Layer> = Vec::new();
    let by_u = |x: &Make| {
        x.u.map(|u| Layer::Thin {
            name: format!("{} by its U", x.name),
            resists: (1.0 / u - FACES).max(0.001),
        })
    };
    for (i, x) in m.makes.iter().enumerate() {
        let layers = by_u(x).map_or_else(|| x.layers.clone(), |l| vec![l]);
        let mut refs: Vec<usize> = Vec::new();
        for l in layers {
            let at = seen.iter().position(|s| name_of(s) == name_of(&l));
            refs.push(at.unwrap_or_else(|| {
                seen.push(l);
                seen.len() - 1
            }));
        }
        for (more, back) in [("", false), ("-turned", true)] {
            let _ = writeln!(out, "  <Construction id=\"construction-{}{more}\">", i + 1);
            let _ = writeln!(out, "    <Name>{}</Name>", plain(&x.name));
            if let Some(u) = x.u {
                let _ = writeln!(
                    out,
                    "    <U-value unit=\"WPerSquareMeterK\">{}</U-value>",
                    number(u)
                );
            }
            if back {
                refs.reverse();
            }
            for r in &refs {
                let _ = writeln!(out, "    <LayerId layerIdRef=\"layer-{}\"/>", r + 1);
            }
            out.push_str("  </Construction>\n");
        }
    }
    for i in 1..=seen.len() {
        let _ = writeln!(
            out,
            "  <Layer id=\"layer-{i}\"><MaterialId materialIdRef=\"material-{i}\"/></Layer>"
        );
    }
    for (i, l) in seen.iter().enumerate() {
        let _ = writeln!(
            out,
            "  <Material id=\"material-{}\">\n    <Name>{}</Name>",
            i + 1,
            plain(name_of(l))
        );
        match l {
            Layer::Solid {
                thick,
                conducts,
                weighs,
                holds,
                ..
            } => {
                let _ = writeln!(
                    out,
                    "    <R-value unit=\"SquareMeterKPerW\">{}</R-value>\n    <Thickness unit=\"Meters\">{}</Thickness>\n    <Conductivity unit=\"WPerMeterK\">{}</Conductivity>\n    <Density unit=\"KgPerCubicM\">{}</Density>\n    <SpecificHeat unit=\"JPerKgK\">{}</SpecificHeat>",
                    number(thick / conducts),
                    number(*thick),
                    number(*conducts),
                    number(*weighs),
                    number(*holds)
                );
            }
            Layer::Thin { resists, .. } => {
                let _ = writeln!(
                    out,
                    "    <R-value unit=\"SquareMeterKPerW\">{resists:.5}</R-value>"
                );
            }
        }
        out.push_str("  </Material>\n");
    }
}

/// The whole file.
pub fn write(p: &Project, m: &Model) -> String {
    let mut s = String::new();
    let out = &mut s;
    let _ = writeln!(
        out,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<gbXML xmlns=\"http://www.gbxml.org/schema\" temperatureUnit=\"C\" lengthUnit=\"Meters\" areaUnit=\"SquareMeters\" volumeUnit=\"CubicMeters\" useSIUnitsForResults=\"true\" version=\"{VERSION}\">\n  <Campus id=\"campus\">"
    );
    // the schema asks for a post code; nobody says one
    let at = p.site.place.map_or(String::new(), |x| {
        format!(
            "<Longitude>{}</Longitude><Latitude>{}</Latitude><CADModelAzimuth>{}</CADModelAzimuth>",
            number(x.longitude),
            number(x.latitude),
            number((-x.north).rem_euclid(360.0))
        )
    });
    let _ = writeln!(
        out,
        "    <Location><ZipcodeOrPostalCode>00000</ZipcodeOrPostalCode>{at}</Location>"
    );
    let area: f64 = m.zones.iter().map(|z| z.area).sum();
    let _ = writeln!(
        out,
        "    <Building id=\"building\" buildingType=\"Unknown\">\n      <Name>{}</Name>\n      <Area>{}</Area>",
        plain(&p.name),
        number(area)
    );
    for (i, z) in m.zones.iter().enumerate() {
        let what = if z.warm.is_some() {
            "Heated"
        } else {
            "Unconditioned"
        };
        let _ = writeln!(
            out,
            "      <Space id=\"space-{}\" conditionType=\"{what}\">\n        <Name>{}</Name>",
            i + 1,
            plain(&z.id)
        );
        if let Some((_, changes)) = z.warm {
            let _ = writeln!(
                out,
                "        <EquipPowerPerArea unit=\"WattPerSquareMeter\">{}</EquipPowerPerArea>\n        <AirChangesPerHour>{}</AirChangesPerHour>",
                number(PEOPLE),
                number(changes)
            );
        }
        let _ = writeln!(
            out,
            "        <Area>{}</Area>\n        <Volume>{}</Volume>\n      </Space>",
            number(z.area),
            number(z.volume)
        );
    }
    out.push_str("    </Building>\n");
    for (n, x) in m.surfaces.iter().filter(|x| told(x)).enumerate() {
        surface(out, n + 1, x);
    }
    out.push_str("  </Campus>\n");
    makes(out, m);
    out.push_str("</gbXML>\n");
    s
}
