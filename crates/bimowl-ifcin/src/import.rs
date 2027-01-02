// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! IFC4 file → levels, elements and prism geometry (D-048).
//!
//! The result has the shape our own compiler produces: `project.elements[i]` belongs to
//! `geometry.items[i]`. A foreign file has no grid anchors, so lines, sizes and types are
//! worked out from the prisms (`recover`); `geometry` is the truth. What cannot be read exactly is left out
//! and reported, one warning per class and reason:
//!
//! - E0605 schema is not IFC4, E0606 no storeys, E0607 no usable length unit
//! - W0601 elements skipped because of their geometry
//! - W0602 products of a class bimowl has no element for
//! - W0603 openings that could not be cut from their host
//!
//! A door or window has the shape of the opening it fills, as in our own models.

use crate::recover::{self, Said, SaidPiece, SaidRain, SaidRun, hull, points, recover, slices};
use crate::solid::{Body, Solids, inside};
use crate::step::{Entity, StepFile, Value, parse};
use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{
    DrainPart, Element, ElementData, ElementId, FIRE_KINDS, Finish, Fire, Kind, Layer, Level, Look,
    OpeningHost, PieceType, Point2, Product, Project, Rule, SOUND_KINDS, Section, Shaft, Slab,
    Sound, Spot, Track, Worn, core,
};
use bimowl_geom::furniture::{self, Frame};
use bimowl_geom::{Geometry, Item, Prism, Profile, Rake, frames};
use std::collections::{BTreeMap, HashMap, HashSet};

/// An imported file.
#[derive(Debug)]
pub struct Import {
    pub project: Project,
    pub geometry: Geometry,
    /// Where each element comes from, parallel to `project.elements`.
    pub source: Vec<Source>,
    pub schema: String,
    pub entities: usize,
    /// Warnings, in line order.
    pub diags: Vec<Diagnostic>,
}

/// The IFC entity an element was read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub guid: String,
    /// Entity number: 12 for `#12`.
    pub id: u64,
    pub line: u32,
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
        "IFCRAMP" => Kind::Ramp,
        "IFCRAILING" => Kind::Railing,
        "IFCFOOTING" => Kind::Footing,
        "IFCTRANSPORTELEMENT" => Kind::Lift,
        "IFCDUCTSEGMENT" => Kind::Duct,
        "IFCPIPESEGMENT" => Kind::Pipe,
        "IFCCABLECARRIERSEGMENT" => Kind::Tray,
        "IFCOPENINGELEMENT" | "IFCOPENINGSTANDARDCASE" => Kind::Opening,
        "IFCFURNITURE"
        | "IFCFURNISHINGELEMENT"
        | "IFCSYSTEMFURNITUREELEMENT"
        | "IFCSANITARYTERMINAL"
        | "IFCSPACEHEATER"
        | "IFCFLOWMETER"
        | "IFCELECTRICDISTRIBUTIONBOARD"
        | "IFCUNITARYEQUIPMENT"
        | "IFCTANK"
        | "IFCBOILER" => Kind::Piece,
        _ => return None,
    })
}

/// A manifold of our own: other fittings of pipes are no pieces.
fn manifold(f: &StepFile, rels: &Rels, e: &Entity) -> bool {
    let of = || f.get(*rels.types.get(&e.id)?)?.arg(5).as_list();
    let sets = of().into_iter().flatten();
    let shape = |v: &&Value| v.as_str() == Some("manifold");
    e.name == "IFCPIPEFITTING"
        && props(f, sets.filter_map(|s| f.follow(s)))
            .get("Shape")
            .is_some_and(shape)
}

/// A row of parking bays as our own export writes it: side and width of the aisle.
fn parking(e: &Entity) -> Option<(Look, f64)> {
    if e.arg(9).as_enum() != Some("PARKING") {
        return None;
    }
    let said = e.arg(3).as_str()?;
    let (side, wide) = said.split_once(" aisle ")?.1.split_once(' ')?;
    Some((Look::parse(side)?, wide.parse().ok()?))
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

/// Homes on more than one level: zones whose rooms have one name before the last dot, as ours do.
fn joined(p: &mut Project, rels: &Rels, index: &HashMap<u64, usize>) {
    for zone in &rels.zones {
        let rooms = zone.iter().filter_map(|x| p.elements.get(*index.get(x)?));
        let rooms: Vec<_> = rooms.filter(|e| e.kind() == Kind::Space).collect();
        let home = |name: &str| name.rsplit_once('.').map(|x| x.0.to_string());
        let Some(name) = rooms.first().and_then(|e| home(&e.name)) else {
            continue;
        };
        let on = |l: &&bimowl_core::model::Level| rooms.iter().any(|e| e.level == l.name);
        let joins: Vec<String> = p.levels.iter().filter(on).map(|l| l.name.clone()).collect();
        let one = rooms.iter().all(|e| home(&e.name).as_ref() == Some(&name));
        if one && joins.len() > 1 {
            p.homes.push(bimowl_core::model::HomeLine {
                names: vec![name],
                kind: None,
                joins,
            });
        }
    }
}

/// Shafts, from the holes of ours that say which one they are of.
fn shafts(f: &StepFile, p: &mut Project, rels: &Rels, index: &HashMap<u64, usize>) {
    for e in f.entities.iter().filter(|e| e.name == "IFCOPENINGELEMENT") {
        let sets = rels.sets.get(&e.id).map(Vec::as_slice).unwrap_or_default();
        let said = props(f, sets.iter().filter_map(|s| f.get(*s)));
        let word = |w: &str| Some(said.get(w)?.as_str()?.to_string());
        let (Some(name), Some(foot), Some(media)) = (word("Shaft"), word("Foot"), word("Media"))
        else {
            continue;
        };
        let Some(hole) = index.get(&e.id).and_then(|i| p.elements.get(*i)) else {
            continue;
        };
        let ElementData::Opening(o) = &hole.data else {
            continue;
        };
        let OpeningHost::Slab { boundary, .. } = &o.host else {
            continue;
        };
        let (level, boundary) = (hole.level.clone(), boundary.clone());
        air_rules(p, &word);
        if let Some(s) = p.shafts.iter_mut().find(|s| s.name == name) {
            s.levels.push(level);
        } else if p.level(&foot).is_some() {
            p.shafts.push(Shaft {
                name,
                levels: vec![foot, level],
                boundary,
                media: media.split_whitespace().map(String::from).collect(),
            });
        }
    }
}

/// What `rule room extract` and its like said, from a shaft for air of ours: `bath 60;wc 20`.
fn air_rules(p: &mut Project, word: &impl Fn(&str) -> Option<String>) {
    for (set, kind, measure) in bimowl_core::model::AIR_RULES {
        if p.rules
            .iter()
            .any(|r| r.kind == kind && r.measure == measure)
        {
            continue; // each shaft says the same
        }
        for one in word(set).iter().flat_map(|w| w.split(';')) {
            let mut types: Vec<String> = one.split(' ').map(String::from).collect();
            let Some(v) = types.pop().and_then(|v| v.parse::<f64>().ok()) else {
                continue;
            };
            types.retain(|t| t != "*");
            let most = kind == Kind::Duct;
            p.rules.push(Rule {
                kind,
                measure,
                max: most.then_some(v),
                min: (!most).then_some(v),
                types,
                one: false,
                on: None,
            });
        }
    }
}

/// Relations of the file, as entity ids.
#[derive(Default)]
pub(crate) struct Rels {
    /// part → whole (aggregates), element → storey or space (containment)
    parent: HashMap<u64, u64>,
    parts: HashMap<u64, Vec<u64>>,
    /// opening → host element
    voids: HashMap<u64, u64>,
    /// door or window → opening, and the filled openings
    fills: HashMap<u64, u64>,
    filled: HashSet<u64>,
    /// element → type, element or type → material
    pub(crate) types: HashMap<u64, u64>,
    /// element → medium of its distribution system
    medium: HashMap<u64, String>,
    /// element → its property sets
    pub(crate) sets: HashMap<u64, Vec<u64>>,
    pub(crate) material: HashMap<u64, u64>,
    /// spaces of each zone
    zones: Vec<Vec<u64>>,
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
                "IFCRELDEFINESBYPROPERTIES" => {
                    if let Some(set) = two.as_id() {
                        for p in ids(one) {
                            r.sets.entry(p).or_default().push(set);
                        }
                    }
                }
                "IFCRELDEFINESBYTYPE" => {
                    if let Some(t) = two.as_id() {
                        r.types.extend(ids(one).into_iter().map(|p| (p, t)));
                    }
                }
                "IFCRELASSIGNSTOGROUP" => {
                    let system = f.follow(e.arg(6));
                    if system.is_some_and(|s| s.name == "IFCZONE") {
                        r.zones.push(ids(one));
                    }
                    let system = system.filter(|s| s.name == "IFCDISTRIBUTIONSYSTEM");
                    if let Some(word) = system.and_then(|s| s.arg(4).as_str()) {
                        r.medium
                            .extend(ids(one).into_iter().map(|p| (p, word.to_string())));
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
pub(crate) fn material_name(f: &StepFile, id: u64) -> Option<String> {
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

/// The look of a door or window: the material of its finish.
fn finish(f: &StepFile, id: u64) -> Option<String> {
    let set = f
        .get(id)
        .filter(|e| e.name == "IFCMATERIALCONSTITUENTSET")?;
    let parts = set.arg(2).as_list()?.iter().filter_map(|x| f.follow(x));
    let mut of = parts.filter(|x| x.arg(0).as_str() == Some("Finish"));
    material_name(f, of.next()?.arg(2).as_id()?)
}

/// The layers of a layered material, thickness in file units; empty if there is only one.
fn built(f: &StepFile, id: u64) -> Vec<Layer> {
    let Some(e) = f.get(id) else {
        return Vec::new();
    };
    match e.name.as_str() {
        "IFCMATERIALLAYERSETUSAGE" => e.arg(0).as_id().map_or_else(Vec::new, |x| built(f, x)),
        "IFCMATERIALLAYERSET" => {
            let l = e.arg(0).as_list().unwrap_or_default().iter();
            let mut all: Vec<Layer> = Vec::new();
            for l in l.filter_map(|l| f.follow(l)) {
                let material = l.arg(0).as_id().and_then(|m| material_name(f, m));
                let material = material.unwrap_or_else(|| "air".into());
                let fill = l.arg(3).as_str().map(str::to_string);
                let of = l.arg(4).as_str().map(str::to_string);
                let named = |w: &String| material == "stud" && Layer::part(w).is_some();
                let layer = Layer {
                    studs: of.filter(named),
                    fill: fill.filter(|_| material == "stud"),
                    material,
                    thickness: l.arg(1).as_f64().unwrap_or(0.0),
                    count: 1,
                };
                match all.last_mut() {
                    Some(x) if x.material == layer.material && x.thickness == layer.thickness => {
                        x.count += 1;
                    }
                    _ => all.push(layer),
                }
            }
            if all.len() > 1 { all } else { Vec::new() }
        }
        _ => Vec::new(),
    }
}

/// Total layer thickness of a layered material, in file units.
fn layer_total(f: &StepFile, id: u64) -> Option<f64> {
    let e = f.get(id)?;
    match e.name.as_str() {
        "IFCMATERIALLAYERSETUSAGE" => layer_total(f, e.arg(0).as_id()?),
        "IFCMATERIALLAYERSET" => {
            let l = e.arg(0).as_list()?.iter().filter_map(|l| f.follow(l));
            Some(l.filter_map(|l| l.arg(1).as_f64()).sum()).filter(|t| *t > 0.0)
        }
        _ => None,
    }
}

/// `GlazingAreaFraction` among the property sets of a type.
fn glazing(f: &StepFile, ty: u64) -> Option<f64> {
    let e = f.get(ty)?;
    if !["IFCWINDOWTYPE", "IFCDOORTYPE"].contains(&e.name.as_str()) {
        return None;
    }
    let sets = e.arg(5).as_list()?.iter().filter_map(|s| f.follow(s));
    let props = sets
        .filter(|s| s.name == "IFCPROPERTYSET")
        .filter_map(|s| s.arg(4).as_list())
        .flatten()
        .filter_map(|v| f.follow(v));
    let mut named = props.filter(|v| v.arg(0).as_str() == Some("GlazingAreaFraction"));
    named.next()?.arg(2).as_f64()
}

/// How a door works, as its type or it says.
fn operation<'a>(f: &'a StepFile, e: &'a Entity, ty: Option<u64>) -> Option<&'a str> {
    let of_type = ty
        .and_then(|t| f.get(t))
        .filter(|t| t.name == "IFCDOORTYPE");
    let said = [of_type.map(|t| t.arg(10)), Some(e.arg(11))];
    let mut said = said.into_iter().flatten().filter_map(|v| v.as_enum());
    said.find(|w| *w != "NOTDEFINED")
}

/// How a door opens, by the operation its type or it names, and by where it stands.
fn swing(
    f: &StepFile,
    geo: &mut Solids,
    e: &Entity,
    ty: Option<u64>,
) -> Option<(Point2, Option<bool>)> {
    let left = match operation(f, e, ty)? {
        "SINGLE_SWING_LEFT" => Some(true),
        "SINGLE_SWING_RIGHT" => Some(false),
        "DOUBLE_DOOR_SINGLE_SWING" => None,
        _ => return None,
    };
    let y = geo.placement(e.arg(5))?.ahead();
    (y[2].abs() < 0.01).then(|| (Point2::new(y[0], y[1]), left))
}

/// Section of a run type by its property sets, in file units.
fn section(f: &StepFile, ty: u64) -> Option<Section> {
    let sets = f.get(ty)?.arg(5).as_list()?;
    let props = sets.iter().filter_map(|s| f.follow(s)?.arg(4).as_list());
    let props: Vec<&Entity> = props.flatten().filter_map(|v| f.follow(v)).collect();
    let said = |names: &[&str]| {
        let mut on = props
            .iter()
            .filter(|v| v.arg(0).as_str().is_some_and(|n| names.contains(&n)));
        on.next()?.arg(2).as_f64()
    };
    let wide = said(&["NominalDiameterOrWidth", "NominalDiameter", "NominalWidth"])?;
    Some(match said(&["NominalHeight"]) {
        Some(depth) => Section::Rect { width: wide, depth },
        None => Section::Circle { diameter: wide },
    })
}

/// A duct, pipe or tray by its axis and the section of its type, and the bodies it has here.
/// `None` for one that lacks these or is not level.
fn run(f: &StepFile, geo: &mut Solids, rels: &Rels, e: &Entity) -> Option<(SaidRun, Vec<Prism>)> {
    let lines = geo.axis(e)?;
    let z = lines[0].0[2];
    if lines
        .iter()
        .any(|(a, b)| (a[2] - z).abs() + (b[2] - z).abs() > 1.0)
    {
        return None;
    }
    let to = |v: [f64; 3]| Point2::new(v[0], v[1]);
    let k = geo.scale;
    let (section, height) = match section(f, *rels.types.get(&e.id)?)? {
        Section::Rect { width, depth } => {
            let (width, depth) = (width * k, depth * k);
            (Section::Rect { width, depth }, depth)
        }
        Section::Circle { diameter } => {
            let diameter = diameter * k;
            (Section::Circle { diameter }, diameter)
        }
    };
    let width = match section {
        Section::Rect { width, .. } => width,
        Section::Circle { diameter } => diameter,
    };
    let lines: Vec<_> = lines.iter().map(|(a, b)| (to(*a), to(*b))).collect();
    let tracks: Vec<Track> = lines.iter().map(|(a, b)| Track::line(*a, *b)).collect();
    let body = |v| Prism {
        profile: Profile::poly(v),
        z0: z - height / 2.0,
        z1: z + height / 2.0,
    };
    let solids = bimowl_geom::runs::plans(&tracks, width);
    let medium = rels.medium.get(&e.id).cloned().unwrap_or_default();
    let said = SaidRun {
        lines,
        section,
        medium,
    };
    Some((said, solids.into_iter().map(body).collect()))
}

/// Values of the property sets of a type or an element by their names.
pub(crate) fn props<'a>(
    f: &'a StepFile,
    sets: impl Iterator<Item = &'a Entity>,
) -> HashMap<&'a str, &'a Value> {
    let all = sets.filter_map(|s| s.arg(4).as_list()).flatten();
    let all = all.filter_map(|v| f.follow(v));
    all.filter(|v| v.name == "IFCPROPERTYSINGLEVALUE")
        .filter_map(|v| Some((v.arg(0).as_str()?, v.arg(2))))
        .collect()
}

/// `FireRating` and `AcousticRating` of elements or of their types; the first of a type counts for all of it.
fn ratings(f: &StepFile, rels: &Rels, p: &mut Project, source: &[u64]) {
    let mut done: std::collections::BTreeSet<(Kind, String)> = Default::default();
    for (e, id) in p.elements.iter().zip(source) {
        let Some(name) = e.type_name().filter(|_| FIRE_KINDS.contains(&e.kind())) else {
            continue;
        };
        let key = (e.kind(), name.to_string());
        if done.contains(&key) {
            continue;
        }
        let own = rels.sets.get(id).map(Vec::as_slice).unwrap_or_default();
        let own = own.iter().filter_map(|s| f.get(*s));
        let ty = rels.types.get(id).and_then(|t| f.get(*t));
        let ty = ty.and_then(|t| t.arg(5).as_list()).unwrap_or_default();
        let ty = ty.iter().filter_map(|s| f.follow(s));
        let said = props(f, own.chain(ty));
        let word = |w: &str| said.get(w).and_then(|v| v.as_str());
        let fire = word("FireRating").and_then(Fire::read);
        let sound = word("AcousticRating").filter(|_| SOUND_KINDS.contains(&e.kind()));
        let sound = sound.and_then(Sound::read);
        if fire.is_some() && (sound.is_some() || !SOUND_KINDS.contains(&e.kind())) {
            done.insert(key.clone());
        }
        if let Some(x) = fire {
            p.types.fire.entry(key.clone()).or_insert(x);
        }
        if let Some(x) = sound {
            p.types.sound.entry(key).or_insert(x);
        }
    }
}

/// A piece of furniture: one of ours by what its type says, any other by the box round it.
fn piece(
    f: &StepFile,
    geo: &mut Solids,
    rels: &Rels,
    e: &Entity,
) -> Result<(SaidPiece, Prism), String> {
    let k = geo.scale;
    let ty = rels.types.get(&e.id).and_then(|t| f.get(*t));
    let sets = ty.and_then(|t| t.arg(5).as_list()).unwrap_or_default();
    let kind = props(f, sets.iter().filter_map(|s| f.follow(s)));
    let sets = rels.sets.get(&e.id).map(Vec::as_slice).unwrap_or_default();
    let own = props(f, sets.iter().filter_map(|s| f.get(*s)));
    let long = |of: &HashMap<&str, &Value>, word: &str| Some(of.get(word)?.as_f64()? * k);
    let watts = own.get("OutputCapacity").and_then(|v| v.as_f64());
    let keeps = own
        .get("WaterStorageCapacity")
        .or(own.get("NominalCapacity"))
        .and_then(|v| v.as_f64());
    let word = |w: &str| Some(kind.get(w)?.as_str()?.to_string());
    let product = Product {
        maker: word("Manufacturer"),
        code: word("ArticleNumber"),
        price: kind.get("Price").and_then(|v| v.as_f64()),
        scale: 1.0,
        ..Product::default()
    };
    let known = product.maker.is_some() || product.code.is_some() || product.price.is_some();
    let product = known.then_some(product);
    let shape = kind.get("Shape").and_then(|v| v.as_str());
    let shape = shape
        .and_then(PieceType::built_in)
        .filter(|t| t.shape != "box");
    let size = long(&kind, "NominalLength")
        .zip(long(&kind, "NominalDepth"))
        .zip(long(&kind, "NominalHeight"));
    let (t, spot) = match (shape, size, geo.stands(e)) {
        (Some(t), Some(((width, depth), height)), Some([back, front])) => {
            let t = PieceType {
                shape: t.shape,
                width,
                depth,
                height,
            };
            let left = own.get("ShortArm").and_then(|v| v.as_str()) == Some("left");
            let width = long(&own, "NominalLength").unwrap_or(width);
            (
                t,
                Spot {
                    back,
                    front,
                    width,
                    left,
                    up: 0.0,
                },
            )
        }
        _ => {
            let ([back, front], [width, depth], (z0, z1)) = geo.round(e)?;
            let t = PieceType {
                shape: "box",
                width,
                depth,
                height: z1 - z0,
            };
            (
                t,
                Spot {
                    back,
                    front,
                    width,
                    left: false,
                    up: z0,
                },
            )
        }
    };
    // until it is set in its room
    let at = Frame {
        back: spot.back,
        front: spot.front,
        width: spot.width,
        depth: t.depth,
        left: spot.left,
    };
    let body = furniture::body(&t, &at, spot.up, 0.0);
    let said = SaidPiece {
        t,
        spot,
        watts,
        moves: (kind.get("AirFlowRate").and_then(|v| v.as_f64()))
            .map(|v| (v * 36_000.0).round() / 10.0),
        recovers: kind.get("HeatRecovery").and_then(|v| v.as_f64()),
        litres: keeps.map(|v| (v * 1e4).round() / 10.0),
        product,
    };
    Ok((said, body))
}

/// The part of the way of a roof's water that a segment or terminal is.
fn part(e: &Entity) -> Option<DrainPart> {
    let said = e.arg(4).as_str();
    match e.name.as_str() {
        "IFCPIPESEGMENT" if e.arg(8).as_enum() == Some("GUTTER") => Some(DrainPart::Gutter),
        "IFCPIPESEGMENT" if said == Some("DOWNPIPE") => Some(DrainPart::Pipe),
        "IFCWASTETERMINAL" if e.arg(8).as_enum() == Some("ROOFDRAIN") => {
            Some(match said == Some("OVERFLOW") {
                true => DrainPart::Overflow,
                false => DrainPart::Outlet,
            })
        }
        _ => None,
    }
}

/// What our own file says of it: the line of the water, the side it is on and the sizes of its type.
fn rain(f: &StepFile, geo: &mut Solids, rels: &Rels, e: &Entity, part: DrainPart) -> SaidRain {
    let k = geo.scale;
    let line = geo.axis(e).and_then(|l| {
        let (a, b) = (l.first()?.0, l.last()?.1);
        Some((Point2::new(a[0], a[1]), Point2::new(b[0], b[1])))
    });
    let side = e.arg(3).as_str().and_then(|d| d.strip_prefix("side "));
    SaidRain {
        part,
        line,
        side: side.and_then(Look::parse),
        size: rels
            .types
            .get(&e.id)
            .and_then(|t| section(f, *t))
            .map(|s| match s {
                Section::Rect { width, depth } => Section::Rect {
                    width: width * k,
                    depth: depth * k,
                },
                Section::Circle { diameter } => Section::Circle {
                    diameter: diameter * k,
                },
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
pub(crate) struct Notes(BTreeMap<(&'static str, String, String), (usize, u32, u64)>);

impl Notes {
    pub(crate) fn add(
        &mut self,
        code: &'static str,
        class: &str,
        why: impl Into<String>,
        e: &Entity,
    ) {
        let n = self
            .0
            .entry((code, class.to_string(), why.into()))
            .or_insert((0, e.line, e.id));
        n.0 += 1;
        if e.line < n.1 {
            (n.1, n.2) = (e.line, e.id);
        }
    }
    fn finish(self, file: &str) -> Vec<Diagnostic> {
        let mut v: Vec<Diagnostic> = self
            .0
            .into_iter()
            .map(|((code, class, why), (n, line, id))| {
                let at = if n > 1 { "first " } else { "" };
                let text = format!("{n} {class} {why} ({at}#{id})");
                Diagnostic::warning(file, line, 1, code, text)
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
            stairhead: s.arg(3).as_str() == Some("stairhead"),
            part: (s.arg(3).as_str())
                .and_then(|d| d.strip_prefix("part "))
                .map(String::from),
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
            openings.insert(e.id, geo.body(e).map(|b| b.solids));
        }
    }
    let looks = crate::looks::Looks::read(&f);
    let mut geometry = Geometry::default();
    let mut source = Vec::new();
    let mut said: Vec<Said> = Vec::new();
    let mut boxes = Vec::new();
    let mut used = HashSet::new();
    let mut index: HashMap<u64, usize> = HashMap::new();
    let (terraces, mine) = crate::ground::terraces(&f, &mut geo, &rels.parent, &mut notes);
    geometry.site = terraces;
    geometry.land = crate::ground::land(&f, &mut geo, &mut notes);
    for e in f.entities.iter().filter(|e| !mine.contains(&e.id)) {
        // our own pipes and ducts: whoever has their boiler, meter or shaft finds them again
        if ["IFCPIPESEGMENT", "IFCDUCTSEGMENT"].contains(&e.name.as_str())
            && e.arg(4).as_str() == Some("FOUND")
        {
            continue;
        }
        let sets = rels.sets.get(&e.id).map(Vec::as_slice).unwrap_or_default();
        let own = props(&f, sets.iter().filter_map(|s| f.get(*s)));
        if let Some(x) = crate::fitted::read(&mut geo, e, &own, &mut project.types.lamps) {
            boxes.push(x);
            continue;
        }
        let drain = part(e);
        let kind = drain.map_or_else(|| kind_of(&e.name), |_| Some(Kind::Drain));
        let kind = kind.or_else(|| manifold(&f, &rels, e).then_some(Kind::Piece));
        let mut segment = match kind {
            Some(k) if k.is_run() => run(&f, &mut geo, &rels, e),
            _ => None,
        };
        let Some(kind) = kind.filter(|k| !k.is_run() || segment.is_some()) else {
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
                let why = match e.name.as_str() {
                    "IFCLIGHTFIXTURE" | "IFCOUTLET" | "IFCSWITCHINGDEVICE" | "IFCJUNCTIONBOX" => {
                        "ignored: sockets, switches and lights of other tools are not read, write them with `points`"
                    }
                    _ => "ignored: no such element in bimowl",
                };
                notes.add("W0602", &e.name, why, e);
            }
            continue;
        };
        let kind = match kind {
            Kind::Space if parking(e).is_some() => Kind::Parking,
            Kind::Slab if e.arg(4).as_str() == Some("RAFT") => Kind::Footing,
            k => k,
        };
        if kind == Kind::Opening && rels.filled.contains(&e.id) {
            continue; // the door or window stands for it
        }
        if kind == Kind::Opening && e.arg(4).as_str() == Some("SLEEVE") {
            continue; // our own hole for a duct: cut below, no line of the model
        }
        // the opening a door or window fills, cut back to its host: that is its shape here
        // too, as in our own models
        let hole = rels.fills.get(&e.id).and_then(|o| {
            let v = openings.get(o)?.as_ref().ok()?;
            let host_of = |o| rels.voids.get(o).and_then(|h| f.get(*h));
            let host = host_of(o)
                .and_then(|h| geo.body(h).ok())
                .unwrap_or_default();
            let part = |o| host.solids.iter().map(move |h| inside(o, h));
            let mut cut: Vec<Prism> = v
                .iter()
                .flat_map(part)
                .filter_map(|r| r.ok().flatten())
                .collect();
            join(&mut cut);
            let slab = host_of(o).is_some_and(|h| kind_of(&h.name) == Some(Kind::Slab));
            if slab {
                upright(&mut cut, v);
            }
            Some(if cut.is_empty() { v.clone() } else { cut })
        });
        let furniture = match kind {
            Kind::Piece => match piece(&f, &mut geo, &rels, e) {
                Ok(x) => Some(x),
                Err(why) => {
                    notes.add("W0601", &e.name, format!("skipped: {why}"), e);
                    continue;
                }
            },
            _ => None,
        };
        let made = segment.as_mut().map(|s| std::mem::take(&mut s.1));
        let made = made.or(furniture.as_ref().map(|x| vec![x.1.clone()]));
        let body = match (hole.or(made), openings.get(&e.id)) {
            (Some(v), _) if !v.is_empty() => Ok(Body {
                solids: v,
                ..Body::default()
            }),
            (_, Some(o)) => o.clone().map(|solids| Body {
                solids,
                ..Body::default()
            }),
            _ => whole(&f, &mut geo, &rels, e),
        };
        let Body { solids, cuts, side } = match body {
            Ok(b) if !b.solids.is_empty() => b,
            other => {
                let why = other.err().unwrap_or_else(|| "no body geometry".into());
                notes.add("W0601", &e.name, format!("skipped: {why}"), e);
                continue;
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
        let made_of = rels
            .material
            .get(&e.id)
            .or_else(|| rels.material.get(&ty?))
            .copied();
        let name = made_of.and_then(|m| {
            let all = built(&f, m);
            match core(&all) {
                Some(i) => Some(all[i].material.clone()),
                None => material_name(&f, m),
            }
        });
        let material = name.unwrap_or_default();
        // OverallHeight and OverallWidth
        let size = match kind {
            Kind::Door | Kind::Window => e.arg(9).as_f64().zip(e.arg(8).as_f64()),
            _ => None,
        };
        said.push(Said {
            ty: ty_name,
            size: size
                .filter(|(w, h)| *w > 0.0 && *h > 0.0)
                .map(|(w, h)| (w * scale, h * scale)),
            layers: made_of.and_then(|m| layer_total(&f, m)).map(|t| t * scale),
            built: made_of.map_or_else(Vec::new, |m| {
                let mut all = built(&f, m);
                all.iter_mut().for_each(|l| l.thickness *= scale);
                all
            }),
            side,
            host: None,
            balcony: kind == Kind::Slab
                && e.arg(4)
                    .as_str()
                    .is_some_and(|t| t.eq_ignore_ascii_case("balcony")),
            strip: e.arg(8).as_enum() == Some("STRIP_FOOTING"),
            aisle: parking(e),
            glazing: ty.and_then(|t| glazing(&f, t)),
            look: made_of.and_then(|m| finish(&f, m)),
            worn: ty.and_then(|t| crate::looks::asked(&f, t)),
            stair: ty.and_then(|t| crate::looks::stair(&f, t)),
            swing: (kind == Kind::Door)
                .then(|| swing(&f, &mut geo, e, ty))
                .flatten(),
            slides: kind == Kind::Door
                && operation(&f, e, ty).is_some_and(|w| w.contains("SLIDING")),
            run: segment.map(|s| s.0),
            piece: furniture.map(|x| x.0),
            rain: drain.map(|x| rain(&f, &mut geo, &rels, e, x)),
            room: rels.up(e.id, |id| {
                f.get(id)
                    .filter(|x| x.name == "IFCSPACE")?
                    .arg(2)
                    .as_str()
                    .map(|s| s.replace('/', "_"))
            }),
        });
        let base = e
            .arg(2)
            .as_str()
            .filter(|s| !s.is_empty())
            .map_or_else(|| format!("{kind}-{}", e.id), |s| s.replace('/', "_"));
        let name = unique(&mut used, &base, |n| (level.clone(), kind, n));
        let element = Element {
            level,
            name,
            data: ElementData::Slab(Slab {
                slab_type: String::new(),
                boundary: Vec::new(),
                balcony: false,
                pitch: None,
                dormer: None,
            }), // until `recover`
            arcs: Vec::new(),
        };
        index.insert(e.id, geometry.items.len());
        geometry.items.push(Item {
            parts: Vec::new(),
            layers: Vec::new(),
            worn: Default::default(),
            sides: None,
            slope: None,
            rake: None,
            holes: Vec::new(),
            pitched: None,
            loft: Vec::new(),
            tubes: Vec::new(),
            arcs: Vec::new(),
            glazed: 0,
            id: ElementId::new(&element.level, kind, &element.name),
            kind,
            material,
            solids,
            voids: cuts,
        });
        project.elements.push(element);
        source.push(Source {
            guid: e.arg(0).as_str().unwrap_or_default().to_string(),
            id: e.id,
            line: e.line,
        });
    }

    // cut every opening from its host, in file order
    for e in &f.entities {
        let (Some(host), Some(body)) = (rels.voids.get(&e.id), openings.get(&e.id)) else {
            continue;
        };
        let Some(&host) = index.get(host) else {
            continue;
        };
        let it = &mut geometry.items[host];
        let mut inner = Vec::new();
        let before = it.voids.len();
        match body {
            Err(why) => notes.add("W0603", &e.name, format!("not cut: {why}"), e),
            Ok(v) if v.is_empty() => notes.add("W0603", &e.name, "not cut: no body geometry", e),
            Ok(v) => {
                let missed = v.iter().filter(|o| !cut(it, o, &mut inner)).count();
                if missed > 0 {
                    notes.add("W0603", &e.name, "not cut: shape too complex", e);
                }
            }
        }
        // one hole through a body in layers is still one hole
        let mut cuts = it.voids.split_off(before);
        join(&mut cuts);
        if let (Kind::Wall, Ok(v)) = (it.kind, body) {
            slanted(&mut cuts, &mut inner, v);
        }
        it.voids.append(&mut cuts);
        join(&mut inner);
        if let (Kind::Slab, Ok(v)) = (it.kind, body) {
            upright(&mut inner, v);
        }
        if let Some(&o) = index.get(&e.id) {
            said[o].host = Some(host);
            // what sticks out of the host is not part of the hole
            if !inner.is_empty() {
                geometry.items[o].solids = inner;
            }
        }
    }
    for (door, opening) in &rels.fills {
        let host = rels.voids.get(opening).and_then(|h| index.get(h));
        if let (Some(&d), Some(&h)) = (index.get(door), host) {
            said[d].host = Some(h);
        }
    }
    recover::rooms(&mut geometry);
    recover(&mut project, &geometry, &said);
    joined(&mut project, &rels, &index);
    shafts(&f, &mut project, &rels, &index);
    let ids: Vec<u64> = source.iter().map(|s| s.id).collect();
    let made = (&mut project, &mut geometry);
    crate::worn::rooms(&f, &mut geo, &rels, made, &ids, &mut notes);
    ratings(&f, &rels, &mut project, &ids);
    let stuff: Vec<String> = geometry.items.iter().map(|i| i.material.clone()).collect();
    furniture::set(&project, &mut geometry.items);
    for (it, e) in geometry.items.iter_mut().zip(&project.elements) {
        if let Some(parts) = bimowl_geom::steps::made(&project, e, &it.solids) {
            it.parts = parts;
        }
    }
    // a box is of what the file says
    for ((it, e), m) in geometry.items.iter_mut().zip(&project.elements).zip(stuff) {
        if e.kind() != Kind::Piece {
            continue;
        }
        if it.material.is_empty() {
            let name = e.type_name().unwrap_or_default();
            it.material = furniture::material(&project.types, name).to_string();
        }
        let boxed = e.type_name().and_then(|n| project.types.piece(n));
        if boxed.is_some_and(|t| t.shape == "box") && !m.is_empty() {
            it.parts.iter_mut().for_each(|x| x.material.clone_from(&m));
        }
    }
    for (e, s) in project.elements.iter().zip(&said) {
        if let (Some(w), Some(ty)) = (&s.worn, e.type_name()) {
            let key = (e.kind(), ty.to_string());
            project.types.worn.insert(key, w.clone());
        }
    }
    // colours of materials nobody here knows, or knows in another one
    for (word, finish) in &looks.materials {
        if Finish::built_in(word).is_none_or(|own| own.colour != finish.colour) {
            project.types.looks.insert(word.clone(), *finish);
        }
    }
    bimowl_geom::dress::dress(&project, &mut geometry.items);
    // … and of bodies whose material has none
    for (it, s) in geometry.items.iter_mut().zip(&source) {
        let known = project.types.shows(&it.material) || it.worn != Worn::default();
        if known || !it.layers.is_empty() {
            continue;
        }
        if let Some((word, finish)) = f.get(s.id).and_then(|e| looks.of(&f, e)) {
            it.worn.look = Some(word.clone());
            project.types.looks.entry(word.clone()).or_insert(*finish);
        }
    }
    // windows and doors: frame, panes and look by what their types say
    for ((it, e), s) in geometry.items.iter_mut().zip(&project.elements).zip(&said) {
        let t = &mut project.types;
        let (name, frame, sill) = match &e.data {
            ElementData::Door(d) => (
                &d.door_type,
                t.door.get(&d.door_type).map(|t| &t.frame),
                false,
            ),
            ElementData::Window(w) => (
                &w.window_type,
                t.window.get(&w.window_type).map(|t| &t.frame),
                true,
            ),
            _ => continue,
        };
        let known = s.glazing.is_some() || !it.material.is_empty();
        // it is said of the frame, as in our own models
        it.material.clear();
        if let (Some(f), [one], true) = (frame, it.solids.as_slice(), known) {
            it.parts = frames::in_box(one, f, sill);
        }
        if s.look.is_some() {
            it.worn.look.clone_from(&s.look);
            t.worn.insert((it.kind, name.clone()), it.worn.clone());
        }
    }
    // a leaning column gets its exact body back
    for (it, e) in geometry.items.iter_mut().zip(&project.elements) {
        if let ElementData::Column(c) = &e.data
            && c.lean != Point2::default()
            && let Some(s) = it.solids.first()
        {
            let (z0, z1) = (s.z0, s.z0 + c.height.unwrap_or(0.0));
            let mut body = Rake {
                foot: s.profile.clone(),
                lean: c.lean,
                head: None,
                z0,
                z1,
            };
            // the lowest slice is cut at half its height
            body.foot = body.at(z0 - (s.z1 - s.z0) / 2.0);
            it.rake = Some(body);
        }
    }
    crate::fitted::lines(&f, &mut project, &geometry, &boxes, &mut notes);
    Ok(Import {
        project,
        geometry,
        source,
        schema,
        entities: f.entities.len(),
        diags: notes.finish(file),
    })
}

/// Body of an element; without one of its own, the bodies of its parts (stair flights, wall
/// panels).
pub(crate) fn whole(
    f: &StepFile,
    geo: &mut Solids,
    rels: &Rels,
    e: &Entity,
) -> Result<Body, String> {
    let mut b = geo.body(e)?;
    if b.solids.is_empty() {
        for p in rels.parts.get(&e.id).into_iter().flatten() {
            if let Some(p) = f.get(*p) {
                let mut part = geo.body(p)?;
                b.solids.append(&mut part.solids);
                b.cuts.append(&mut part.cuts);
                b.widen(part.side);
            }
        }
    }
    Ok(b)
}

/// Puts prisms of one outline that stand on each other together.
fn join(all: &mut Vec<Prism>) {
    let mut out: Vec<Prism> = Vec::new();
    for p in all.drain(..) {
        let below = |o: &&mut Prism| (o.z1 - p.z0).abs() < 0.01 && same(&o.profile, &p.profile);
        match out.iter_mut().find(below) {
            Some(o) => o.z1 = p.z1,
            None => out.push(p),
        }
    }
    *all = out;
}

/// A hole through a roof that falls comes in pieces, for each layer of it: one again, if all of
/// `hole` goes through.
fn upright(all: &mut Vec<Prism>, hole: &[Prism]) {
    let ([first, _, ..], [hole]) = (&all[..], hole) else {
        return;
    };
    let steps = all.iter().any(|s| (s.z0 - first.z0).abs() > 0.01);
    // a layer is cut at half its height: the hole's own end, if it is that near
    let end = |cut: f64, own: f64| if (cut - own).abs() < 50.0 { own } else { cut };
    let ring = hull(all.iter().flat_map(|s| points(&s.profile)).collect());
    if steps && (Profile::poly(ring).area() / hole.profile.area() - 1.0).abs() < 0.01 {
        *all = vec![Prism {
            profile: hole.profile.clone(),
            z0: end(all.iter().map(|s| s.z0).fold(f64::MAX, f64::min), hole.z0),
            z1: end(all.iter().map(|s| s.z1).fold(f64::MIN, f64::max), hole.z1),
        }];
    }
}

/// A hole square to a wall that leans: both come in layers, but not in the same ones. The hole is
/// whole if no more is lost than at the edges of the layers.
fn slanted(cuts: &mut Vec<Prism>, inner: &mut Vec<Prism>, hole: &[Prism]) {
    let sum = |all: &[Prism]| all.iter().map(Prism::volume).sum::<f64>();
    if hole.len() > 1 && cuts.len() > 1 && (sum(cuts) / sum(hole) - 1.0).abs() < 0.1 {
        *cuts = hole.to_vec();
        *inner = hole.to_vec();
    }
}

/// Whether two outlines are the same, corner by corner.
fn same(a: &Profile, b: &Profile) -> bool {
    let (Profile::Polygon { outer: a, .. }, Profile::Polygon { outer: b, .. }) = (a, b) else {
        return a == b;
    };
    let near = |p: &Point2| {
        b.iter()
            .any(|q| (p.x - q.x).abs() < 0.01 && (p.y - q.y).abs() < 0.01)
    };
    a.len() == b.len() && a.iter().all(near)
}

/// Cuts `void` from an item: through a slab as a hole of its profile, else as a void prism.
/// The parts inside the item go to `inner`; `false` if some solid could not be intersected.
fn cut(it: &mut Item, void: &Prism, inner: &mut Vec<Prism>) -> bool {
    let mut ok = true;
    for s in &mut it.solids {
        match inside(void, s) {
            // a hole in a curved wall: piece by piece
            Err(()) => match slices(void) {
                Some(v) => {
                    let cut = v.iter().map(|v| inside(v, s));
                    let mut cut: Vec<_> = cut.filter_map(|x| x.unwrap_or_default()).collect();
                    // what the chords of the wall leave out is not less of a hole
                    let area: f64 = cut.iter().map(|v| v.profile.area()).sum();
                    if area > 0.8 * void.profile.area() {
                        cut.truncate(1);
                        cut[0].profile = void.profile.clone();
                    }
                    inner.extend(cut.iter().cloned());
                    it.voids.extend(cut);
                }
                None => ok = false,
            },
            Ok(None) => {}
            Ok(Some(v)) => {
                inner.push(v.clone());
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
