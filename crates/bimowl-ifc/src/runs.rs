// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Ducts, pipes and trays: segments with an axis per piece, their section in a property set of
//! the type, and one IfcDistributionSystem per medium and shaft (D-106).

use super::Ifc;
use super::step::{Ref, list, real, s};
use bimowl_core::math::Exact;
use bimowl_core::model::{DrainPart, Kind, Point2, Project, Run, RunType, Section};
use bimowl_geom::{Item, Profile, runs};
use std::collections::BTreeMap;

/// Class and predefined type of a run.
pub(crate) fn class(kind: Kind) -> (&'static str, &'static str) {
    match kind {
        Kind::Duct => ("IFCDUCTSEGMENT", ".RIGIDSEGMENT."),
        Kind::Pipe => ("IFCPIPESEGMENT", ".RIGIDSEGMENT."),
        _ => ("IFCCABLECARRIERSEGMENT", ".CABLETRAYSEGMENT."),
    }
}

/// Class, predefined type and ObjectType of a part of the way of a roof's water.
pub(crate) fn rain(part: DrainPart) -> (&'static str, &'static str, &'static str) {
    match part {
        DrainPart::Gutter => ("IFCPIPESEGMENT", ".GUTTER.", "GUTTER"),
        DrainPart::Pipe => ("IFCPIPESEGMENT", ".RIGIDSEGMENT.", "DOWNPIPE"),
        DrainPart::Outlet => ("IFCWASTETERMINAL", ".ROOFDRAIN.", "ROOFDRAIN"),
        DrainPart::Overflow => ("IFCWASTETERMINAL", ".ROOFDRAIN.", "OVERFLOW"),
    }
}

/// Class and predefined type of a piece of furniture or sanitary ware.
pub(crate) fn piece(shape: &str) -> (&'static str, &'static str) {
    const F: &str = "IFCFURNITURE";
    const S: &str = "IFCSANITARYTERMINAL";
    match shape {
        "sofa" | "corner-sofa" => (F, ".SOFA."),
        "armchair" | "chair" | "office-chair" => (F, ".CHAIR."),
        "coffee-table" | "table" | "round-table" => (F, ".TABLE."),
        "desk" => (F, ".DESK."),
        "bed" => (F, ".BED."),
        "shelf" => (F, ".SHELF."),
        "toilet" => (S, ".TOILETPAN."),
        "basin" => (S, ".WASHHANDBASIN."),
        "bath" => (S, ".BATH."),
        "shower" => (S, ".SHOWER."),
        "radiator" => ("IFCSPACEHEATER", ".RADIATOR."),
        _ => (F, ".NOTDEFINED."),
    }
}

/// Predefined type of the system of a medium; our own import reads the word in ObjectType.
fn system(medium: &str) -> &'static str {
    match medium {
        "air" => ".VENTILATION.",
        "water" => ".WATERSUPPLY.",
        "power" => ".ELECTRICAL.",
        "drain" => ".DRAINAGE.",
        "rain" => ".STORMWATER.",
        "gas" => ".GAS.",
        "fire" => ".FIREPROTECTION.",
        _ => ".USERDEFINED.",
    }
}

fn of<'a>(p: &'a Project, r: &Run) -> Option<&'a RunType> {
    p.types.run.get(&(r.kind, r.run_type.clone()))
}

impl Ifc<'_> {
    /// Axis and body of a run on the storey at `base`; a round one is round here.
    pub(crate) fn run(&mut self, r: &Run, it: &Item, base: f64) -> Ref {
        let (p, one) = (self.p, it.solids.first());
        let (z0, z1) = one.map_or((base, base), |b| (b.z0 - base, b.z1 - base));
        let mid = (z0 + z1) / 2.0;
        let axis = match self.axis {
            Some(a) => a,
            None => {
                let of = self.context;
                let args = format!("'Axis','Model',*,*,*,*,{of},$,.GRAPH_VIEW.,$");
                let a = self.st.add("IFCGEOMETRICREPRESENTATIONSUBCONTEXT", &args);
                self.axis = Some(a);
                a
            }
        };
        let mut lines = Vec::new();
        for l in runs::lines(p, r) {
            let ends = [l.a, l.b].map(|q| self.point3(q.x, q.y, mid));
            lines.push(self.st.add("IFCPOLYLINE", &list(ends)));
        }
        let args = format!("{axis},'Axis','Curve3D',{}", list(&lines));
        let axis = self.st.add("IFCSHAPEREPRESENTATION", &args);
        let mut bodies = Vec::new();
        let round = match of(p, r).map(|t| &t.section) {
            Some(Section::Circle { diameter }) => Some(*diameter),
            _ => None,
        };
        for b in &it.solids {
            let plan = match &b.profile {
                Profile::Polygon { outer, .. } if outer.len() == 4 => outer,
                _ => continue,
            };
            bodies.push(match round {
                Some(d) => self.tube(plan, mid, d),
                None => self.solid(b, &[], base),
            });
        }
        let args = format!("{},'Body','SweptSolid',{}", self.body, list(&bodies));
        let body = self.st.add("IFCSHAPEREPRESENTATION", &args);
        let args = format!("$,$,({axis},{body})");
        self.st.add("IFCPRODUCTDEFINITIONSHAPE", &args)
    }

    /// A level cylinder in the middle of the box whose plan is `q`; its first side runs along.
    fn tube(&mut self, q: &[Point2], z: f64, diameter: f64) -> Ref {
        let from = Point2::new((q[0].x + q[3].x) / 2.0, (q[0].y + q[3].y) / 2.0);
        let (x, y) = (q[1].x - q[0].x, q[1].y - q[0].y);
        let long = x.hypotenuse(y).max(1e-9);
        let radius = diameter / 2.0;
        let center = Point2::new(0.0, 0.0);
        let round = self.profile(&Profile::Circle { center, radius }, &[]);
        let o = self.point3(from.x, from.y, z);
        let along = list([x / long, y / long, 0.0].map(real));
        let along = self.st.add("IFCDIRECTION", &along);
        let up = self.up();
        let at = format!("{o},{along},{up}");
        let at = self.st.add("IFCAXIS2PLACEMENT3D", &at);
        let args = format!("{round},{at},{up},{}", real(long));
        self.st.add("IFCEXTRUDEDAREASOLID", &args)
    }

    /// `HasPropertySets` of a run type: its section.
    pub(crate) fn section(&mut self, kind: Kind, name: &str) -> String {
        let Some(t) = self.p.types.run.get(&(kind, name.to_string())) else {
            return "$".into();
        };
        let round = matches!(t.section, Section::Circle { .. });
        let (w, h) = t.size();
        // the standard has no property for a square pipe or a round tray
        let (set, wide, high) = match (kind, round) {
            (Kind::Duct, _) => (
                "Pset_DuctSegmentTypeCommon",
                "NominalDiameterOrWidth",
                "NominalHeight",
            ),
            (Kind::Pipe, true) => ("Pset_PipeSegmentTypeCommon", "NominalDiameter", ""),
            (Kind::Tray, false) => (
                "Pset_CableCarrierSegmentTypeCableTraySegment",
                "NominalWidth",
                "NominalHeight",
            ),
            (_, true) => ("Bimowl_Section", "NominalDiameter", ""),
            _ => ("Bimowl_Section", "NominalWidth", "NominalHeight"),
        };
        let mut all = Vec::new();
        for (word, v) in [(wide, w), (high, h)] {
            if !word.is_empty() && !(round && word == "NominalHeight") {
                let args = format!("{},$,IFCPOSITIVELENGTHMEASURE({}),$", s(word), real(v));
                all.push(self.st.add("IFCPROPERTYSINGLEVALUE", &args));
            }
        }
        let g = self.gid(&format!("type/{kind}/{name}/pset"));
        let args = format!("{g},$,{},$,{}", s(set), list(&all));
        format!("({})", self.st.add("IFCPROPERTYSET", &args))
    }

    /// `HasPropertySets` of a gutter or a downpipe.
    pub(crate) fn rain_size(&mut self, name: &str, part: &str) -> String {
        let Some(t) = self.p.types.drain.get(name) else {
            return "$".into();
        };
        let (set, sizes) = match part {
            "OVERFLOW" => return "$".into(),
            "GUTTER" => (
                "Bimowl_Section",
                vec![("NominalWidth", t.gutter.0), ("NominalHeight", t.gutter.1)],
            ),
            "ROOFDRAIN" => ("Bimowl_Section", vec![("NominalDiameter", t.diameter)]),
            _ => (
                "Pset_PipeSegmentTypeCommon",
                vec![("NominalDiameter", t.diameter)],
            ),
        };
        let mut all = Vec::new();
        for (word, v) in sizes {
            let args = format!("{},$,IFCPOSITIVELENGTHMEASURE({}),$", s(word), real(v));
            all.push(self.st.add("IFCPROPERTYSINGLEVALUE", &args));
        }
        let g = self.gid(&format!("type/drain/{name}/{part}/pset"));
        let args = format!("{g},$,{},$,{}", s(set), list(&all));
        format!("({})", self.st.add("IFCPROPERTYSET", &args))
    }

    /// One system per medium and shaft, serving the building.
    pub(crate) fn systems(&mut self, products: &BTreeMap<String, Ref>) {
        let mut all: BTreeMap<(&str, &str), Vec<Ref>> = BTreeMap::new();
        for e in &self.p.elements {
            let bimowl_core::model::ElementData::Run(r) = &e.data else {
                continue;
            };
            let (Some(t), Some(&x)) = (of(self.p, r), products.get(e.id().as_str())) else {
                continue;
            };
            let from = r.shaft.as_deref().unwrap_or_default();
            all.entry((&t.medium, from)).or_default().push(x);
        }
        let drains = self.p.elements.iter().filter(|e| e.kind() == Kind::Drain);
        let rain: Vec<Ref> = drains
            .filter_map(|e| products.get(e.id().as_str()).copied())
            .collect();
        if !rain.is_empty() {
            all.entry(("rain", "")).or_default().extend(rain);
        }
        for ((medium, shaft), of) in all {
            let name = match shaft {
                "" => medium.to_string(),
                _ => format!("{medium} {shaft}"),
            };
            let g = self.gid(&format!("system/{medium}/{shaft}"));
            let args = format!("{g},$,{},$,{},$,{}", s(&name), s(medium), system(medium));
            let x = self.st.add("IFCDISTRIBUTIONSYSTEM", &args);
            let g = self.gid(&format!("rel/system/{medium}/{shaft}"));
            let args = format!("{g},$,$,$,{},$,{x}", list(&of));
            self.st.add("IFCRELASSIGNSTOGROUP", &args);
            let g = self.gid(&format!("rel/serves/{medium}/{shaft}"));
            let args = format!("{g},$,$,$,{x},({})", self.building);
            self.st.add("IFCRELSERVICESBUILDINGS", &args);
        }
    }
}
