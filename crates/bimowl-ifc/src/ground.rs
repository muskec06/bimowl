// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Terraces: their walls, guards, steps and drives stand on the plot, not in a storey, and the
//! earth they move is a quantity of the plot. IFC4 has no class for earthworks and no word for a
//! wall that holds earth: such a wall is a user-defined one. Ground, streets, paving and pools are geographic
//! elements; neighbours, trees and the land around stay in the model.

use crate::Ifc;
use crate::step::{Ref, list, real, s};
use bimowl_geom::site::{self, Piece};
use bimowl_geom::terraces::Sort;
use bimowl_geom::{Geometry, Profile};
use bimowl_qto::{Measure, Takeoff};

/// Name of the quantity set of the plot; its quantities are called `terrace.1.cut`.
pub const EARTH: &str = "Bimowl_EarthQuantities";

impl Ifc<'_> {
    pub(crate) fn ground(&mut self, g: &Geometry, t: &Takeoff) {
        let (site, place) = self.site;
        let mut standing = Vec::new();
        let mut earth = Vec::new();
        let mut lamps = bimowl_geom::garden::lamps(self.p, &g.items).into_iter();
        for (x, own) in g.site.iter().zip(&t.site) {
            let volume = own.get(Measure::Volume).unwrap_or(0.0);
            let (class, object, sort, set) = match x.sort {
                Sort::Cut | Sort::Fill => {
                    let args = format!("{},$,$,{},$", s(&x.name), real(volume));
                    earth.push(self.st.add("IFCQUANTITYVOLUME", &args));
                    continue;
                }
                Sort::Wall => (
                    "IFCWALL",
                    "'RETAININGWALL'",
                    ".USERDEFINED.",
                    "Qto_WallBaseQuantities",
                ),
                Sort::Guard => (
                    "IFCRAILING",
                    "$",
                    ".GUARDRAIL.",
                    "Qto_RailingBaseQuantities",
                ),
                Sort::Fence => (
                    "IFCRAILING",
                    "'FENCE'",
                    ".USERDEFINED.",
                    "Qto_RailingBaseQuantities",
                ),
                Sort::Hedge | Sort::Bed | Sort::Tree => (
                    "IFCGEOGRAPHICELEMENT",
                    match x.sort {
                        Sort::Bed => "'BED'",
                        Sort::Tree => "'TREE'",
                        _ => "'HEDGE'",
                    },
                    ".USERDEFINED.",
                    "Bimowl_PlantingQuantities",
                ),
                Sort::Light => (
                    "IFCLIGHTFIXTURE",
                    "$",
                    ".POINTSOURCE.",
                    "Bimowl_LightQuantities",
                ),
                Sort::Steps => (
                    "IFCSTAIR",
                    "$",
                    ".STRAIGHT_RUN_STAIR.",
                    "Bimowl_StepsQuantities",
                ),
                Sort::Drive | Sort::Ramp => (
                    "IFCRAMP",
                    "$",
                    ".STRAIGHT_RUN_RAMP.",
                    "Bimowl_RampQuantities",
                ),
            };
            if x.pieces.is_empty() {
                continue;
            }
            let shape = match x.pieces.iter().all(|b| b.lean.is_none()) {
                true => {
                    let all = x.pieces.iter();
                    let all: Vec<Ref> = all.map(|b| self.solid(&b.solid, &[], 0.0)).collect();
                    self.bodies("SweptSolid", &all)
                }
                false => {
                    let all: Vec<Ref> = x.pieces.iter().map(|b| self.sloped(b)).collect();
                    self.bodies("Tessellation", &all)
                }
            };
            let pl = self.placement(Some(place), 0.0);
            let name = s(&x.name);
            let g = self.gid(&format!("site/{}", x.name));
            let r = self.st.add(
                class,
                &format!("{g},$,{name},$,{object},{pl},{shape},{name},{sort}"),
            );
            self.wears(&x.look, r);
            standing.push(r);
            let common = match x.sort {
                Sort::Guard | Sort::Fence => "Pset_RailingCommon",
                Sort::Steps => "Pset_StairCommon",
                Sort::Drive | Sort::Ramp => "Pset_RampCommon",
                _ => "Pset_WallCommon",
            };
            if !matches!(x.sort, Sort::Hedge | Sort::Bed | Sort::Light | Sort::Tree) {
                self.terraces.push((x.name.clone(), common, r));
            }
            let q = own.q.iter().filter_map(|(m, v)| {
                Some(match m {
                    Measure::Length => ("IFCQUANTITYLENGTH", "Length", v * 1000.0),
                    Measure::Area => ("IFCQUANTITYAREA", "NetArea", *v),
                    Measure::Volume => ("IFCQUANTITYVOLUME", "NetVolume", *v),
                    Measure::Risers => ("IFCQUANTITYCOUNT", "NumberOfRiser", *v),
                    Measure::Plants => ("IFCQUANTITYCOUNT", "Plants", *v),
                    _ => return None,
                })
            });
            let q: Vec<Ref> = q
                .map(|(class, name, v)| {
                    let args = format!("{},$,$,{},$", s(name), real(v));
                    self.st.add(class, &args)
                })
                .collect();
            let lit = match x.sort {
                Sort::Light => lamps.next(),
                _ => None,
            };
            match lit {
                Some(l) => self.shines(&x.name, l, r),
                // a tree is one piece; a set without a quantity is not IFC
                None if q.is_empty() => {}
                None => self.counted(set, &format!("site/{}", x.name), &q, r),
            }
        }
        standing.extend(self.land(g, place));
        if !standing.is_empty() {
            let g = self.gid("rel/contains/site");
            self.st.add(
                "IFCRELCONTAINEDINSPATIALSTRUCTURE",
                &format!("{g},$,$,$,{},{site}", list(&standing)),
            );
        }
        if !earth.is_empty() {
            self.counted(EARTH, "site", &earth, site);
        }
    }

    /// What a lamp of the garden gives and takes.
    fn shines(&mut self, name: &str, l: bimowl_geom::garden::Lit, of: Ref) {
        let mut all = Vec::new();
        if let Some(w) = &l.lamp {
            all.push(format!("'Lamp',$,IFCLABEL({}),$", s(w)));
        }
        let flux = real(l.lumens);
        all.push(format!("'LuminousFlux',$,IFCLUMINOUSFLUXMEASURE({flux}),$"));
        all.push(format!("'Power',$,IFCPOWERMEASURE({}),$", real(l.watts)));
        let all: Vec<Ref> = (all.iter())
            .map(|x| self.st.add("IFCPROPERTYSINGLEVALUE", x))
            .collect();
        let g = self.gid(&format!("site/{name}/lamp"));
        let set = format!("{g},$,'Bimowl_Lamp',$,{}", list(&all));
        let set = self.st.add("IFCPROPERTYSET", &set);
        let rel = format!("rel/lamp/site/{name}");
        self.rel_many("IFCRELDEFINESBYPROPERTIES", &rel, &[of], set);
    }

    /// A quantity set and the product it is of.
    fn counted(&mut self, set: &str, path: &str, q: &[Ref], of: Ref) {
        let g = self.gid(&format!("{path}/qto"));
        let r = self.st.add(
            "IFCELEMENTQUANTITY",
            &format!("{g},$,{},$,'BaseQuantities',{}", s(set), list(q)),
        );
        let rel = format!("rel/qto/{path}");
        self.rel_many("IFCRELDEFINESBYPROPERTIES", &rel, &[of], r);
    }

    /// A piece whose top, and perhaps its foot, is not level: by its faces.
    fn sloped(&mut self, b: &Piece) -> Ref {
        let ring = match &b.solid.profile {
            Profile::Polygon { outer, .. } => outer.clone(),
            Profile::Circle { .. } => Vec::new(),
        };
        let low = ring.iter().map(|q| [q.x, q.y, b.foot(*q)]);
        let high = ring.iter().map(|q| [q.x, q.y, b.top(*q)]);
        self.between(low.chain(high).collect())
    }

    fn land(&mut self, g: &Geometry, place: Ref) -> Vec<Ref> {
        let mut out = Vec::new();
        for b in site::land(self.p, g) {
            let level = Piece {
                solid: b.solid.clone(),
                lean: None,
                band: false,
            };
            let pieces = match b.pieces.is_empty() {
                true => vec![level],
                false => b.pieces.clone(),
            };
            let holed = |x: &Piece| matches!(&x.solid.profile, Profile::Polygon { holes, .. } if !holes.is_empty());
            let shape = if pieces.iter().all(|x| x.lean.is_none()) {
                let all: Vec<Ref> = pieces
                    .iter()
                    .map(|x| self.solid(&x.solid, &[], 0.0))
                    .collect();
                self.bodies("SweptSolid", &all)
            } else if pieces.iter().any(holed) {
                let top = b.solid.z1;
                let all: Vec<Ref> = pieces.iter().map(|x| self.clipped(x, top)).collect();
                self.bodies("Clipping", &all)
            } else {
                let all: Vec<Ref> = pieces.iter().map(|x| self.sloped(x)).collect();
                self.bodies("Tessellation", &all)
            };
            let pl = self.placement(Some(place), 0.0);
            let name = s(&b.name);
            let id = self.gid(&format!("site/{}", b.name));
            let first = b.name.split('.').next().unwrap_or_default();
            let (object, sort) = match first {
                "ground" | "court" => ("$".to_string(), ".TERRAIN."),
                w => (s(&w.to_uppercase()), ".USERDEFINED."),
            };
            let r = self.st.add(
                "IFCGEOGRAPHICELEMENT",
                &format!("{id},$,{name},$,{object},{pl},{shape},{name},{sort}"),
            );
            self.wears(&b.look, r);
            out.push(r);
        }
        out
    }

    /// A piece with holes under a plane that falls: an upright body up to `top`, cut off by it.
    fn clipped(&mut self, x: &Piece, top: f64) -> Ref {
        let mut solid = x.solid.clone();
        solid.z1 = top + 1.0;
        let body = self.solid(&solid, &[], 0.0);
        let (at, climb) = x.lean.unwrap_or_default();
        let point = list([at.x, at.y, x.solid.z1].map(real));
        let point = self.st.add("IFCCARTESIANPOINT", &point);
        let up = list([-climb.x, -climb.y, 1.0].map(real));
        let up = self.st.add("IFCDIRECTION", &up);
        let along = list([1.0, 0.0, climb.x].map(real));
        let along = self.st.add("IFCDIRECTION", &along);
        let axes = format!("{point},{up},{along}");
        let axes = self.st.add("IFCAXIS2PLACEMENT3D", &axes);
        let plane = self.st.add("IFCPLANE", &axes.to_string());
        let over = self.st.add("IFCHALFSPACESOLID", &format!("{plane},.F."));
        self.st.add(
            "IFCBOOLEANCLIPPINGRESULT",
            &format!(".DIFFERENCE.,{body},{over}"),
        )
    }
}
