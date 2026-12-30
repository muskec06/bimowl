// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Points for water, waste, power, light and data as small boxes at their places, in a model with
//! `points` lines (D-202).

use super::Ifc;
use super::step::{Ref, list, real, s};
use bimowl_core::model::{Mm, Point2};
use bimowl_geom::{Geometry, Prism, Profile};
use bimowl_points::Point;
use std::collections::HashMap;

/// A box so wide and high on the wall, and so far out of it.
const WIDE: Mm = 80.0;
const OUT: Mm = 40.0;

/// Class and predefined type of a sort.
fn class(sort: &str) -> (&'static str, &'static str) {
    match sort {
        "water" | "hot" => ("IFCPIPEFITTING", ".EXIT."),
        "waste" => ("IFCPIPEFITTING", ".ENTRY."),
        "power" => ("IFCJUNCTIONBOX", ".POWER."),
        "socket" => ("IFCOUTLET", ".POWEROUTLET."),
        "data" => ("IFCOUTLET", ".DATAOUTLET."),
        "switch" => ("IFCSWITCHINGDEVICE", ".TOGGLESWITCH."),
        _ => ("IFCLIGHTFIXTURE", ".POINTSOURCE."),
    }
}

/// The boxes of a point side by side, over the floor at `floor`.
fn boxes(x: &Point, floor: Mm) -> Vec<Prism> {
    let n = x.out.unwrap_or(Point2::new(0.0, 1.0));
    let u = Point2::new(n.y, -n.x);
    let (from, to, z) = match x.out {
        Some(_) => (0.0, OUT, x.z - WIDE / 2.0),
        // in the floor, or under the ceiling
        None if x.z < 1.0 => (-WIDE / 2.0, WIDE / 2.0, 0.0),
        None => (-WIDE / 2.0, WIDE / 2.0, x.z - OUT),
    };
    let high = if x.out.is_some() { WIDE } else { OUT };
    let each = (0..x.count).map(|k| {
        let mid = (f64::from(k) - f64::from(x.count - 1) / 2.0) * WIDE;
        let on = |a: Mm, b: Mm| Point2::new(x.at.x + u.x * a + n.x * b, x.at.y + u.y * a + n.y * b);
        let (a, b) = (mid - WIDE / 2.0, mid + WIDE / 2.0);
        // counter-clockwise: `n` is to the left of -`u`
        let outer = vec![on(b, from), on(b, to), on(a, to), on(a, from)];
        Prism {
            profile: Profile::Polygon {
                outer,
                holes: Vec::new(),
            },
            z0: floor + z,
            z1: floor + z + high,
        }
    });
    each.collect()
}

impl Ifc<'_> {
    /// What the lamp of a light gives and takes, where its type or one for all says so.
    fn lamp(&mut self, x: &Point, light: Ref) {
        let Some((word, l)) = bimowl_points::lamp(self.p, x) else {
            return;
        };
        let mut all = vec![self.st.add(
            "IFCPROPERTYSINGLEVALUE",
            &format!("'Lamp',$,IFCLABEL({}),$", s(word)),
        )];
        for (name, class, v) in [
            ("LuminousFlux", "IFCLUMINOUSFLUXMEASURE", l.lumens),
            ("Power", "IFCPOWERMEASURE", l.watts),
        ] {
            let args = format!("'{name}',$,{class}({}),$", real(v));
            all.push(self.st.add("IFCPROPERTYSINGLEVALUE", &args));
        }
        let args = format!("'Shape',$,IFCLABEL({}),$", s(l.shape));
        all.push(self.st.add("IFCPROPERTYSINGLEVALUE", &args));
        let args = format!("'Size',$,IFCPOSITIVELENGTHMEASURE({}),$", real(l.size));
        all.push(self.st.add("IFCPROPERTYSINGLEVALUE", &args));
        let g = self.gid(&format!("{}/lamp", x.id));
        let set = format!("{g},$,'Bimowl_Lamp',$,{}", list(&all));
        let set = self.st.add("IFCPROPERTYSET", &set);
        let rel = format!("{}/lamp/rel", x.id);
        self.rel_many("IFCRELDEFINESBYPROPERTIES", &rel, &[light], set);
    }

    /// Writes them among what the storeys contain, each by its name; models without `points` lines and without
    /// a board have none.
    pub(crate) fn fitted(
        &mut self,
        g: &Geometry,
        contained: &mut [Vec<Ref>],
    ) -> HashMap<String, Ref> {
        let p = self.p;
        let mut out = HashMap::new();
        if p.points.is_empty() && !crate::power::wired(p) {
            return out;
        }
        for x in bimowl_points::points(p, g).points {
            let room = &p.elements[x.room];
            let Some(li) = p.levels.iter().position(|l| l.name == room.level) else {
                continue;
            };
            let floor = g.items[x.room].solids.first().map_or(0.0, |s| s.z0);
            let gid = self.gid(&x.id);
            let pl = self.placement(Some(self.storeys[li].1), 0.0);
            let shape = self.shape(&boxes(&x, floor), &[], p.levels[li].elevation);
            let name = s(x.id.rsplit('/').next().unwrap_or_default());
            let what = match x.sort {
                "hot" => "hot water",
                "waste" => "drain",
                w => w,
            };
            let what = match x.count {
                1 => what.to_string(),
                n => format!("{what} x{n}"),
            };
            let (ent, sort) = class(x.sort);
            let args = format!(
                "{gid},$,{name},$,{},{pl},{shape},{},{sort}",
                s(&what),
                s(&x.id)
            );
            let r = self.st.add(ent, &args);
            contained[li].push(r);
            self.lamp(&x, r);
            out.insert(x.id, r);
        }
        out
    }
}
