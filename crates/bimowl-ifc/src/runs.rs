// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Ducts, pipes and trays: segments with an axis per piece, their section in a property set of
//! the type, and one IfcDistributionSystem per medium and shaft (D-106).

use super::Ifc;
use super::step::{Ref, list, real, s};
use bimowl_core::math::Exact;
use bimowl_core::model::{Drain, DrainPart, Kind, Look, Point2, Project, Run, RunType, Section};
use bimowl_geom::{Geometry, Item, Prism, Profile, runs};
use bimowl_pipes::Medium;
use std::collections::{BTreeMap, BTreeSet};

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
        "manifold" => ("IFCPIPEFITTING", ".JUNCTION."),
        "tank" => ("IFCTANK", ".STORAGE."),
        "boiler" => ("IFCBOILER", ".WATER."),
        "cooler" => ("IFCUNITARYEQUIPMENT", ".SPLITSYSTEM."),
        "air-unit" => ("IFCUNITARYEQUIPMENT", ".AIRHANDLER."),
        "meter" => ("IFCFLOWMETER", ".WATERMETER."),
        "fuseboard" => ("IFCELECTRICDISTRIBUTIONBOARD", ".CONSUMERUNIT."),
        _ => (F, ".NOTDEFINED."),
    }
}

/// Pipes that were found: what is in them, where they begin and all that belongs to them.
pub(crate) type Found = (Medium, String, Vec<Ref>);

/// ObjectType of pipes no line of the model asks for.
pub(crate) const FOUND: &str = "FOUND";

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
        let axis = self.axis_context();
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

    /// The context of lines.
    fn axis_context(&mut self) -> Ref {
        if let Some(a) = self.axis {
            return a;
        }
        let of = self.context;
        let args = format!("'Axis','Model',*,*,*,*,{of},$,.GRAPH_VIEW.,$");
        let a = self.st.add("IFCGEOMETRICREPRESENTATIONSUBCONTEXT", &args);
        self.axis = Some(a);
        a
    }

    /// A part of the way of a roof's water: its body, and the line the water takes.
    pub(crate) fn way(&mut self, x: &Drain, it: &Item, base: f64) -> Ref {
        let ends = [0, 1].map(|i| self.p.grid.resolve(&x.ends[i]).unwrap_or_default());
        let wide = (self.p.types.drain.get(&x.drain_type)).map_or(0.0, |t| t.gutter.0);
        let out = x.side.map(Look::dir).unwrap_or_default();
        let off = |q: Point2| Point2::new(q.x + out.x * wide / 2.0, q.y + out.y * wide / 2.0);
        let z = |f: fn(f64, f64) -> f64, of: fn(&Prism) -> f64| {
            it.solids.iter().map(of).reduce(f).unwrap_or(base) - base
        };
        let (low, high) = (z(f64::min, |s| s.z0), z(f64::max, |s| s.z1));
        let line = match x.part {
            DrainPart::Gutter => vec![(off(ends[0]), low), (off(ends[1]), low)],
            DrainPart::Pipe => {
                let mut line = vec![(ends[0], low), (ends[0], high)];
                // under the eaves, or in the floor to a shaft
                if it.solids.len() > 1 {
                    line.push((x.side.map_or(ends[1], |_| off(ends[1])), high));
                }
                line
            }
            _ => vec![(ends[0], high), (ends[1], high)],
        };
        let solids: Vec<Ref> = (it.solids.iter())
            .map(|p| self.solid(p, &it.arcs, base))
            .collect();
        let args = format!("{},'Body','SweptSolid',{}", self.body, list(&solids));
        let body = self.st.add("IFCSHAPEREPRESENTATION", &args);
        let far = |a: &(Point2, f64), b: &(Point2, f64)| {
            (a.0.x - b.0.x).abs() + (a.0.y - b.0.y).abs() + (a.1 - b.1).abs() > 1.0
        };
        let args = if line.windows(2).all(|w| far(&w[0], &w[1])) {
            let context = self.axis_context();
            let line: Vec<Ref> = (line.iter())
                .map(|(q, z)| self.point3(q.x, q.y, *z))
                .collect();
            let line = self.st.add("IFCPOLYLINE", &list(&line));
            let args = format!("{context},'Axis','Curve3D',({line})");
            let axis = self.st.add("IFCSHAPEREPRESENTATION", &args);
            format!("$,$,({axis},{body})")
        } else {
            format!("$,$,({body})")
        };
        self.st.add("IFCPRODUCTDEFINITIONSHAPE", &args)
    }

    /// A cylinder from one point to another that is not over it.
    fn falling(&mut self, a: (Point2, f64), b: (Point2, f64), diameter: f64) -> Ref {
        let way = [b.0.x - a.0.x, b.0.y - a.0.y, b.1 - a.1];
        let long = way[0].hypotenuse(way[1]).hypotenuse(way[2]);
        let radius = diameter / 2.0;
        let center = Point2::new(0.0, 0.0);
        let round = self.profile(&Profile::Circle { center, radius }, &[]);
        let o = self.point3(a.0.x, a.0.y, a.1);
        let along = self
            .st
            .add("IFCDIRECTION", &list(way.map(|x| real(x / long))));
        let up = self.up();
        let at = format!("{o},{along},{up}");
        let at = self.st.add("IFCAXIS2PLACEMENT3D", &at);
        let args = format!("{round},{at},{up},{}", real(long));
        self.st.add("IFCEXTRUDEDAREASOLID", &args)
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

    /// Axis and round body of straight pieces, heights over the level.
    fn tubes(&mut self, lines: &[bimowl_pipes::Line], diameter: f64) -> Ref {
        let context = self.axis_context();
        let (mut axes, mut bodies) = (Vec::new(), Vec::new());
        for [(a, za), (b, zb)] in lines {
            let ends = [(a, za), (b, zb)].map(|(q, z)| self.point3(q.x, q.y, *z));
            axes.push(self.st.add("IFCPOLYLINE", &list(ends)));
            let r = diameter / 2.0;
            bodies.push(if a != b && za != zb {
                self.falling((*a, *za), (*b, *zb), 2.0 * r)
            } else if za == zb {
                let (dx, dy) = (b.x - a.x, b.y - a.y);
                let long = dx.hypotenuse(dy).max(1e-9);
                let (nx, ny) = (-dy / long * r, dx / long * r);
                let at = |q: &Point2, s: f64| Point2::new(q.x + s * nx, q.y + s * ny);
                self.tube(
                    &[at(a, -1.0), at(b, -1.0), at(b, 1.0), at(a, 1.0)],
                    *za,
                    2.0 * r,
                )
            } else {
                let profile = Profile::Circle {
                    center: *a,
                    radius: r,
                };
                let (z0, z1) = (*za, *zb);
                self.solid(&Prism { profile, z0, z1 }, &[], 0.0)
            });
        }
        let args = format!("{context},'Axis','Curve3D',{}", list(&axes));
        let axis = self.st.add("IFCSHAPEREPRESENTATION", &args);
        let args = format!("{},'Body','SweptSolid',{}", self.body, list(&bodies));
        let body = self.st.add("IFCSHAPEREPRESENTATION", &args);
        self.st
            .add("IFCPRODUCTDEFINITIONSHAPE", &format!("$,$,({axis},{body})"))
    }

    /// The pipes nobody wrote (D-224), with their types; what belongs to each boiler, itself first. Their
    /// ObjectType tells our own import that the model finds them again.
    pub(crate) fn heating(
        &mut self,
        g: &Geometry,
        contained: &mut [Vec<Ref>],
        products: &mut BTreeMap<String, Ref>,
    ) -> Vec<Found> {
        let p = self.p;
        let mut nets = bimowl_pipes::nets(p, g);
        nets.extend(bimowl_pipes::water(p, g));
        let mut out: Vec<Found> = Vec::new();
        for n in &nets {
            // several taps of a piece are one product
            let own = (n.source.piece().into_iter()).chain(n.fed.iter().map(|f| f.0));
            let own: BTreeSet<usize> = own.collect();
            let own = own.into_iter().map(|i| &p.elements[i]);
            let own = own.filter(|e| e.kind() == Kind::Piece);
            let own = own.filter_map(|e| products.get(e.id().as_str()).copied());
            out.push((n.medium, n.source.label(p), own.collect()));
        }
        let mut types: BTreeMap<String, (f64, Vec<Ref>)> = BTreeMap::new();
        let floors = bimowl_pipes::floors::parts(p, &bimowl_pipes::floors::floors(p, g));
        for x in bimowl_pipes::parts_of(p, &nets).into_iter().chain(floors) {
            let Some(li) = p.levels.iter().position(|l| l.name == x.level) else {
                continue;
            };
            let shape = self.tubes(&x.lines, x.diameter);
            let g = self.gid(x.id.as_str());
            let pl = self.placement(Some(self.storeys[li].1), 0.0);
            let name = x.id.as_str().rsplit('/').next().unwrap_or_default();
            let what = match x.medium {
                _ if x.id.as_str().ends_with(".floor") => "loops",
                Medium::Heating if x.back => "return",
                Medium::Heating => "flow",
                m => m.word(),
            };
            let args = format!(
                "{g},$,{},{},{},{pl},{shape},{},.RIGIDSEGMENT.",
                s(name),
                s(what),
                s(FOUND),
                s(x.id.as_str())
            );
            let r = self.st.add("IFCPIPESEGMENT", &args);
            products.insert(x.id.to_string(), r);
            contained[li].push(r);
            let of = types.entry(x.type_name).or_insert((x.diameter, Vec::new()));
            of.1.push(r);
            let from = x.source.label(p);
            // loops belong to the boiler that feeds their manifold
            let feeds = |n: &&bimowl_pipes::Net| {
                let at = x.source.piece();
                n.medium == x.medium && n.fed.iter().any(|f| Some(f.0) == at)
            };
            let from = nets.iter().find(feeds).map_or(from, |n| n.source.label(p));
            match out.iter_mut().find(|n| n.0 == x.medium && n.1 == from) {
                Some(n) => n.2.push(r),
                None => out.push((x.medium, from, vec![r])),
            }
        }
        for (name, (d, of)) in types {
            let args = format!(
                "'NominalDiameter',$,IFCPOSITIVELENGTHMEASURE({}),$",
                real(d)
            );
            let one = self.st.add("IFCPROPERTYSINGLEVALUE", &args);
            let g = self.gid(&format!("type/pipe/{name}/pset"));
            let args = format!("{g},$,'Pset_PipeSegmentTypeCommon',$,({one})");
            let set = self.st.add("IFCPROPERTYSET", &args);
            let g = self.gid(&format!("type/pipe/{name}"));
            let args = format!("{g},$,{},$,$,({set}),$,$,$,.RIGIDSEGMENT.", s(&name));
            let ty = self.st.add("IFCPIPESEGMENTTYPE", &args);
            self.wears("plastic", ty);
            let g = self.gid(&format!("rel/type/pipe/{name}"));
            let args = format!("{g},$,$,$,{},{ty}", list(&of));
            self.st.add("IFCRELDEFINESBYTYPE", &args);
        }
        out
    }

    /// The ducts of extract nobody wrote, with their types and a system for each shaft.
    pub(crate) fn extract(
        &mut self,
        g: &Geometry,
        contained: &mut [Vec<Ref>],
        products: &mut BTreeMap<String, Ref>,
    ) {
        let p = self.p;
        let mut types: BTreeMap<String, (f64, Vec<Ref>)> = BTreeMap::new();
        let mut systems: BTreeMap<(bool, usize), Vec<Ref>> = BTreeMap::new();
        for x in bimowl_air::parts(p, g) {
            let Some(li) = p.levels.iter().position(|l| l.name == x.level) else {
                continue;
            };
            let shape = self.tubes(&x.lines, x.diameter);
            let g = self.gid(x.id.as_str());
            let pl = self.placement(Some(self.storeys[li].1), 0.0);
            let name = x.id.as_str().rsplit('/').next().unwrap_or_default();
            let args = format!(
                "{g},$,{},'{}',{},{pl},{shape},{},.RIGIDSEGMENT.",
                s(name),
                if x.supply { "supply" } else { "extract" },
                s(FOUND),
                s(x.id.as_str())
            );
            let r = self.st.add("IFCDUCTSEGMENT", &args);
            products.insert(x.id.to_string(), r);
            contained[li].push(r);
            let of = types.entry(x.type_name).or_insert((x.diameter, Vec::new()));
            of.1.push(r);
            systems.entry((x.supply, x.shaft)).or_default().push(r);
        }
        for (name, (d, of)) in types {
            let args = format!(
                "'NominalDiameterOrWidth',$,IFCPOSITIVELENGTHMEASURE({}),$",
                real(d)
            );
            let one = self.st.add("IFCPROPERTYSINGLEVALUE", &args);
            let g = self.gid(&format!("type/duct/{name}/pset"));
            let args = format!("{g},$,'Pset_DuctSegmentTypeCommon',$,({one})");
            let set = self.st.add("IFCPROPERTYSET", &args);
            let g = self.gid(&format!("type/duct/{name}"));
            let args = format!("{g},$,{},$,$,({set}),$,$,$,.RIGIDSEGMENT.", s(&name));
            let ty = self.st.add("IFCDUCTSEGMENTTYPE", &args);
            self.wears("steel", ty);
            let g = self.gid(&format!("rel/type/duct/{name}"));
            let args = format!("{g},$,$,$,{},{ty}", list(&of));
            self.st.add("IFCRELDEFINESBYTYPE", &args);
        }
        for ((supply, shaft), of) in systems {
            let (word, sort) = match supply {
                true => ("supply", ".VENTILATION."),
                false => ("extract", ".EXHAUST."),
            };
            self.serve((word, &p.shafts[shaft].name), sort, &of);
        }
    }

    /// One system per medium and shaft, and one for each boiler, serving the building.
    pub(crate) fn systems(&mut self, products: &BTreeMap<String, Ref>, found: &[Found]) {
        for (medium, from, of) in found {
            let word = from.replace('/', ".");
            let sort = match medium {
                Medium::Heating => ".HEATING.",
                Medium::Cold => ".DOMESTICCOLDWATER.",
                Medium::Hot => ".DOMESTICHOTWATER.",
                Medium::Waste | Medium::Stack => ".WASTEWATER.",
            };
            self.serve((medium.word(), &word), sort, of);
        }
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
            self.serve((medium, shaft), system(medium), &of);
        }
    }

    fn serve(&mut self, (medium, shaft): (&str, &str), sort: &str, of: &[Ref]) {
        let name = match shaft {
            "" => medium.to_string(),
            _ => format!("{medium} {shaft}"),
        };
        let g = self.gid(&format!("system/{medium}/{shaft}"));
        let args = format!("{g},$,{},$,{},$,{}", s(&name), s(medium), sort);
        let x = self.st.add("IFCDISTRIBUTIONSYSTEM", &args);
        let g = self.gid(&format!("rel/system/{medium}/{shaft}"));
        let args = format!("{g},$,$,$,{},$,{x}", list(of));
        self.st.add("IFCRELASSIGNSTOGROUP", &args);
        let g = self.gid(&format!("rel/serves/{medium}/{shaft}"));
        let args = format!("{g},$,$,$,{x},({})", self.building);
        self.st.add("IFCRELSERVICESBUILDINGS", &args);
    }
}
