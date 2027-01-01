// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What one sees: the looks our types ask for, colours of materials, and those other tools give
//! to bodies.

use crate::step::{Entity, StepFile, Value};
use bimowl_core::model::{Finish, StairType, Worn};
use std::collections::{BTreeMap, HashMap};

/// Colours of a file.
#[derive(Default)]
pub(crate) struct Looks {
    /// Of materials, by name.
    pub materials: BTreeMap<String, Finish>,
    /// Of bodies, by entity.
    bodies: HashMap<u64, (String, Finish)>,
}

impl Looks {
    pub fn read(f: &StepFile) -> Looks {
        let mut out = Looks::default();
        for e in &f.entities {
            match e.name.as_str() {
                "IFCSTYLEDITEM" => {
                    if let (Some(body), Some(x)) = (e.arg(0).as_id(), style(f, e)) {
                        out.bodies.insert(body, x);
                    }
                }
                "IFCMATERIALDEFINITIONREPRESENTATION" => {
                    let name = f.follow(e.arg(3)).and_then(|m| m.arg(0).as_str());
                    let items = each(f, e.arg(2)).flat_map(|r| each(f, r.arg(3)));
                    if let (Some(name), Some(x)) = (name, items.filter_map(|i| style(f, i)).next())
                    {
                        out.materials.insert(name.to_string(), x.1);
                    }
                }
                _ => {}
            }
        }
        out
    }

    /// The colour of the first body of an element that has one.
    pub fn of(&self, f: &StepFile, e: &Entity) -> Option<&(String, Finish)> {
        if self.bodies.is_empty() {
            return None;
        }
        let shape = f.follow(e.arg(6))?;
        let items = each(f, shape.arg(2)).flat_map(|r| each(f, r.arg(3)));
        items
            .flat_map(|i| {
                let source = match i.name.as_str() {
                    "IFCMAPPEDITEM" => f.follow(i.arg(0)).and_then(|m| f.follow(m.arg(1))),
                    _ => None,
                };
                let within = source.map(|r| each(f, r.arg(3)).map(|x| x.id).collect());
                let within: Vec<u64> = within.unwrap_or_default();
                std::iter::once(i.id).chain(within)
            })
            .find_map(|id| self.bodies.get(&id))
    }
}

/// The entities of a list.
fn each<'a>(f: &'a StepFile, v: &'a Value) -> impl Iterator<Item = &'a Entity> {
    let l = v.as_list().unwrap_or_default();
    l.iter().filter_map(|x| f.follow(x))
}

/// Name and colour of a styled item.
fn style(f: &StepFile, item: &Entity) -> Option<(String, Finish)> {
    // files of IFC2X3 have an assignment between
    let styles = each(f, item.arg(1)).flat_map(|s| match s.name.as_str() {
        "IFCPRESENTATIONSTYLEASSIGNMENT" => each(f, s.arg(0)).collect(),
        _ => vec![s],
    });
    let mut faces = styles.filter(|s| s.name == "IFCSURFACESTYLE");
    let s = faces.next()?;
    let shade = ["IFCSURFACESTYLESHADING", "IFCSURFACESTYLERENDERING"];
    let shade = each(f, s.arg(2)).find(|x| shade.contains(&x.name.as_str()))?;
    let rgb = f.follow(shade.arg(0))?;
    let part = |i: usize| (rgb.arg(i).as_f64().unwrap_or(0.8).clamp(0.0, 1.0) * 255.0).round();
    let colour = [part(1), part(2), part(3)].map(|c| c as u8);
    let clear = shade.arg(1).as_f64().unwrap_or(0.0).clamp(0.0, 1.0);
    let [r, g, b] = colour;
    let name = s.arg(0).as_str().filter(|n| !n.is_empty());
    let name = name.map_or_else(|| format!("{r:02x}{g:02x}{b:02x}"), str::to_string);
    let finish = Finish {
        colour,
        rough: 0.8,
        metal: 0.0,
        opacity: 1.0 - clear,
        texture: None,
        joints: None,
    };
    Some((name, finish))
}

/// The looks our own files name at a type.
pub(crate) fn asked(f: &StepFile, ty: u64) -> Option<Worn> {
    let set = each(f, f.get(ty)?.arg(5))
        .find(|s| s.name == "IFCPROPERTYSET" && s.arg(2).as_str() == Some("Bimowl_Looks"))?;
    let mut worn = Worn::default();
    for x in each(f, set.arg(4)) {
        let word = f.follow(x.arg(3)).and_then(|m| m.arg(0).as_str());
        let word = word.map(str::to_string);
        match x.arg(0).as_str() {
            Some("Look") => worn.look = word,
            Some("OutsideLook") => worn.outside = word,
            Some("InsideLook") => worn.inside = word,
            _ => {}
        }
    }
    Some(worn)
}

/// What our own files say of a type of stair besides its material.
pub(crate) fn stair(f: &StepFile, ty: u64) -> Option<StairType> {
    let set = each(f, f.get(ty)?.arg(5))
        .find(|s| s.name == "IFCPROPERTYSET" && s.arg(2).as_str() == Some("Bimowl_Stair"))?;
    let mut t = StairType {
        material: String::new(),
        thickness: 0.0,
        open: false,
        strings: String::new(),
    };
    for x in each(f, set.arg(4)) {
        match x.arg(0).as_str() {
            Some("Thickness") => t.thickness = x.arg(2).as_f64().unwrap_or_default(),
            Some("Open") => t.open = x.arg(2).as_enum() == Some("T"),
            Some("Strings") => {
                let word = f.follow(x.arg(3)).and_then(|m| m.arg(0).as_str());
                t.strings = word.unwrap_or_default().to_string();
            }
            _ => {}
        }
    }
    Some(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_of_other_tools_are_read() {
        let text = "ISO-10303-21;\nHEADER;\nFILE_SCHEMA(('IFC2X3'));\nENDSEC;\nDATA;\n\
            #1=IFCCOLOURRGB($,1.,0.5,0.);\n\
            #2=IFCSURFACESTYLERENDERING(#1,0.25,$,$,$,$,$,$,.FLAT.);\n\
            #3=IFCSURFACESTYLE('Render orange',.BOTH.,(#2));\n\
            #4=IFCPRESENTATIONSTYLEASSIGNMENT((#3));\n\
            #5=IFCEXTRUDEDAREASOLID($,$,$,1.);\n\
            #6=IFCSTYLEDITEM(#5,(#4),$);\n\
            #7=IFCSHAPEREPRESENTATION($,'Body','SweptSolid',(#5));\n\
            #8=IFCREPRESENTATIONMAP($,#7);\n\
            #9=IFCMAPPEDITEM(#8,$);\n\
            #10=IFCSHAPEREPRESENTATION($,'Body','MappedRepresentation',(#9));\n\
            #11=IFCPRODUCTDEFINITIONSHAPE($,$,(#10));\n\
            #12=IFCWALL('g',$,'w',$,$,$,#11,$,$);\n\
            ENDSEC;\nEND-ISO-10303-21;\n";
        let f = crate::step::parse("a.ifc", text).unwrap();
        let looks = Looks::read(&f);
        let (name, x) = looks.of(&f, f.get(12).unwrap()).unwrap();
        assert_eq!(name, "Render orange");
        assert_eq!((x.colour, x.opacity), ([255, 128, 0], 0.75));
        assert!(looks.materials.is_empty());
    }
}
