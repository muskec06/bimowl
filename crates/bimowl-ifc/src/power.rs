// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Circuits, in a model with a board: a system for each board, made of a distribution circuit for each of
//! its circuits with the points, switches and machines that hang on it.

use super::Ifc;
use super::step::{Ref, list, s};
use bimowl_core::model::{Kind, Project};
use bimowl_geom::Geometry;
use bimowl_power::Sort;
use std::collections::{BTreeMap, HashMap};

/// Whether somebody wrote a board.
pub(crate) fn wired(p: &Project) -> bool {
    p.elements_of(Kind::Piece).any(|e| {
        let t = e.type_name().and_then(|t| p.types.piece(t));
        t.is_some_and(|t| t.shape == "fuseboard")
    })
}

impl Ifc<'_> {
    pub(crate) fn circuits(
        &mut self,
        g: &Geometry,
        points: &HashMap<String, Ref>,
        products: &BTreeMap<String, Ref>,
    ) {
        let p = self.p;
        if !wired(p) {
            return;
        }
        let f = bimowl_power::circuits(p, g);
        let product = |i: usize| products.get(&p.elements[i].id().to_string()).copied();
        for b in &f.boards {
            let mut parts = Vec::new();
            for c in &b.circuits {
                let key = format!("{}.{}", b.id, c.name);
                let own = c.points.iter().map(|i| &f.points[*i]);
                let switches = f.points.iter().filter(|x| {
                    c.sort == Sort::Lights && x.sort == "switch" && c.rooms.contains(&x.room)
                });
                let of = own.chain(switches).filter_map(|x| points.get(&x.id));
                let mut of: Vec<Ref> = of.copied().collect();
                // the machine itself, where nobody knows its point
                let machine = c.of.filter(|_| c.points.is_empty());
                of.extend(machine.and_then(product));
                if of.is_empty() {
                    continue;
                }
                let sort = match c.sort {
                    Sort::Lights => ".LIGHTING.",
                    _ => ".ELECTRICAL.",
                };
                let gid = self.gid(&format!("circuit/{key}"));
                let args = format!("{gid},$,{},$,{},$,{sort}", s(&c.name), s(c.sort.word()));
                let circuit = self.st.add("IFCDISTRIBUTIONCIRCUIT", &args);
                let gid = self.gid(&format!("rel/circuit/{key}"));
                let args = format!("{gid},$,$,$,{},$,{circuit}", list(&of));
                self.st.add("IFCRELASSIGNSTOGROUP", &args);
                parts.push(circuit);
            }
            if parts.is_empty() {
                continue;
            }
            let gid = self.gid(&format!("board/{}", b.id));
            let name = format!("board {}", b.id);
            let args = format!("{gid},$,{},$,'board',$,.ELECTRICAL.", s(&name));
            let system = self.st.add("IFCDISTRIBUTIONSYSTEM", &args);
            let gid = self.gid(&format!("rel/board/parts/{}", b.id));
            let args = format!("{gid},$,$,$,{system},{}", list(&parts));
            self.st.add("IFCRELAGGREGATES", &args);
            if let Some(board) = b.at.and_then(product) {
                let gid = self.gid(&format!("rel/board/{}", b.id));
                let args = format!("{gid},$,$,$,({board}),$,{system}");
                self.st.add("IFCRELASSIGNSTOGROUP", &args);
            }
            let gid = self.gid(&format!("rel/board/serves/{}", b.id));
            let args = format!("{gid},$,$,$,{system},({})", self.building);
            self.st.add("IFCRELSERVICESBUILDINGS", &args);
        }
    }
}
