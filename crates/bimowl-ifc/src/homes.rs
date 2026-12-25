// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! One IfcZone for each home: its spaces, and its net, gross and balcony area.

use crate::Ifc;
use crate::step::{Ref, list, real, s};
use bimowl_geom::Geometry;
use bimowl_homes::{homes, measure};
use std::collections::BTreeMap;

impl Ifc<'_> {
    pub(crate) fn homes(&mut self, g: &Geometry, products: &BTreeMap<String, Ref>) {
        let all = homes(self.p, g);
        for (h, size) in all.iter().zip(measure(self.p, g, &all)) {
            let of: Vec<Ref> = h
                .rooms
                .iter()
                .chain(&h.open)
                .filter_map(|i| products.get(self.p.elements[*i].id().as_str()).copied())
                .collect();
            if of.is_empty() {
                continue;
            }
            let id = h.id();
            let text = |v: Option<String>| v.map_or("$".into(), |v| s(&v));
            let guid = self.gid(&format!("home/{id}"));
            let args = format!(
                "{guid},$,{},{},{},$",
                s(&id),
                text(h.mix.map(|_| h.plan())),
                text(h.kind.as_ref().map(|k| format!("type {k}")))
            );
            let zone = self.st.add("IFCZONE", &args);
            let guid = self.gid(&format!("rel/home/{id}"));
            let args = format!("{guid},$,$,$,{},$,{zone}", list(&of));
            self.st.add("IFCRELASSIGNSTOGROUP", &args);
            let mut areas = Vec::new();
            for (name, v) in [
                ("NetFloorArea", size.net),
                ("GrossFloorArea", size.gross),
                ("BalconyArea", size.open),
            ] {
                let v = real((v * 1e4).round() / 1e4);
                areas.push(
                    self.st
                        .add("IFCQUANTITYAREA", &format!("'{name}',$,$,{v},$")),
                );
            }
            let guid = self.gid(&format!("home/{id}/qto"));
            let args = format!("{guid},$,'Bimowl_HomeQuantities',$,$,{}", list(&areas));
            let q = self.st.add("IFCELEMENTQUANTITY", &args);
            let rel = format!("rel/qto/home/{id}");
            self.rel_many("IFCRELDEFINESBYPROPERTIES", &rel, &[zone], q);
        }
    }
}
