// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Terraces: their walls, guards, steps and drives stand on the plot, not in a storey, and the
//! earth they move is a quantity of the plot. IFC4 has no class for earthworks and no word for a
//! wall that holds earth: such a wall is a user-defined one.

use crate::Ifc;
use crate::step::{Ref, list, real, s};
use bimowl_geom::site::Piece;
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
                Sort::Steps => (
                    "IFCSTAIR",
                    "$",
                    ".STRAIGHT_RUN_STAIR.",
                    "Bimowl_StepsQuantities",
                ),
                Sort::Drive => (
                    "IFCRAMP",
                    "$",
                    ".STRAIGHT_RUN_RAMP.",
                    "Bimowl_RampQuantities",
                ),
            };
            if x.pieces.is_empty() {
                continue; // read from another file, which has its shape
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
                Sort::Guard => "Pset_RailingCommon",
                Sort::Steps => "Pset_StairCommon",
                Sort::Drive => "Pset_RampCommon",
                _ => "Pset_WallCommon",
            };
            self.terraces.push((x.name.clone(), common, r));
            let q = own.q.iter().filter_map(|(m, v)| {
                Some(match m {
                    Measure::Length => ("IFCQUANTITYLENGTH", "Length", v * 1000.0),
                    Measure::Area => ("IFCQUANTITYAREA", "NetArea", *v),
                    Measure::Volume => ("IFCQUANTITYVOLUME", "NetVolume", *v),
                    Measure::Risers => ("IFCQUANTITYCOUNT", "NumberOfRiser", *v),
                    _ => return None,
                })
            });
            let q: Vec<Ref> = q
                .map(|(class, name, v)| {
                    let args = format!("{},$,$,{},$", s(name), real(v));
                    self.st.add(class, &args)
                })
                .collect();
            self.counted(set, &format!("site/{}", x.name), &q, r);
        }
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
}
