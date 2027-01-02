// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! bimowl-ifc: an own IFC4 writer (D-010, D-024). No external dependencies; the output is
//! byte-identical for the same model (D-011, D-023).
//!
//! Spatial structure: IfcProject → IfcSite → IfcBuilding → one IfcBuildingStorey per level,
//! and an IfcGrid with one IfcGridAxis per axis, contained in the building. Lengths are
//! millimetres (IfcSIUnit MILLI METRE).

use bimowl_core::math::Exact;
mod analytical;
mod elements;
pub mod ground;
mod homes;
mod points;
mod power;
mod runs;
mod status;
pub mod step;

pub use analytical::write_analytical;
use bimowl_core::model::{Point2, Project, ifc_global_id_path};
use std::collections::BTreeMap;
use step::{Ref, Step, list, opt, real, s};

/// Extra length of drawn grid axes beyond the outermost axes, mm.
const GRID_OVERHANG: f64 = 2000.0;

/// Elements by the sense of their layers and where the first one starts (as written).
type Lies = BTreeMap<(&'static str, String), Vec<Ref>>;

/// Writer state shared by the spatial structure and (from phase-1/03) the elements.
pub struct Ifc<'a> {
    pub p: &'a Project,
    pub st: Step,
    pub origin: Ref,
    pub body: Ref,
    pub footprint: Ref,
    /// Context of the analytical model; the body context in an ordinary file.
    reference: Ref,
    context: Ref,
    /// Sub-context of the axes of runs, made when the first one is written.
    axis: Option<Ref>,
    /// The plot and its placement.
    site: (Ref, Ref),
    building: Ref,
    pub building_placement: Ref,
    /// Per level (model order): storey entity and its placement.
    pub storeys: Vec<(Ref, Ref)>,
    up_dir: Option<Ref>,
    /// Windows and doors get frames and panes.
    pub detail: bool,
    /// Parts of terraces: their names, the property set of their class and themselves.
    terraces: Vec<(String, &'static str, Ref)>,
    /// Elements of layers, by kind and type, then by the sense of the layers across the element and
    /// where the first one starts (as written).
    laid: BTreeMap<(bimowl_core::model::Kind, String), Lies>,
    /// Coverings by material, until the materials are written.
    worn: BTreeMap<String, Vec<Ref>>,
    /// Coverings by `<space id>/<floor, walls or ceiling>`.
    covers: BTreeMap<String, Ref>,
}

/// Degrees as an `IfcCompoundPlaneAngleMeasure`: degrees, minutes, seconds, millionths of a
/// second, all with the sign of the angle.
fn angle(deg: f64) -> String {
    let all = (deg * 3600.0 * 1e6).round() as i64;
    let sec = all / 1_000_000;
    let parts = [sec / 3600, sec / 60 % 60, sec % 60, all % 1_000_000];
    format!("({})", parts.map(|v| v.to_string()).join(","))
}

impl<'a> Ifc<'a> {
    /// GlobalId for a path in the project namespace.
    pub fn gid(&self, path: &str) -> String {
        s(&ifc_global_id_path(&self.p.name, path))
    }

    fn point3(&mut self, x: f64, y: f64, z: f64) -> Ref {
        self.st
            .add("IFCCARTESIANPOINT", &list([real(x), real(y), real(z)]))
    }

    fn point2(&mut self, x: f64, y: f64) -> Ref {
        self.st.add("IFCCARTESIANPOINT", &list([real(x), real(y)]))
    }

    /// Local placement at height `z`, relative to `rel` (or absolute).
    pub fn placement(&mut self, rel: Option<Ref>, z: f64) -> Ref {
        let at = if z == 0.0 {
            self.origin
        } else {
            let pt = self.point3(0.0, 0.0, z);
            self.st.add("IFCAXIS2PLACEMENT3D", &format!("{pt},$,$"))
        };
        let rel = rel.map_or("$".to_string(), |r| r.to_string());
        self.st.add("IFCLOCALPLACEMENT", &format!("{rel},{at}"))
    }

    fn aggregate(&mut self, path: &str, parent: Ref, children: &[Ref]) {
        let g = self.gid(&format!("rel/aggregates/{path}"));
        self.st.add(
            "IFCRELAGGREGATES",
            &format!("{g},$,$,$,{parent},{}", list(children)),
        );
    }

    /// Writes the header entities and the spatial structure.
    pub fn new(p: &'a Project) -> Self {
        Self::with(p, false)
    }

    /// `forces`: with the context and units of an analytical model.
    fn with(p: &'a Project, forces: bool) -> Self {
        let mut st = Step::default();
        let o = st.add("IFCCARTESIANPOINT", "(0.,0.,0.)");
        let z = st.add("IFCDIRECTION", "(0.,0.,1.)");
        let x = st.add("IFCDIRECTION", "(1.,0.,0.)");
        let origin = st.add("IFCAXIS2PLACEMENT3D", &format!("{o},{z},{x}"));
        let place = p.site.place;
        let north = place.filter(|x| x.north != 0.0).map_or("$".into(), |x| {
            let (sin, cos) = x.north.to_radians().sine_cosine();
            st.add("IFCDIRECTION", &format!("({},{})", real(sin), real(cos)))
                .to_string()
        });
        let ctx = st.add(
            "IFCGEOMETRICREPRESENTATIONCONTEXT",
            &format!("$,'Model',3,{},{origin},{north}", real(1e-5)),
        );
        let body = st.add(
            "IFCGEOMETRICREPRESENTATIONSUBCONTEXT",
            &format!("'Body','Model',*,*,*,*,{ctx},$,.MODEL_VIEW.,$"),
        );
        let footprint = st.add(
            "IFCGEOMETRICREPRESENTATIONSUBCONTEXT",
            &format!("'FootPrint','Model',*,*,*,*,{ctx},$,.PLAN_VIEW.,$"),
        );
        let mut units = vec![
            st.add("IFCSIUNIT", "*,.LENGTHUNIT.,.MILLI.,.METRE."),
            st.add("IFCSIUNIT", "*,.AREAUNIT.,$,.SQUARE_METRE."),
            st.add("IFCSIUNIT", "*,.VOLUMEUNIT.,$,.CUBIC_METRE."),
            st.add("IFCSIUNIT", "*,.PLANEANGLEUNIT.,$,.RADIAN."),
        ];
        let mut reference = body;
        if forces {
            reference = st.add(
                "IFCGEOMETRICREPRESENTATIONSUBCONTEXT",
                &format!("'Reference','Model',*,*,*,*,{ctx},$,.GRAPH_VIEW.,$"),
            );
            let kn = st.add("IFCSIUNIT", "*,.FORCEUNIT.,.KILO.,.NEWTON.");
            units.push(kn);
            // per metre, although lengths are millimetres
            let m = st.add("IFCSIUNIT", "*,.LENGTHUNIT.,$,.METRE.");
            let one = st.add("IFCDERIVEDUNITELEMENT", &format!("{kn},1"));
            for (kind, power) in [("LINEARFORCEUNIT", -1), ("PLANARFORCEUNIT", -2)] {
                let per = st.add("IFCDERIVEDUNITELEMENT", &format!("{m},{power}"));
                units.push(st.add("IFCDERIVEDUNIT", &format!("({one},{per}),.{kind}.,$")));
            }
        }
        let ua = st.add("IFCUNITASSIGNMENT", &list(units));
        let mut w = Ifc {
            p,
            st,
            origin,
            body,
            footprint,
            reference,
            context: ctx,
            axis: None,
            site: (Ref(0), Ref(0)),
            building: Ref(0),
            building_placement: Ref(0),
            storeys: Vec::new(),
            laid: BTreeMap::new(),
            worn: BTreeMap::new(),
            covers: BTreeMap::new(),
            up_dir: None,
            detail: false,
            terraces: Vec::new(),
        };
        let g = w.gid("project");
        let project = w.st.add(
            "IFCPROJECT",
            &format!("{g},$,{},$,$,$,$,({ctx}),{ua}", opt(&p.name)),
        );
        let site_pl = w.placement(None, 0.0);
        let g = w.gid("site");
        let site = w.st.add(
            "IFCSITE",
            &format!(
                "{g},$,'Site',$,$,{site_pl},$,$,.ELEMENT.,{},{},$,$,$",
                place.map_or("$".into(), |x| angle(x.latitude)),
                place.map_or("$".into(), |x| angle(x.longitude)),
            ),
        );
        w.site = (site, site_pl);
        let bpl = w.placement(Some(site_pl), 0.0);
        w.building_placement = bpl;
        let g = w.gid("building");
        let building = w.st.add(
            "IFCBUILDING",
            &format!("{g},$,{},$,$,{bpl},$,$,.ELEMENT.,$,$,$", opt(&p.name)),
        );
        w.building = building;
        w.aggregate("project", project, &[site]);
        w.aggregate("site", site, &[building]);
        let mut storeys = Vec::new();
        for l in &p.levels {
            let pl = w.placement(Some(bpl), l.elevation);
            let g = w.gid(&l.name);
            let part = match &l.part {
                _ if l.stairhead => "stairhead".to_string(),
                Some(x) => format!("part {x}"),
                None => String::new(),
            };
            let r = w.st.add(
                "IFCBUILDINGSTOREY",
                &format!(
                    "{g},$,{},{},$,{pl},$,$,.ELEMENT.,{}",
                    s(&l.name),
                    opt(&part),
                    real(l.elevation)
                ),
            );
            storeys.push((r, pl));
        }
        let refs: Vec<Ref> = storeys.iter().map(|s| s.0).collect();
        w.aggregate("building", building, &refs);
        w.storeys = storeys;
        let mut grids = vec![w.grid(None)];
        for i in 0..p.grid.turned.len() {
            grids.push(w.grid(Some(i)));
        }
        let grids = list(&grids);
        let g = w.gid("rel/contains/building");
        w.st.add(
            "IFCRELCONTAINEDINSPATIALSTRUCTURE",
            &format!("{g},$,$,$,{grids},{building}"),
        );
        w
    }

    /// IfcGrid with U axes = x axes (lines x = const) and V axes = y axes.
    fn grid(&mut self, part: Option<usize>) -> Ref {
        let p = self.p;
        let turned = part.map(|i| &p.grid.turned[i]);
        let (x, y) = turned.map_or((&p.grid.x, &p.grid.y), |t| (&t.x, &t.y));
        let place = |x: f64, y: f64| {
            let q = Point2::new(x, y);
            let q = turned.map_or(q, |t| t.place(q));
            (q.x, q.y)
        };
        let gx: Vec<(String, f64)> = x.iter().map(|a| (a.name.clone(), a.position)).collect();
        let gy: Vec<(String, f64)> = y.iter().map(|a| (a.name.clone(), a.position)).collect();
        let span = |v: &[(String, f64)]| {
            let lo = v.first().map_or(0.0, |a| a.1) - GRID_OVERHANG;
            let hi = v.last().map_or(0.0, |a| a.1) + GRID_OVERHANG;
            (lo, hi)
        };
        let ((x0, x1), (y0, y1)) = (span(&gx), span(&gy));
        let mut curves = Vec::new();
        let mut axes = |w: &mut Self, v: &[(String, f64)], vertical: bool| -> Vec<Ref> {
            v.iter()
                .map(|(name, pos)| {
                    let (a, b) = if vertical {
                        (place(*pos, y0), place(*pos, y1))
                    } else {
                        (place(x0, *pos), place(x1, *pos))
                    };
                    let (a, b) = (w.point2(a.0, a.1), w.point2(b.0, b.1));
                    let line = w.st.add("IFCPOLYLINE", &list([a, b]));
                    curves.push(line);
                    w.st.add("IFCGRIDAXIS", &format!("{},{line},.T.", s(name)))
                })
                .collect()
        };
        let u = axes(self, &gx, true);
        let v = axes(self, &gy, false);
        let set = self.st.add("IFCGEOMETRICCURVESET", &list(&curves));
        let rep = self.st.add(
            "IFCSHAPEREPRESENTATION",
            &format!("{},'FootPrint','GeometricCurveSet',({set})", self.footprint),
        );
        let shape = self
            .st
            .add("IFCPRODUCTDEFINITIONSHAPE", &format!("$,$,({rep})"));
        let pl = self.placement(Some(self.building_placement), 0.0);
        let (g, name) = match part {
            None => (self.gid("grid"), "Grid".to_string()),
            Some(i) => {
                let name = format!("Grid {}", i + 2);
                (self.gid(&format!("grid/{}", i + 2)), name)
            }
        };
        self.st.add(
            "IFCGRID",
            &format!(
                "{g},$,{},$,$,{pl},{shape},{},{},$,.RECTANGULAR.",
                s(&name),
                list(&u),
                list(&v)
            ),
        )
    }

    /// The finished file text.
    pub fn finish(self, file_name: &str) -> String {
        self.st
            .finish(file_name, &format!("bimowl {}", bimowl_core::VERSION))
    }
}

/// IFC4 text of `p`: spatial structure, grid, elements, openings, types and materials.
pub fn write(p: &Project, file_name: &str) -> String {
    write_detailed(p, file_name, false).0
}

/// Like [`write`], also returning the number of entities written.
pub fn write_counted(p: &Project, file_name: &str) -> (String, usize) {
    write_detailed(p, file_name, false)
}

/// What each element of the envelope lets through, in W/m²K; one in two places that of the larger. A value
/// nobody gave is not written.
fn lets(p: &Project, e: &bimowl_heat::Envelope) -> Vec<Option<f64>> {
    let mut out = vec![None; p.elements.len()];
    let mut lines: Vec<_> = e.lines.iter().collect();
    lines.sort_by(|a, b| b.area.total_cmp(&a.area));
    for l in lines {
        if let Ok((u, bimowl_heat::From::Own | bimowl_heat::From::Layers)) = l.u {
            for &i in &l.elements {
                out[i] = out[i].or(Some(u));
            }
        }
    }
    out
}

/// Like [`write_counted`]; `detail` gives windows and doors frames and panes, not one block.
pub fn write_detailed(p: &Project, file_name: &str, detail: bool) -> (String, usize) {
    let g = bimowl_geom::build(p);
    let t = bimowl_qto::takeoff(p, &g);
    let mut w = Ifc::new(p);
    w.detail = detail;
    // its materials are written with those of the elements
    w.ground(&g, &t);
    let products = w.elements(&g);
    w.quantities(&t, &products);
    w.homes(&g, &products);
    let lets = lets(p, &bimowl_heat::envelope_of(p, &g, &t));
    w.work(bimowl_changes::works::of(p, &g).as_ref(), &lets, &products);
    let n = w.st.len();
    (w.finish(file_name), n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimowl_core::model::Place;

    #[test]
    fn the_site_knows_where_it_is() {
        assert_eq!(angle(41.5), "(41,30,0,0)");
        assert_eq!(angle(-33.856789), "(-33,-51,-24,-440400)");
        let mut p = Project::default();
        let text = write(&p, "t.ifc");
        assert!(text.contains(",.ELEMENT.,$,$,$,$,$);"), "{text}");
        p.site.place = Some(Place {
            latitude: 41.5,
            longitude: -0.25,
            north: 90.0,
            ahead: None,
        });
        let text = write(&p, "t.ifc");
        assert!(text.contains(".ELEMENT.,(41,30,0,0),(0,-15,0,0),$,$,$);"));
        // 90 degrees clockwise from plan north is plan east
        assert!(text.contains("=IFCDIRECTION((1.,0.));"), "{text}");
    }
}
