// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! IFC4 file → levels, elements and prism geometry (D-048).
//!
//! The result has the shape our own compiler produces: `project.elements[i]` belongs to
//! `geometry.items[i]`. The placement data of the elements (axes, anchors) is empty because
//! a foreign file has none; `geometry` is the truth. What cannot be read exactly is left out
//! and reported, one warning per class and reason:
//!
//! - E0605 schema is not IFC4, E0606 no storeys, E0607 no usable length unit
//! - W0601 elements skipped because of their geometry
//! - W0602 products of a class bimowl has no element for
//! - W0603 openings that could not be cut from their host
//! - W0604 doors and windows that got the shape of the opening they fill

use crate::solid::{Solids, inside};
use crate::step::{Entity, StepFile, Value, parse};
use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{
    Anchor, Beam, Column, Door, Element, ElementData, GridRef, Kind, Level, Opening, OpeningHost,
    Project, Slab, Space, Stair, Wall, WallPath, Window,
};
use bimowl_geom::{Geometry, Item, Prism, Profile};
use std::collections::{BTreeMap, HashMap, HashSet};

/// An imported file.
#[derive(Debug)]
pub struct Import {
    pub project: Project,
    pub geometry: Geometry,
    /// IFC GlobalId and entity number of each element, parallel to `project.elements`.
    pub source: Vec<(String, u64)>,
    pub schema: String,
    pub entities: usize,
    /// Warnings, in line order.
    pub diags: Vec<Diagnostic>,
}

/// Element kind of an IFC class; openings and stair parts are handled apart.
fn kind_of(class: &str) -> Option<Kind> {
    Some(match class {
        "IFCWALL" | "IFCWALLSTANDARDCASE" | "IFCWALLELEMENTEDCASE" => Kind::Wall,
        "IFCSLAB" | "IFCSLABSTANDARDCASE" | "IFCSLABELEMENTEDCASE" => Kind::Slab,
        "IFCCOLUMN" | "IFCCOLUMNSTANDARDCASE" => Kind::Column,
        "IFCBEAM" | "IFCBEAMSTANDARDCASE" => Kind::Beam,
        "IFCDOOR" | "IFCDOORSTANDARDCASE" => Kind::Door,
        "IFCWINDOW" | "IFCWINDOWSTANDARDCASE" => Kind::Window,
        "IFCSPACE" => Kind::Space,
        "IFCSTAIR" => Kind::Stair,
        "IFCOPENINGELEMENT" | "IFCOPENINGSTANDARDCASE" => Kind::Opening,
        _ => return None,
    })
}

/// Millimetres per length unit of the project.
fn length_scale(f: &StepFile, project: &Entity) -> Option<f64> {
    fn si(u: &Entity) -> Option<f64> {
        if u.name != "IFCSIUNIT" || u.arg(3).as_enum() != Some("METRE") {
            return None;
        }
        Some(match u.arg(2).as_enum() {
            None => 1000.0,
            Some("DECI") => 100.0,
            Some("CENTI") => 10.0,
            Some("MILLI") => 1.0,
            Some("KILO") => 1e6,
            Some(_) => return None,
        })
    }
    let units = f.follow(project.arg(8))?;
    let u = units
        .arg(0)
        .as_list()?
        .iter()
        .filter_map(|u| f.follow(u))
        .find(|u| u.arg(1).as_enum() == Some("LENGTHUNIT"))?;
    if u.name.starts_with("IFCCONVERSIONBASEDUNIT") {
        // feet and inches: a factor times an SI unit
        let m = f.follow(u.arg(3))?;
        return Some(m.arg(0).as_f64()? * si(f.follow(m.arg(1))?)?);
    }
    si(u)
}

/// Relations of the file, as entity ids.
#[derive(Default)]
struct Rels {
    /// part → whole (aggregates), element → storey or space (containment)
    parent: HashMap<u64, u64>,
    parts: HashMap<u64, Vec<u64>>,
    /// opening → host element
    voids: HashMap<u64, u64>,
    /// door or window → opening, and the filled openings
    fills: HashMap<u64, u64>,
    filled: HashSet<u64>,
    /// element → type, element or type → material
    types: HashMap<u64, u64>,
    material: HashMap<u64, u64>,
}

impl Rels {
    fn read(f: &StepFile) -> Rels {
        let mut r = Rels::default();
        let ids = |v: &Value| -> Vec<u64> {
            let l = v.as_list().unwrap_or_default();
            l.iter().filter_map(Value::as_id).collect()
        };
        for e in &f.entities {
            let (one, two) = (e.arg(4), e.arg(5));
            match e.name.as_str() {
                "IFCRELAGGREGATES" => {
                    if let Some(whole) = one.as_id() {
                        for p in ids(two) {
                            r.parent.insert(p, whole);
                            r.parts.entry(whole).or_default().push(p);
                        }
                    }
                }
                "IFCRELCONTAINEDINSPATIALSTRUCTURE" => {
                    if let Some(place) = two.as_id() {
                        for p in ids(one) {
                            r.parent.insert(p, place);
                        }
                    }
                }
                "IFCRELVOIDSELEMENT" => {
                    if let (Some(host), Some(o)) = (one.as_id(), two.as_id()) {
                        r.voids.insert(o, host);
                    }
                }
                "IFCRELFILLSELEMENT" => {
                    if let (Some(o), Some(x)) = (one.as_id(), two.as_id()) {
                        r.fills.insert(x, o);
                        r.filled.insert(o);
                    }
                }
                "IFCRELDEFINESBYTYPE" => {
                    if let Some(t) = two.as_id() {
                        r.types.extend(ids(one).into_iter().map(|p| (p, t)));
                    }
                }
                "IFCRELASSOCIATESMATERIAL" => {
                    if let Some(m) = two.as_id() {
                        r.material.extend(ids(one).into_iter().map(|p| (p, m)));
                    }
                }
                _ => {}
            }
        }
        r
    }

    /// The first ancestor of `id` for which `hit` answers.
    fn up<T>(&self, id: u64, hit: impl Fn(u64) -> Option<T>) -> Option<T> {
        let mut at = id;
        for _ in 0..32 {
            if let Some(x) = hit(at) {
                return Some(x);
            }
            at = *self.parent.get(&at).or_else(|| self.voids.get(&at))?;
        }
        None
    }
}

/// Name of a material select; of a layered one, the thickest layer.
fn material_name(f: &StepFile, id: u64) -> Option<String> {
    let e = f.get(id)?;
    let text = |v: &Value| v.as_str().map(str::to_string);
    let first = |v: &Value| v.as_list()?.iter().find_map(|x| f.follow(x));
    match e.name.as_str() {
        "IFCMATERIAL" => text(e.arg(0)),
        "IFCMATERIALLAYERSETUSAGE" | "IFCMATERIALPROFILESETUSAGE" => {
            material_name(f, e.arg(0).as_id()?)
        }
        "IFCMATERIALLAYERSET" => {
            let layers = e.arg(0).as_list()?.iter().filter_map(|l| f.follow(l));
            let mut best: Option<(f64, u64)> = None;
            for l in layers {
                let t = l.arg(1).as_f64().unwrap_or(0.0);
                if let Some(m) = l.arg(0).as_id().filter(|_| best.is_none_or(|b| t > b.0)) {
                    best = Some((t, m));
                }
            }
            material_name(f, best?.1)
        }
        "IFCMATERIALPROFILESET" => material_name(f, first(e.arg(2))?.arg(2).as_id()?),
        "IFCMATERIALCONSTITUENTSET" => material_name(f, first(e.arg(2))?.arg(2).as_id()?),
        "IFCMATERIALLIST" => text(first(e.arg(0))?.arg(0)),
        _ => None,
    }
}

/// Element data with only what an IFC file says: the type or usage name.
fn data(kind: Kind, ty: String) -> ElementData {
    let none = || Anchor {
        grid: GridRef::new("", ""),
        dx: 0.0,
        dy: 0.0,
    };
    match kind {
        Kind::Wall => ElementData::Wall(Wall {
            wall_type: ty,
            path: WallPath::Between {
                start: none(),
                end: none(),
            },
            height: None,
        }),
        Kind::Slab => ElementData::Slab(Slab {
            slab_type: ty,
            boundary: Vec::new(),
        }),
        Kind::Column => ElementData::Column(Column {
            column_type: ty,
            at: none(),
            rotation: 0.0,
            height: None,
        }),
        Kind::Beam => ElementData::Beam(Beam {
            beam_type: ty,
            start: none(),
            end: none(),
            top_offset: 0.0,
        }),
        Kind::Opening => ElementData::Opening(Opening {
            host: OpeningHost::Slab {
                slab: String::new(),
                boundary: Vec::new(),
            },
        }),
        Kind::Door => ElementData::Door(Door {
            door_type: ty,
            wall: String::new(),
            at: 0.0,
        }),
        Kind::Window => ElementData::Window(Window {
            window_type: ty,
            wall: String::new(),
            at: 0.0,
            sill: None,
        }),
        Kind::Space => ElementData::Space(Space {
            usage: ty,
            boundary: Vec::new(),
        }),
        Kind::Stair => ElementData::Stair(Stair {
            start: none(),
            end: none(),
            width: 0.0,
            to_level: String::new(),
        }),
    }
}

/// `base`, or `base.2`, `base.3`, … if it is taken.
fn unique<K: std::hash::Hash + Eq>(
    used: &mut HashSet<K>,
    base: &str,
    key: impl Fn(String) -> K,
) -> String {
    let mut name = base.to_string();
    let mut n = 2;
    while !used.insert(key(name.clone())) {
        name = format!("{base}.{n}");
        n += 1;
    }
    name
}

/// Warnings counted per message, placed at the first case.
#[derive(Default)]
struct Notes(BTreeMap<(&'static str, String, String), (usize, u32)>);

impl Notes {
    fn add(&mut self, code: &'static str, class: &str, why: impl Into<String>, line: u32) {
        let n = self
            .0
            .entry((code, class.to_string(), why.into()))
            .or_insert((0, line));
        n.0 += 1;
        n.1 = n.1.min(line);
    }
    fn finish(self, file: &str) -> Vec<Diagnostic> {
        let mut v: Vec<Diagnostic> = self
            .0
            .into_iter()
            .map(|((code, class, why), (n, line))| {
                Diagnostic::warning(file, line, 1, code, format!("{n} {class} {why}"))
            })
            .collect();
        v.sort_by_key(|d| d.line);
        v
    }
}

/// Reads an IFC4 file. `file` names it in diagnostics.
pub fn import(file: &str, text: &str) -> Result<Import, Diagnostic> {
    let f = parse(file, text)?;
    let schema = f.schema().join(", ");
    if !schema.starts_with("IFC4") {
        return Err(Diagnostic::error(
            file,
            1,
            1,
            "E0605",
            format!("schema \"{schema}\" is not supported"),
        )
        .with_hint("export the model as IFC4"));
    }
    let root = f.of_type("IFCPROJECT").next();
    let line = root.map_or(1, |e| e.line);
    let Some(scale) = root.and_then(|p| length_scale(&f, p)) else {
        return Err(Diagnostic::error(
            file,
            line,
            1,
            "E0607",
            "the project has no length unit bimowl can read",
        ));
    };
    let rels = Rels::read(&f);
    let mut geo = Solids {
        f: &f,
        scale,
        placements: HashMap::new(),
    };
    let mut notes = Notes::default();
    let mut project = Project {
        name: f
            .of_type("IFCBUILDING")
            .chain(root)
            .find_map(|e| e.arg(2).as_str().filter(|s| !s.is_empty()))
            .unwrap_or_default()
            .to_string(),
        ..Project::default()
    };

    // storeys; the placement decides the height, the Elevation attribute is the fallback
    let mut storeys: HashMap<u64, String> = HashMap::new();
    let mut names = HashSet::new();
    for s in f.of_type("IFCBUILDINGSTOREY") {
        let placed = s
            .arg(5)
            .as_id()
            .and_then(|_| geo.placement(s.arg(5)))
            .map(|p| p.o[2]);
        let base = s.arg(2).as_str().unwrap_or("storey").replace('/', "_");
        let name = unique(&mut names, &base, |n| n);
        storeys.insert(s.id, name.clone());
        project.levels.push(Level {
            name,
            elevation: placed
                .or_else(|| s.arg(9).as_f64().map(|e| e * scale))
                .unwrap_or(0.0),
        });
    }
    if project.levels.is_empty() {
        return Err(Diagnostic::error(
            file,
            line,
            1,
            "E0606",
            "the file has no building storeys",
        ));
    }
    project
        .levels
        .sort_by(|a, b| a.elevation.total_cmp(&b.elevation));

    // bodies of every mapped product; openings first, doors may need them
    let mut openings: HashMap<u64, Result<Vec<Prism>, String>> = HashMap::new();
    for e in &f.entities {
        if kind_of(&e.name) == Some(Kind::Opening) {
            openings.insert(e.id, geo.body(e));
        }
    }
    let mut geometry = Geometry::default();
    let mut source = Vec::new();
    let mut used = HashSet::new();
    let mut index: HashMap<u64, usize> = HashMap::new();
    for e in &f.entities {
        let Some(kind) = kind_of(&e.name) else {
            // a product placed in a storey that has no counterpart here
            let in_storey = rels
                .parent
                .get(&e.id)
                .is_some_and(|p| storeys.contains_key(p));
            // a roof or curtain wall whose parts are all read is not lost
            let parts = rels.parts.get(&e.id).map(Vec::as_slice).unwrap_or_default();
            let read = !parts.is_empty()
                && parts
                    .iter()
                    .all(|p| f.get(*p).is_some_and(|p| kind_of(&p.name).is_some()));
            if in_storey && !read && !matches!(e.name.as_str(), "IFCGRID" | "IFCANNOTATION") {
                notes.add(
                    "W0602",
                    &e.name,
                    "ignored: no such element in bimowl",
                    e.line,
                );
            }
            continue;
        };
        if kind == Kind::Opening && rels.filled.contains(&e.id) {
            continue; // the door or window stands for it
        }
        let mut solids = match openings.get(&e.id) {
            Some(b) => b.clone(),
            None => geo.body(e),
        };
        if solids.as_ref().is_ok_and(Vec::is_empty) {
            // no body of its own: the bodies of its parts (stair flights, wall panels)
            let parts = rels.parts.get(&e.id).cloned().unwrap_or_default();
            solids = parts
                .iter()
                .filter_map(|p| f.get(*p))
                .map(|p| geo.body(p))
                .collect::<Result<Vec<_>, _>>()
                .map(|v| v.concat());
        }
        let solids = match solids {
            Ok(v) if !v.is_empty() => v,
            other => {
                let why = other.err().unwrap_or_else(|| "no body geometry".into());
                let hole = rels.fills.get(&e.id).and_then(|o| openings.get(o));
                match hole {
                    Some(Ok(v)) if !v.is_empty() => {
                        let host = rels.fills.get(&e.id).and_then(|o| rels.voids.get(o));
                        let host = host.and_then(|h| f.get(*h)).map(|h| geo.body(h));
                        let host = host.and_then(Result::ok).unwrap_or_default();
                        // the opening may stick out of the wall: keep what is inside
                        let cut: Vec<Prism> = v
                            .iter()
                            .flat_map(|o| host.iter().map(move |h| inside(o, h)))
                            .filter_map(|r| r.ok().flatten())
                            .collect();
                        notes.add(
                            "W0604",
                            &e.name,
                            format!("drawn as their opening: {why}"),
                            e.line,
                        );
                        if cut.is_empty() { v.clone() } else { cut }
                    }
                    _ => {
                        notes.add("W0601", &e.name, format!("skipped: {why}"), e.line);
                        continue;
                    }
                }
            }
        };
        let z0 = solids.iter().map(|s| s.z0).fold(f64::MAX, f64::min);
        let level = rels
            .up(e.id, |id| storeys.get(&id).cloned())
            .or_else(|| {
                // not in any storey: the highest level at or below its underside
                let below = project
                    .levels
                    .iter()
                    .rev()
                    .find(|l| l.elevation <= z0 + 1.0);
                below.or(project.levels.first()).map(|l| l.name.clone())
            })
            .unwrap_or_default();
        let ty = rels.types.get(&e.id).copied();
        let ty_name = ty
            .and_then(|t| f.get(t)?.arg(2).as_str())
            .or_else(|| {
                if kind == Kind::Space {
                    e.arg(7).as_str()
                } else {
                    None
                }
            })
            .unwrap_or_default()
            .to_string();
        let material = rels
            .material
            .get(&e.id)
            .or_else(|| rels.material.get(&ty?))
            .and_then(|m| material_name(&f, *m))
            .unwrap_or_default();
        let base = e
            .arg(2)
            .as_str()
            .filter(|s| !s.is_empty())
            .map_or_else(|| format!("{kind}-{}", e.id), |s| s.replace('/', "_"));
        let name = unique(&mut used, &base, |n| (level.clone(), kind, n));
        let element = Element {
            level,
            name,
            data: data(kind, ty_name),
        };
        index.insert(e.id, geometry.items.len());
        geometry.items.push(Item {
            id: element.id(),
            kind,
            material,
            solids,
            voids: Vec::new(),
        });
        project.elements.push(element);
        source.push((e.arg(0).as_str().unwrap_or_default().to_string(), e.id));
    }

    // cut every opening from its host, in file order
    for e in &f.entities {
        let (Some(host), Some(body)) = (rels.voids.get(&e.id), openings.get(&e.id)) else {
            continue;
        };
        let Some(it) = index.get(host).map(|&i| &mut geometry.items[i]) else {
            continue;
        };
        match body {
            Err(why) => notes.add("W0603", &e.name, format!("not cut: {why}"), e.line),
            Ok(v) if v.is_empty() => {
                notes.add("W0603", &e.name, "not cut: no body geometry", e.line)
            }
            Ok(v) => {
                if !v.iter().all(|o| cut(it, o)) {
                    notes.add("W0603", &e.name, "not cut: shape too complex", e.line);
                }
            }
        }
    }
    Ok(Import {
        project,
        geometry,
        source,
        schema,
        entities: f.entities.len(),
        diags: notes.finish(file),
    })
}

/// Cuts `void` from an item: through a slab as a hole of its profile, else as a void prism.
/// `false` if some solid could not be intersected with it.
fn cut(it: &mut Item, void: &Prism) -> bool {
    let mut ok = true;
    for s in &mut it.solids {
        match inside(void, s) {
            Err(()) => ok = false,
            Ok(None) => {}
            Ok(Some(v)) => {
                let through = v.z0 <= s.z0 + 0.01 && v.z1 >= s.z1 - 0.01;
                match (&mut s.profile, v.profile) {
                    (Profile::Polygon { holes, .. }, Profile::Polygon { outer, .. })
                        if it.kind == Kind::Slab && through =>
                    {
                        holes.push(outer);
                    }
                    (_, profile) => it.voids.push(Prism { profile, ..v }),
                }
            }
        }
    }
    ok
}
