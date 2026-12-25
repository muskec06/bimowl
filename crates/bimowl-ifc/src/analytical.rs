// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The analytical model as IFC4 `IfcStructuralAnalysisModel`, in a file of its own: point
//! connections, curve and surface members, one load case each for own weight, dead and live.
//! Forces are kN (kN/m, kN/m²), downwards along global Z.

use crate::Ifc;
use crate::step::{Ref, list, real, s};
use bimowl_core::math::Exact;
use bimowl_core::model::{Kind, Project, Section};
use bimowl_structure::{Analytical, CASES, On3, material, type_name};
use std::collections::BTreeMap;

/// IFC4 text of `a`, and the number of entities in it.
pub fn write_analytical(p: &Project, a: &Analytical, file_name: &str) -> (String, usize) {
    let mut w = Ifc::with(p, true);
    w.analytical(a);
    let n = w.st.len();
    (w.finish(file_name), n)
}

impl Ifc<'_> {
    fn topology(&mut self, kind: &str, item: Ref) -> Ref {
        let rep = self.st.add(
            "IFCTOPOLOGYREPRESENTATION",
            &format!("{},'Reference','{kind}',({item})", self.reference),
        );
        self.st
            .add("IFCPRODUCTDEFINITIONSHAPE", &format!("$,$,({rep})"))
    }

    /// A load bound to what it acts on.
    fn acts(
        &mut self,
        name: &str,
        case: &str,
        load: Ref,
        entity: &str,
        more: &str,
        on: Ref,
    ) -> Ref {
        let g = self.gid(&format!("analytical/load/{case}/{name}"));
        let action = self.st.add(
            entity,
            &format!("{g},$,{},$,$,$,$,{load},.GLOBAL_COORDS.,.F.{more}", s(name)),
        );
        let g = self.gid(&format!("analytical/rel/load/{case}/{name}"));
        self.st.add(
            "IFCRELCONNECTSSTRUCTURALACTIVITY",
            &format!("{g},$,$,$,{on},{action}"),
        );
        action
    }

    fn analytical(&mut self, a: &Analytical) {
        let place = self.placement(Some(self.building_placement), 0.0);
        let fixed = self.st.add(
            "IFCBOUNDARYNODECONDITION",
            &format!("'fixed'{}", ",IFCBOOLEAN(.T.)".repeat(6)),
        );
        let mut all = Vec::new();
        let (mut points, mut corners, mut nodes) = (Vec::new(), Vec::new(), Vec::new());
        // ids come from where a node is, so that they stay when others are added (D-011)
        let node_key = |k: usize| {
            let at = a.nodes[k].at.map(|v| format!("{}", v.round() as i64));
            at.join("/")
        };
        let node_name = |k: usize| format!("N{}", k + 1);
        for (k, n) in a.nodes.iter().enumerate() {
            let pt = self.point3(n.at[0], n.at[1], n.at[2]);
            let v = self.st.add("IFCVERTEXPOINT", &pt.to_string());
            let shape = self.topology("Vertex", v);
            let g = self.gid(&format!("analytical/node/{}", node_key(k)));
            let held = if n.fixed {
                fixed.to_string()
            } else {
                "$".into()
            };
            let r = self.st.add(
                "IFCSTRUCTURALPOINTCONNECTION",
                &format!("{g},$,{},$,$,{place},{shape},{held},$", s(&node_name(k))),
            );
            points.push(pt);
            corners.push(v);
            nodes.push(r);
            all.push(r);
        }
        let up = self.st.add("IFCDIRECTION", "(0.,0.,1.)");
        let east = self.st.add("IFCDIRECTION", "(1.,0.,0.)");
        let ahead = self.st.add("IFCDIRECTION", "(0.,1.,0.)");
        // members and surfaces by type, for their material and section
        let mut types: BTreeMap<(Kind, String), Vec<Ref>> = BTreeMap::new();
        let mut join: Vec<(String, Ref, Vec<usize>)> = Vec::new();
        let mut members = Vec::new();
        for m in &a.members {
            let edge = self.st.add(
                "IFCEDGE",
                &format!("{},{}", corners[m.start], corners[m.end]),
            );
            let shape = self.topology("Edge", edge);
            let (kind, name) = type_name(self.p, m.element);
            let axis = if kind == Kind::Column { ahead } else { up };
            let g = self.gid(&format!("analytical/{}", m.name));
            let r = self.st.add(
                "IFCSTRUCTURALCURVEMEMBER",
                &format!(
                    "{g},$,{},$,$,{place},{shape},.RIGID_JOINED_MEMBER.,{axis}",
                    s(&m.name)
                ),
            );
            types.entry((kind, name.into())).or_default().push(r);
            join.push((m.name.clone(), r, vec![m.start, m.end]));
            members.push(r);
            all.push(r);
        }
        let mut surfaces = Vec::new();
        for x in &a.surfaces {
            let mut bounds = Vec::new();
            for (k, ring) in std::iter::once(&x.outline).chain(&x.holes).enumerate() {
                let ring = self
                    .st
                    .add("IFCPOLYLOOP", &list(ring.iter().map(|n| points[*n])));
                let bound = ["IFCFACEOUTERBOUND", "IFCFACEBOUND"][k.min(1)];
                bounds.push(self.st.add(bound, &format!("{ring},.T.")));
            }
            // the plane it lies in: level, or upright along the first edge
            let at = |n: usize| a.nodes[x.outline[n]].at;
            let (kind, name) = type_name(self.p, x.element);
            let flat = (0..x.outline.len()).all(|k| (at(k)[2] - at(0)[2]).abs() < 1e-6);
            let (normal, side) = if kind == Kind::Slab && !flat {
                // a roof face: square to all of its outline, which may hold very short sides
                let len = x.outline.len();
                let cross = |a: [f64; 3], b: [f64; 3]| {
                    let part = |i: usize, j: usize| a[i] * b[j] - a[j] * b[i];
                    [part(1, 2), part(2, 0), part(0, 1)]
                };
                let size = |v: [f64; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                let unit = |v: [f64; 3]| v.map(|c| real(c / size(v).max(1e-9)));
                let from = |j: usize| [0, 1, 2].map(|k| at(j % len)[k] - at(0)[k]);
                let side = |j: usize| [0, 1, 2].map(|k| from(j + 1)[k] - from(j)[k]);
                let n = (0..len)
                    .map(|j| cross(from(j), from(j + 1)))
                    .fold([0.0; 3], |n, c| [0, 1, 2].map(|k| n[k] + c[k]));
                let a = (0..len)
                    .map(side)
                    .fold([0.0; 3], |a, b| if size(b) > size(a) { b } else { a });
                (
                    self.st.add("IFCDIRECTION", &list(unit(n))),
                    self.st.add("IFCDIRECTION", &list(unit(a))),
                )
            } else if kind == Kind::Slab {
                (up, east)
            } else {
                let (b, c) = (at(0), at(1));
                let (dx, dy) = (c[0] - b[0], c[1] - b[1]);
                let l = dx.hypotenuse(dy).max(1e-9);
                let v = [real(dy / l), real(-dx / l), real(0.0)];
                let side = [real(dx / l), real(dy / l), real(0.0)];
                (
                    self.st.add("IFCDIRECTION", &list(v)),
                    self.st.add("IFCDIRECTION", &list(side)),
                )
            };
            let o = points[x.outline[0]];
            let pl = self
                .st
                .add("IFCAXIS2PLACEMENT3D", &format!("{o},{normal},{side}"));
            let plane = self.st.add("IFCPLANE", &pl.to_string());
            let face = self
                .st
                .add("IFCFACESURFACE", &format!("{},{plane},.T.", list(&bounds)));
            let shape = self.topology("Face", face);
            let g = self.gid(&format!("analytical/{}", x.name));
            let r = self.st.add(
                "IFCSTRUCTURALSURFACEMEMBER",
                &format!(
                    "{g},$,{},$,$,{place},{shape},.SHELL.,{}",
                    s(&x.name),
                    real(x.thickness)
                ),
            );
            types.entry((kind, name.into())).or_default().push(r);
            join.push((x.name.clone(), r, x.nodes()));
            surfaces.push(r);
            all.push(r);
        }
        for (name, r, ns) in &join {
            for n in ns {
                let g = self.gid(&format!("analytical/rel/{name}/{}", node_key(*n)));
                self.st.add(
                    "IFCRELCONNECTSSTRUCTURALMEMBER",
                    &format!("{g},$,$,$,{r},{},$,$,$,$", nodes[*n]),
                );
            }
        }
        self.sections(&types);

        let mut cases = Vec::new();
        for (case, of) in CASES {
            let mut actions = Vec::new();
            for l in &a.loads {
                let total = of(&l.total);
                if total <= 0.0 {
                    continue;
                }
                let along = |k: usize| a.length(&a.members[k]) / 1000.0;
                actions.push(match l.on {
                    On3::Node(k) => {
                        let f = self.st.add(
                            "IFCSTRUCTURALLOADSINGLEFORCE",
                            &format!("$,0.,0.,{},0.,0.,0.", real(-total)),
                        );
                        let name = node_name(k);
                        self.acts(&name, case, f, "IFCSTRUCTURALPOINTACTION", "", nodes[k])
                    }
                    On3::Member(k) => {
                        let f = self.st.add(
                            "IFCSTRUCTURALLOADLINEARFORCE",
                            &format!("$,0.,0.,{},0.,0.,0.", real(-total / along(k))),
                        );
                        self.acts(
                            &a.members[k].name,
                            case,
                            f,
                            "IFCSTRUCTURALLINEARACTION",
                            ",.TRUE_LENGTH.,.CONST.",
                            members[k],
                        )
                    }
                    On3::Surface(k) => {
                        let f = self.st.add(
                            "IFCSTRUCTURALLOADPLANARFORCE",
                            &format!("$,0.,0.,{}", real(-total / a.surfaces[k].area)),
                        );
                        self.acts(
                            &a.surfaces[k].name,
                            case,
                            f,
                            "IFCSTRUCTURALPLANARACTION",
                            ",.TRUE_LENGTH.,.CONST.",
                            surfaces[k],
                        )
                    }
                });
            }
            if actions.is_empty() {
                continue;
            }
            let kind = match case {
                "own" => ".PERMANENT_G.,.DEAD_LOAD_G.",
                "dead" => ".PERMANENT_G.,.COMPLETION_G1.",
                _ => ".VARIABLE_Q.,.LIVE_LOAD_Q.",
            };
            let g = self.gid(&format!("analytical/case/{case}"));
            let r = self.st.add(
                "IFCSTRUCTURALLOADCASE",
                &format!("{g},$,{},$,$,.LOAD_CASE.,{kind},$,$,$", s(case)),
            );
            let g = self.gid(&format!("analytical/rel/case/{case}"));
            self.st.add(
                "IFCRELASSIGNSTOGROUP",
                &format!("{g},$,$,$,{},$,{r}", list(&actions)),
            );
            cases.push(r);
        }
        let by = match cases.is_empty() {
            true => "$".to_string(),
            false => list(&cases),
        };
        let g = self.gid("analytical");
        let note = "Starting point for an engineer; rigid joints, no analysis done";
        let model = self.st.add(
            "IFCSTRUCTURALANALYSISMODEL",
            &format!(
                "{g},$,'Analytical model',{},$,.LOADING_3D.,$,{by},$,{place}",
                s(note)
            ),
        );
        if !all.is_empty() {
            let g = self.gid("analytical/rel/model");
            self.st.add(
                "IFCRELASSIGNSTOGROUP",
                &format!("{g},$,$,$,{},$,{model}", list(&all)),
            );
        }
        let g = self.gid("analytical/rel/building");
        self.st.add(
            "IFCRELSERVICESBUILDINGS",
            &format!("{g},$,$,$,{model},({})", self.building),
        );
    }

    /// Material of every type, for beams and columns with their cross-section.
    fn sections(&mut self, types: &BTreeMap<(Kind, String), Vec<Ref>>) {
        let p = self.p;
        let mut known: BTreeMap<String, Ref> = BTreeMap::new();
        for ((kind, name), members) in types {
            let mat = match material(p, *kind, name) {
                "" => "$".to_string(),
                m => known
                    .entry(m.to_string())
                    .or_insert_with(|| self.st.add("IFCMATERIAL", &format!("{},$,$", s(m))))
                    .to_string(),
            };
            let section = match kind {
                Kind::Column => p.types.column.get(name).map(|t| t.section),
                Kind::Beam => p.types.beam.get(name).map(|t| t.section),
                _ => None,
            };
            let what = if let Some(section) = section {
                let profile = match section {
                    Section::Rect { width, depth } => self.st.add(
                        "IFCRECTANGLEPROFILEDEF",
                        &format!(".AREA.,{},$,{},{}", s(name), real(width), real(depth)),
                    ),
                    Section::Circle { diameter } => self.st.add(
                        "IFCCIRCLEPROFILEDEF",
                        &format!(".AREA.,{},$,{}", s(name), real(diameter / 2.0)),
                    ),
                };
                let one = self.st.add(
                    "IFCMATERIALPROFILE",
                    &format!("{},$,{mat},{profile},$,$", s(name)),
                );
                self.st
                    .add("IFCMATERIALPROFILESET", &format!("{},$,({one}),$", s(name)))
                    .to_string()
            } else {
                mat
            };
            if what == "$" {
                continue;
            }
            let g = self.gid(&format!("analytical/rel/material/{}/{name}", kind.as_str()));
            self.st.add(
                "IFCRELASSOCIATESMATERIAL",
                &format!("{g},$,$,$,{},{what}", list(members)),
            );
        }
    }
}
