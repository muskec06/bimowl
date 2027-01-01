// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What the common property sets say: `Status` of the elements of a building that is worked on (D-184),
//! in the state after EXISTING or NEW, in the state before EXISTING or DEMOLISH; and what the envelope
//! lets through (D-207).

use crate::Ifc;
use crate::elements::{Sort, footing};
use crate::step::{Ref, s};
use bimowl_changes::works::Works;
use bimowl_core::model::{self, Element, Kind};
use std::collections::BTreeMap;

impl Ifc<'_> {
    /// The status of each element, in the order of the project; empty if nothing stood before.
    pub(crate) fn statuses(&self, w: Option<&Works>) -> Vec<&'static str> {
        let Some(w) = w else { return Vec::new() };
        let (share, word) = match self.p.works.as_deref() {
            Some(model::Works::After(_)) => (&w.down, "DEMOLISH"),
            _ => (&w.new, "NEW"),
        };
        // what is cut into goes on standing
        let of = |v: &f64| if *v < 1.0 { "EXISTING" } else { word };
        share.iter().map(of).collect()
    }

    /// The property set with the status of an element, if its class has one.
    fn status_set(&self, e: &Element) -> Option<&'static str> {
        let t = &self.p.types;
        Some(match e.kind() {
            Kind::Wall => "Pset_WallCommon",
            Kind::Slab => "Pset_SlabCommon",
            Kind::Column => "Pset_ColumnCommon",
            Kind::Beam => "Pset_BeamCommon",
            Kind::Door => "Pset_DoorCommon",
            Kind::Window => "Pset_WindowCommon",
            Kind::Stair => "Pset_StairCommon",
            Kind::Ramp => "Pset_RampCommon",
            Kind::Railing => "Pset_RailingCommon",
            Kind::Lift => "Pset_TransportElementCommon",
            Kind::Footing => match footing(self.p, e.type_name()) {
                Sort::Raft => "Pset_SlabCommon",
                _ => "Pset_FootingCommon",
            },
            Kind::Duct => "Pset_DuctSegmentTypeCommon",
            Kind::Pipe | Kind::Drain => "Pset_PipeSegmentTypeCommon",
            Kind::Tray => "Pset_CableCarrierSegmentTypeCommon",
            Kind::Piece => match crate::runs::piece(t.piece(e.type_name()?)?.shape).0 {
                "IFCSPACEHEATER" => "Pset_SpaceHeaterTypeCommon",
                "IFCPIPEFITTING" => "Pset_PipeFittingTypeCommon",
                "IFCTANK" => "Pset_TankTypeCommon",
                "IFCBOILER" => "Pset_BoilerTypeCommon",
                "IFCUNITARYEQUIPMENT" => "Pset_UnitaryEquipmentTypeCommon",
                "IFCFLOWMETER" => "Pset_FlowMeterTypeCommon",
                "IFCELECTRICDISTRIBUTIONBOARD" => "Pset_ElectricDistributionBoardTypeCommon",
                "IFCSANITARYTERMINAL" => "Pset_SanitaryTerminalTypeCommon",
                _ => "Pset_FurnitureTypeCommon",
            },
            Kind::Space | Kind::Opening | Kind::Parking | Kind::Cable | Kind::Lamp => return None,
        })
    }

    /// One property set for all elements of a class, status and U-value (`lets`). Columns bear as well (D-093).
    pub(crate) fn work(
        &mut self,
        w: Option<&Works>,
        lets: &[Option<f64>],
        products: &BTreeMap<String, Ref>,
    ) {
        let mut sets: BTreeMap<(&str, &str, [String; 6]), Vec<Ref>> = BTreeMap::new();
        // parts of terraces: those in the works come down in the state before, or are new in that after
        if let Some(w) = w {
            let (down, word) = match self.p.works.as_deref() {
                Some(model::Works::After(_)) => (true, "DEMOLISH"),
                _ => (false, "NEW"),
            };
            for (name, set, r) in &self.terraces {
                let mut done = w.t.site.iter().filter(|x| x.down == down);
                let status = match done.any(|x| x.name == *name) {
                    true => word,
                    false => "EXISTING",
                };
                sets.entry((set, status, Default::default()))
                    .or_default()
                    .push(*r);
            }
        }
        if let Some(w) = w {
            let (pipes, word) = match self.p.works.as_deref() {
                Some(model::Works::After(_)) => (&w.pipes[0], "DEMOLISH"),
                _ => (&w.pipes[1], "NEW"),
            };
            for (id, share) in pipes {
                let status = if *share < 1.0 { "EXISTING" } else { word };
                let set = "Pset_PipeSegmentTypeCommon";
                if let Some(r) = products.get(id.as_str()) {
                    let of = (set, status, Default::default());
                    sets.entry(of).or_default().push(*r);
                }
            }
        }
        let statuses = self.statuses(w);
        let carry = bimowl_structure::bearing_walls(self.p);
        for (i, e) in self.p.elements.iter().enumerate() {
            let status = statuses.get(i).copied().unwrap_or_default();
            let u = lets[i].map_or(String::new(), |u| format!("{u:.3}"));
            let t = &self.p.types;
            let piece = e.type_name().filter(|_| e.kind() == Kind::Piece);
            // what a radiator or boiler gives, or a unit takes out; never both
            let gives = piece.and_then(|n| t.watts.get(n).or(t.cools.get(n)));
            let keeps = piece.and_then(|n| t.litres.get(n));
            let keeps = keeps.map_or(String::new(), |l| format!("{:.4}", l / 1000.0));
            let w = gives.map_or(String::new(), |w| format!("{w:.1}"));
            let key = e.type_name().map(|t| (e.kind(), t.to_string()));
            let sound = key.as_ref().and_then(|key| self.p.types.sound.get(key));
            let sound = sound.map_or(String::new(), |x| x.to_string());
            let fire = key.and_then(|key| self.p.types.fire.get(&key));
            let fire = fire.map_or(String::new(), |f| f.to_string());
            let bears = match carry.binary_search(&i) {
                Ok(_) => "yes".to_string(),
                Err(_) => String::new(),
            };
            if [status, &u, &w, &fire, &sound, &keeps, &bears]
                .iter()
                .all(|x| x.is_empty())
            {
                continue;
            }
            if let (Some(set), Some(r)) = (self.status_set(e), products.get(e.id().as_str())) {
                sets.entry((set, status, [u, w, fire, sound, keeps, bears]))
                    .or_default()
                    .push(*r);
            }
        }
        for ((set, status, [u, w, fire, sound, keeps, bears]), all) in sets {
            let mut has = Vec::new();
            if !status.is_empty() {
                let is = format!("'Status',$,(IFCLABEL({})),$", s(status));
                has.push(self.st.add("IFCPROPERTYENUMERATEDVALUE", &is));
            }
            if !u.is_empty() {
                let is = format!("'ThermalTransmittance',$,IFCTHERMALTRANSMITTANCEMEASURE({u}),$");
                has.push(self.st.add("IFCPROPERTYSINGLEVALUE", &is));
            }
            if !keeps.is_empty() {
                let word = match set {
                    "Pset_TankTypeCommon" => "NominalCapacity",
                    _ => "WaterStorageCapacity",
                };
                let is = format!("'{word}',$,IFCVOLUMEMEASURE({keeps}),$");
                has.push(self.st.add("IFCPROPERTYSINGLEVALUE", &is));
            }
            if !w.is_empty() {
                let is = format!("'OutputCapacity',$,IFCPOWERMEASURE({w}),$");
                has.push(self.st.add("IFCPROPERTYSINGLEVALUE", &is));
            }
            if !fire.is_empty() {
                let is = format!("'FireRating',$,IFCLABEL({}),$", s(&fire));
                has.push(self.st.add("IFCPROPERTYSINGLEVALUE", &is));
            }
            if !sound.is_empty() {
                let is = format!("'AcousticRating',$,IFCLABEL({}),$", s(&sound));
                has.push(self.st.add("IFCPROPERTYSINGLEVALUE", &is));
            }
            if set == "Pset_ColumnCommon" || !bears.is_empty() {
                let bears = "'LoadBearing',$,IFCBOOLEAN(.T.),$";
                has.push(self.st.add("IFCPROPERTYSINGLEVALUE", bears));
            }
            // files without values keep their ids
            let key = match u.as_str() {
                "" => format!("{set}/{status}"),
                u => format!("{set}/{status}/{u}"),
            };
            let key = match w.as_str() {
                "" => key,
                w => format!("{key}/{w} W"),
            };
            let key = match fire.as_str() {
                "" => key,
                f => format!("{key}/{f}"),
            };
            let key = match sound.as_str() {
                "" => key,
                x => format!("{key}/{x}"),
            };
            let key = match bears.as_str() {
                "" => key,
                _ => format!("{key}/bears"),
            };
            let g = self.gid(&format!("pset/{key}"));
            let has: Vec<String> = has.iter().map(Ref::to_string).collect();
            let line = format!("{g},$,'{set}',$,({})", has.join(","));
            let one = self.st.add("IFCPROPERTYSET", &line);
            let rel = format!("rel/pset/{key}");
            self.rel_many("IFCRELDEFINESBYPROPERTIES", &rel, &all, one);
        }
    }
}
