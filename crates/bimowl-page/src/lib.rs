// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A page to choose a home on: one HTML file with the building in 3D (web/viewer.mjs), a plan of
//! every home, areas, sides, hours of sun, state and price. It asks no server for anything.

mod deflate;
#[cfg(test)]
mod tests;

pub use deflate::deflate;

use bimowl_core::json::Json;
use bimowl_core::model::{Point2, Project};
use bimowl_draw::board;
use bimowl_draw::colour::{By, Palette, base64, called, called_in};
use bimowl_geom::{Geometry, Profile};
use bimowl_homes::state::States;
use bimowl_homes::{Home, Size};

const PAGE: &str = include_str!("page.html");
const CODE: &str = include_str!("page.mjs");
const VIEWER: &str = include_str!("../../../web/viewer.mjs");

/// Words of the page; `assets/rooms.txt` has them in every language of a model.
#[rustfmt::skip]
const WORDS: &[&str] = &[
    "free", "held", "sold", "onlyfree", "any", "storey", "balconies", "price", "sun", "sunnote",
    "hours", "dec", "mar", "jun", "back", "nofit", "touch", "no3d", "asof", "building", "fromtop",
    "homes", "rooms", "net", "gross", "looks", "type", "level", "m2",
];

/// What the page shows besides the model.
pub struct Extra<'a> {
    /// The mark of the office, the text of an SVG file.
    pub logo: Option<&'a str>,
    pub palette: &'a Palette,
    /// What the floors of a home show.
    pub by: &'a dyn Fn(&Home) -> By,
    /// Hours of sun on 21 December, 21 March and 21 June, for each home.
    pub sun: Option<&'a [Option<[f64; 3]>]>,
    /// Currency, and what each home is offered for in hundredths.
    pub prices: Option<(&'a str, Vec<Option<i64>>)>,
    pub states: Option<&'a States>,
}

fn num(v: f64, to: f64) -> Json {
    Json::Num((v * to).round() / to)
}

fn texts<'a>(v: impl IntoIterator<Item = &'a str>) -> Json {
    Json::Arr(v.into_iter().map(Json::str).collect())
}

/// The bodies of a home for the picture: level, foot and head (mm), and for each room its
/// outline and the triangles of its floor, all in whole millimetres.
fn bodies(p: &Project, g: &Geometry, h: &Home) -> Json {
    let flat = |v: &[Point2]| -> Json {
        let v = v.iter().flat_map(|q| [q.x.round(), q.y.round()]);
        Json::Arr(v.map(Json::Num).collect())
    };
    let one = |i: &usize| {
        let s = g.items[*i].solids.first()?;
        let Profile::Polygon { outer, holes } = &s.profile else {
            return None;
        };
        let level = p
            .levels
            .iter()
            .position(|l| l.name == p.elements[*i].level)?;
        let tris: Vec<Point2> = bimowl_glb::glb::triangulate(outer, holes)
            .into_iter()
            .flatten()
            .collect();
        Some(Json::obj([
            ("level", Json::Num(level as f64)),
            ("z", Json::Arr(vec![num(s.z0, 1.0), num(s.z1, 1.0)])),
            ("ring", flat(outer)),
            ("floor", flat(&tris)),
        ]))
    };
    Json::Arr(h.rooms.iter().filter_map(one).collect())
}

/// The page, or `None` without homes.
pub fn write(p: &Project, g: &Geometry, homes: &[(Home, Size)], x: &Extra) -> Option<String> {
    if homes.is_empty() {
        return None;
    }
    let floors = board::floors(p, g, homes);
    let mut plans: Vec<(String, Json)> = Vec::new();
    let one = |(i, (h, s)): (usize, &(Home, Size))| {
        let shown = board::home(p, g, (h, s), x.palette, (x.by)(h), (Some(&floors), &[]));
        let shown = shown.into_iter().filter_map(|d| {
            let text = String::from_utf8(d.bytes).ok()?;
            // homes above each other have the same drawing
            let k = plans.iter().position(|q| q.0 == text).unwrap_or_else(|| {
                let size = Json::Arr(vec![num(d.size.0, 10.0), num(d.size.1, 10.0)]);
                plans.push((text, size));
                plans.len() - 1
            });
            let rooms = d.below.split("  ").filter(|t| !t.is_empty());
            Some(Json::obj([
                ("plan", Json::Num(k as f64)),
                ("rooms", texts(rooms)),
            ]))
        });
        let shown: Vec<Json> = shown.collect();
        let areas = h.rooms.iter().zip(&s.rooms).filter_map(|(i, a)| {
            let bimowl_core::model::ElementData::Space(r) = &p.elements[*i].data else {
                return None;
            };
            let name = Json::str(called(p, &r.usage));
            Some(Json::Arr(vec![name, num(*a, 10.0)]))
        });
        let hours = |v: &[Option<[f64; 3]>]| {
            v[i].map_or(Json::Null, |v| {
                Json::Arr(v.iter().map(|h| num(*h, 10.0)).collect())
            })
        };
        let price = x.prices.as_ref().and_then(|x| x.1[i]);
        Json::obj([
            ("id", Json::str(h.id())),
            ("name", Json::str(board::title(p, h))),
            ("type", h.kind.as_ref().map_or(Json::Null, Json::str)),
            ("rooms", h.mix.map_or(Json::Null, |_| Json::str(h.plan()))),
            ("levels", texts(h.levels.iter().map(String::as_str))),
            ("net", num(s.net, 100.0)),
            ("gross", num(s.gross, 100.0)),
            ("balcony", num(s.open, 100.0)),
            (
                "looks",
                Json::Arr(
                    s.sides
                        .iter()
                        .map(|d| Json::str(called_in(p, &format!("@{}", d.0))))
                        .collect(),
                ),
            ),
            ("sun", x.sun.map_or(Json::Null, hours)),
            (
                "price",
                price.map_or(Json::Null, |v| num(v as f64 / 100.0, 100.0)),
            ),
            (
                "state",
                x.states.map_or(Json::Null, |s| Json::str(s.all[i].name())),
            ),
            ("areas", Json::Arr(areas.collect())),
            ("plans", Json::Arr(shown)),
            ("bodies", bodies(p, g, h)),
        ])
    };
    let homes: Vec<Json> = homes.iter().enumerate().map(one).collect();
    let words = WORDS.iter().map(|w| {
        let said = called_in(p, &format!("@{w}"));
        (w.to_string(), Json::Str(said))
    });
    let level = |l: &bimowl_core::model::Level| {
        Json::obj([
            ("name", Json::str(l.name.as_str())),
            ("at", num(l.elevation, 1.0)),
        ])
    };
    let language = match p.language.as_str() {
        "" => "en",
        l => l,
    };
    let opt = |s: Option<&str>| s.map_or(Json::Null, Json::str);
    let data = Json::obj([
        ("name", Json::str(p.name.as_str())),
        ("language", Json::str(language)),
        ("office", opt(p.office.as_ref().map(|o| o.name.as_str()))),
        ("logo", opt(x.logo)),
        ("currency", opt(x.prices.as_ref().map(|c| c.0))),
        ("asof", opt(x.states.and_then(|s| s.date.as_deref()))),
        ("words", Json::Obj(words.collect())),
        ("levels", Json::Arr(p.levels.iter().map(level).collect())),
        ("homes", Json::Arr(homes)),
        (
            "plans",
            Json::Arr(
                plans
                    .into_iter()
                    .map(|(t, size)| Json::obj([("svg", Json::Str(t)), ("size", size)]))
                    .collect(),
            ),
        ),
    ]);
    let pack = |b: &[u8]| base64(&deflate(b));
    // one script: a page from a folder may not load another file
    let code = format!(
        "{}\n{CODE}",
        VIEWER.replace("\nexport function", "\nfunction")
    );
    let title = p.name.replace('&', "&amp;").replace('<', "&lt;");
    let page = PAGE
        .replace("{{language}}", language)
        .replace("{{title}}", &title)
        .replace("{{code}}", &code)
        .replace("{{homes}}", &pack(data.to_string().as_bytes()))
        .replace("{{model}}", &pack(&bimowl_glb::glb::write(p, None)));
    Some(page)
}
