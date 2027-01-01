// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Pictures of the shots of a model. Blender does the rendering as a separate process (D-017,
//! D-066): it gets the GLB, a small JSON with camera and light, and a script of ours. Nothing of
//! it is linked or shipped; GLB and SVG preview work without it.

use bimowl_core::math::Exact;
mod around;
pub mod assets;
pub mod film;
pub mod lamps;
pub mod pipes;
pub mod plan;
mod products;
mod room;
mod things;

pub use things::{Things, Want};

use bimowl_core::model::{Finish, Mood, Project, Shot, TEXTURES};
use bimowl_geom::Geometry;
use bimowl_geom::shots::{Camera, camera};
use bimowl_geom::sun::Sun;
use lamps::Lamp;
use std::path::{Path, PathBuf};
use std::process::Command;

const SCRIPT: &str = concat!(
    include_str!("room.py"),
    include_str!("outside.py"),
    include_str!("render.py")
);
/// Light of a shot that names no time: a clear mid-morning, the sun behind the camera's left.
const HIGH: f64 = 40.0;
const ASIDE: f64 = 50.0;
/// Textures of the ground; the hard ones get wet.
const GROUND: [&str; 4] = ["asphalt", "paving", "earth", "grass"];
/// Longest side of a draft in pixels.
const DRAFT: f64 = 640.0;
/// The same for a draft of a film.
const ROUGH: f64 = 480.0;

/// How good a picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quality {
    /// Small and with few samples, to check light and framing.
    Draft,
    /// Smaller still: a draft of a film has hundreds of pictures.
    Rough,
    Full,
}

/// Pixels of the picture.
pub fn size(c: &Camera, q: Quality) -> (u32, u32) {
    let (w, h) = c.size;
    let longest = f64::from(w.max(h));
    let most = match q {
        Quality::Rough => ROUGH,
        Quality::Draft => DRAFT,
        Quality::Full => longest,
    };
    if longest <= most {
        return c.size;
    }
    let k = |v: u32| (f64::from(v) * most / longest).round().max(1.0) as u32;
    (k(w), k(h))
}

fn sun(c: &Camera) -> Sun {
    c.sun.unwrap_or_else(|| {
        let ahead = c.forward[0].arctangent2(c.forward[1]).to_degrees();
        Sun {
            altitude: HIGH,
            azimuth: (ahead + 180.0 + ASIDE).rem_euclid(360.0),
        }
    })
}

/// A text of the job, as JSON.
pub fn text(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c < ' ' => out += &format!("\\u{:04x}", c as u32),
            c => out.push(c),
        }
    }
    out + "\""
}

fn list(v: impl IntoIterator<Item = f64>) -> String {
    // six decimals of a metre or of a unit vector are more than enough
    let r = |v: f64| {
        let v = (v * 1e6).round() / 1e6;
        if v == 0.0 { 0.0 } else { v }
    };
    let all: Vec<String> = v.into_iter().map(|v| r(v).to_string()).collect();
    format!("[{}]", all.join(","))
}

/// Every look and material word the GLB may name, with its finish.
fn surfaces(p: &Project) -> Vec<(&str, Finish)> {
    let words = ["glass", "masonry", "gypsum", "timber"];
    let words = TEXTURES.into_iter().chain(words);
    let mut all: Vec<&str> = p
        .types
        .looks
        .keys()
        .map(String::as_str)
        .chain(words)
        .collect();
    all.sort();
    all.dedup();
    all.into_iter().map(|w| (w, p.types.finish(w))).collect()
}

/// What a mood means in numbers.
struct Light {
    exposure: f64,
    /// Temperature that looks white, in kelvin.
    white: u32,
    /// Strength of the sun; 0 is off.
    sun: f64,
    /// Strength of the lamps; 0 is off.
    lamps: f64,
    /// From 0 for dry ground to 1 for puddles.
    wet: f64,
    /// How bright a still of a room shall be; its exposure follows from the picture itself.
    meter: f64,
}

fn light(mood: Mood, inside: bool) -> Light {
    // a room gets its light through the windows only, unless its lamps are on
    let (exposure, white, sun, lamps, wet) = match (mood, inside) {
        (Mood::Day, false) => (0.3, 6500, 3.2, 0.0, 0.0),
        (Mood::Day, true) => (3.6, 9500, 3.2, 0.0, 0.0),
        (Mood::Dusk, false) => (0.6, 6500, 0.0, 18.0, 1.0),
        (Mood::Dusk, true) => (0.4, 4500, 0.0, 18.0, 1.0),
        (Mood::Overcast, false) => (0.3, 6500, 0.0, 7.0, 0.0),
        (Mood::Overcast, true) => (2.0, 5500, 0.0, 7.0, 0.0),
    };
    Light {
        exposure,
        white,
        sun,
        lamps,
        wet,
        meter: match mood {
            Mood::Day => 0.36,
            Mood::Overcast => 0.30,
            Mood::Dusk => 0.23,
        },
    }
}

/// How bright the photographed sky of a mood is taken.
fn brightness(mood: Mood) -> f64 {
    match mood {
        Mood::Dusk => 0.22,
        _ => 0.6,
    }
}

/// One picture in the JSON for render.py.
fn frame(c: &Camera, inside: bool, still: bool, out: &str) -> String {
    let mut s = sun(c);
    if c.mood == Mood::Dusk {
        // it has just set, whatever the clock says; its side of the sky still glows
        s.altitude = 0.0;
    }
    let Light {
        exposure,
        white,
        sun,
        lamps,
        wet,
        meter,
    } = light(c.mood, inside);
    // pictures of a film are not measured one by one: they would flicker
    let meter = if inside && still { meter } else { 0.0 };
    format!(
        "{{\"out\":{},\"mood\":\"{}\",\"exposure\":{exposure},\"white\":{white},\"meter\":{meter},\
         \"sun_strength\":{sun},\"lamps\":{lamps},\"wet\":{wet},\
         \"sun\":{{\"altitude\":{:.3},\"azimuth\":{:.3}}},\
         \"camera\":{{\"eye\":{},\"forward\":{},\"up\":{},\"right\":{},\"focal\":{:.3},\"shift\":{:.6}}}}}",
        text(out),
        c.mood,
        s.altitude,
        s.azimuth,
        list(c.eye.map(|v| v / 1000.0)),
        list(c.forward),
        list(c.up),
        list(c.right()),
        c.focal,
        c.shift,
    )
}

/// The lamps of the garden for a picture of the evening: place, way, lumens and what each is.
fn garden(p: &Project, g: &Geometry, mood: Mood) -> String {
    if mood == Mood::Day {
        return String::new();
    }
    let all = bimowl_geom::garden::lamps(p, &g.items);
    let all = all.into_iter().map(|l| {
        let kind = l.kind as usize as f64;
        let at = [l.at.x, l.at.y, l.z].map(|v| v / 1000.0);
        list(at.into_iter().chain(l.way).chain([l.lumens, kind]))
    });
    all.collect::<Vec<_>>().join(",")
}

/// Whose inside is looked at, what is around the plot and the lamps of the garden, as part of that JSON.
fn scene(room: Option<String>, around: Option<around::Around>, garden: &str) -> String {
    let null = || "null".to_string();
    format!(
        "\"garden\":[{garden}],\"room\":{},\"around\":{}",
        room.unwrap_or_else(null),
        around.map_or_else(null, |a| a.json())
    )
}

/// The JSON render.py reads: the model once, then a camera for every picture.
fn job(
    p: &Project,
    lamps: &[Lamp],
    (w, h): (u32, u32),
    q: Quality,
    glb: &str,
    scene: &str,
    frames: &[String],
) -> String {
    let (mut glass, mut patterns, mut edges) = (Vec::new(), Vec::new(), Vec::new());
    let mut joints = Vec::new();
    let packs: Vec<assets::Asset> = assets::all().into_iter().filter(|a| a.cached()).collect();
    for (name, f) in surfaces(p) {
        let colour = list(f.colour.map(bimowl_glb::glb::linear));
        // what a building is made of has edges that catch the light; ground has none
        if f.opacity == 1.0 && !GROUND.contains(&f.texture.unwrap_or_default()) {
            edges.push(text(name));
        }
        let head = format!("{{\"name\":{},\"colour\":{colour}", text(name));
        // a pattern of bricks has its own
        if let Some(j) = f.joints.filter(|_| f.texture != Some("brick")) {
            joints.push(format!(
                "{{\"name\":{},\"wide\":{},\"high\":{},\"seam\":{},\"wood\":{}}}",
                text(name),
                j.wide / 1000.0,
                j.high / 1000.0,
                f.metal > 0.3,
                f.texture == Some("wood")
            ));
        }
        if f.opacity < 1.0 {
            glass.push(head + "}");
        } else if let Some(a) = packs.iter().find(|a| Some(a.texture) == f.texture)
            && let Some(file) = a.file()
        {
            patterns.push(format!(
                "{head},\"joints\":{},\"painted\":{},\"rough\":{},\"pack\":{},\"size\":{}}}",
                a.texture == "brick",
                a.texture == "plaster",
                f.rough,
                text(&file.to_string_lossy()),
                list([a.size.0 / 1000.0, a.size.1 / 1000.0])
            ));
        }
    }
    let trees = bimowl_geom::site::trees(p);
    let trees = trees
        .iter()
        .map(|t| list([t.at.x, t.at.y, t.z, t.height].map(|v| v / 1000.0)));
    let trees = trees.collect::<Vec<_>>().join(",");
    let planted = bimowl_geom::borders::sprigs(p).into_iter().map(|s| {
        let yes = |b: bool| if b { 1.0 } else { 0.0 };
        let (long, thick, high) = s.size;
        let m = [s.at.x, s.at.y, s.z, long, thick, high].map(|v| v / 1000.0);
        list(m.into_iter().chain([yes(s.flat), yes(s.hedge)]))
    });
    let planted = planted.collect::<Vec<_>>().join(",");
    let skies = assets::skies().into_iter().filter(assets::Sky::cached);
    let skies = skies.filter_map(|s| {
        let file = text(&s.file()?.to_string_lossy());
        Some(format!(
            "\"{}\":{{\"file\":{file},\"glow\":{},\"strength\":{}}}",
            s.mood,
            s.glow,
            brightness(s.mood)
        ))
    });
    let lamps = lamps.iter().map(|l| {
        let kind = |b: bool| if b { 1.0 } else { 0.0 };
        let at = l.at.map(|v| v / 1000.0);
        let (lumens, wide) = l.own.unwrap_or_default();
        let own = [kind(l.small), kind(l.warm), lumens, wide / 1000.0];
        list(at.into_iter().chain(own))
    });
    let (samples, noise) = match q {
        Quality::Rough => (24, 0.2),
        Quality::Draft => (48, 0.1),
        Quality::Full => (128, 0.03),
    };
    format!(
        "{{\"glb\":{},\"size\":[{w},{h}],\"samples\":{samples},\"noise\":{noise},\
         \"sky_strength\":0.12,\"skies\":{{{}}},\"lamps\":[{}],\"edges\":[{}],\
         \"glass\":[{}],\"patterns\":[{}],\"joints\":[{}],\"trees\":[{trees}],\"planted\":[{planted}],\"products\":[{}],{scene},\"frames\":[{}]}}",
        text(glb),
        skies.collect::<Vec<_>>().join(","),
        lamps.collect::<Vec<_>>().join(","),
        edges.join(","),
        glass.join(","),
        patterns.join(","),
        joints.join(","),
        products::products(p),
        frames.join(",")
    )
}

/// The Blender to run: the one asked for, `BIMOWL_BLENDER`, the one of setup-blender.sh, or the
/// one on PATH.
pub fn find(asked: Option<&str>) -> Option<PathBuf> {
    // a web page starts no other program, and asking for its PATH panics
    if cfg!(target_os = "wasi") {
        return None;
    }
    if let Some(p) = asked {
        return Some(p.into());
    }
    let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty());
    if let Some(p) = var("BIMOWL_BLENDER") {
        return Some(p.into());
    }
    let cached = cache().map(|c| c.join("blender/blender"));
    let path = var("PATH").unwrap_or_default();
    let on_path = std::env::split_paths(&path)
        .flat_map(|d| [d.join("blender"), d.join("blender.exe")])
        .collect::<Vec<_>>();
    cached.into_iter().chain(on_path).find(|p| p.is_file())
}

/// Where setup-blender.sh and `bimowl assets fetch` put things.
pub(crate) fn cache() -> Option<PathBuf> {
    let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty());
    let home = || var("HOME").or_else(|| var("USERPROFILE"));
    let cache = var("XDG_CACHE_HOME").map(PathBuf::from);
    let cache = cache.or_else(|| Some(Path::new(&home()?).join(".cache")));
    Some(cache?.join("bimowl"))
}

/// A folder for the files Blender reads and writes, gone afterwards.
pub struct Scratch(PathBuf);

impl Scratch {
    pub fn new(what: &str) -> Result<Scratch, String> {
        let name = format!("bimowl-{what}-{}", std::process::id());
        let dir = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&dir)
            .map_err(|e| format!("cannot write {}: {e}", dir.display()))?;
        Ok(Scratch(dir))
    }

    pub fn name(&self, file: &str) -> String {
        self.0.join(file).to_string_lossy().into_owned()
    }

    /// Writes a file and gives its full name.
    pub fn write(&self, file: &str, bytes: &[u8]) -> Result<String, String> {
        let name = self.name(file);
        std::fs::write(&name, bytes).map_err(|e| format!("cannot write {name}: {e}"))?;
        Ok(name)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Runs a script of ours in Blender and gives what it said; the error is one line.
pub fn blender(program: &Path, script: &str, input: &str) -> Result<String, String> {
    let ran = Command::new(program)
        .args([
            "--background",
            "--factory-startup",
            "--python-exit-code",
            "1",
        ])
        .args(["--python", script, "--", input])
        .output()
        .map_err(|e| format!("cannot run {}: {e}", program.display()))?;
    if ran.status.success() {
        return Ok(String::from_utf8_lossy(&ran.stdout).into_owned());
    }
    let all = [ran.stdout, ran.stderr].concat();
    let all = String::from_utf8_lossy(&all);
    let last = all.lines().rev();
    let last = last.filter(|l| !l.contains("script failed"));
    let mut last = last;
    let last = last.find(|l| l.contains("Error"));
    let last = last.or(all.lines().last()).unwrap_or("no output");
    Err(format!("Blender failed: {}", last.trim()))
}

/// The lamps these moods need: none by day.
fn lit(p: &Project, g: &Geometry, moods: impl IntoIterator<Item = Mood>) -> Vec<Lamp> {
    match moods.into_iter().any(|m| m != Mood::Day) {
        true => lamps::lamps(p, g),
        false => Vec::new(),
    }
}

/// Renders `shot` to the PNG `out`; the error is one line for the user.
pub fn render(
    p: &Project,
    g: &Geometry,
    shot: &Shot,
    q: Quality,
    bare: bool,
    program: &Path,
    out: &Path,
) -> Result<(), String> {
    let (picture, _) = take(p, g, shot, q, bare, program, None)?;
    let picture = picture.ok_or("Blender wrote no picture")?;
    std::fs::write(out, picture).map_err(|e| format!("cannot write {}: {e}", out.display()))
}

/// The picture of `shot` and what stands where in it; the things alone when the picture is there
/// already.
pub fn take(
    p: &Project,
    g: &Geometry,
    shot: &Shot,
    q: Quality,
    bare: bool,
    program: &Path,
    things: Option<Want>,
) -> Result<(Option<Vec<u8>>, Option<Things>), String> {
    let c = camera(p, g, shot).ok_or("the model has nothing to look at")?;
    let tmp = Scratch::new("render")?;
    let glb = tmp.write("model.glb", &bimowl_glb::glb::write(p, None))?;
    let png = tmp.name("shot.png");
    let inside = !bimowl_geom::shots::outside(p, g, shot);
    let lamps = lit(p, g, [c.mood]);
    let room = inside.then(|| room::room(p, g, &c, bare));
    let around = (!bare).then(|| around::around(p, g, &[&c], inside));
    let scene = scene(room, around.flatten(), &garden(p, g, c.mood));
    let frame = frame(&c, inside, true, &png);
    let mut job = job(p, &lamps, size(&c, q), q, &glb, &scene, &[frame]);
    let map = tmp.name("things");
    if let Some(want) = things {
        job = things::ask(&job, &map, want == Want::Only);
    }
    let job = tmp.write("job.json", job.as_bytes())?;
    blender(program, &tmp.write("render.py", SCRIPT.as_bytes())?, &job)?;
    let read = |f: &str| std::fs::read(f).map_err(|e| format!("Blender wrote no picture: {e}"));
    let picture = match things {
        Some(Want::Only) => None,
        _ => Some(untitled(&read(&png)?)),
    };
    let things = things.map(|_| Things::read(&read(&map)?)).transpose()?;
    Ok((picture, things))
}

/// A PNG without its text chunks: Blender writes date and render time there, and the same model
/// shall give the same bytes.
fn untitled(png: &[u8]) -> Vec<u8> {
    let (mut out, mut rest) = (Vec::with_capacity(png.len()), png);
    if let Some((signature, chunks)) = png.split_at_checked(8) {
        out.extend(signature);
        rest = chunks;
    }
    // length, kind, data, checksum
    while let Some(head) = rest.first_chunk::<8>() {
        let length = u32::from_be_bytes([head[0], head[1], head[2], head[3]]) as usize;
        let Some((chunk, after)) = rest.split_at_checked(length.saturating_add(12)) else {
            break;
        };
        if ![b"tEXt", b"zTXt", b"iTXt", b"tIME"].contains(&&[head[4], head[5], head[6], head[7]]) {
            out.extend(chunk);
        }
        rest = after;
    }
    out.extend(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimowl_core::resolve::{MemLoader, load};

    const SRC: &str = "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\n\
        look tint colour \"ff0000\" opacity 0.5\nlook plain colour \"00ff00\"\n\
        type wall W thickness 200 material concrete look tint\n\
        shot a from s distance 10000 lens 30\n\
        shot b in L/space/living look n size 400x300\n\
        template t\n  wall W along *\n  space living within A/1 .. B/2 as living\n";

    fn model() -> (Project, Geometry) {
        let l = MemLoader([("t.bimowl".to_string(), SRC.to_string())].into());
        let (p, d) = load("t.bimowl", &l);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        let g = bimowl_geom::build(&p);
        (p, g)
    }

    #[test]
    fn the_job_says_where_the_camera_stands() {
        let (p, g) = model();
        let c = camera(&p, &g, &p.shots[0]).unwrap();
        let j = job(
            &p,
            &lamps::lamps(&p, &g),
            size(&c, Quality::Draft),
            Quality::Draft,
            "m \"x\".glb",
            &scene(None, None, ""),
            &[frame(&c, false, true, "o.png")],
        );
        for want in [
            r#""glb":"m \"x\".glb","size":[640,360],"samples":48"#,
            r#""eye":[3,-10.1,1.7],"forward":[0,1,0],"up":[0,0,1],"right":[1,0,0],"focal":30.000"#,
            r#""sun":{"altitude":40.000,"azimuth":230.000}"#,
            r#"{"name":"tint","colour":[1,0,0]}],"patterns":["#,
            r#""frames":[{"out":"o.png","mood":"day","exposure":0.3,"white":6500"#,
        ] {
            assert!(j.contains(want), "{want}\n{j}");
        }
        assert!(!j.contains(r#""name":"plain""#) && j.contains(r#""masonry","plain","plaster""#));
        let c = camera(&p, &g, &p.shots[1]).unwrap();
        assert_eq!(size(&c, Quality::Draft), (400, 300));
        assert!(frame(&c, true, false, "").contains(r#""exposure":3.6,"white":9500,"meter":0,"#));
        assert!(frame(&c, true, true, "").contains(r#""meter":0.36,"#));
    }

    #[test]
    fn a_room_tells_its_furniture_in_blocks() {
        let l = MemLoader(
            [(
                "t.bimowl".to_string(),
                "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\n\
                 look sage colour \"8a9a80\" rough 0.9\nlook oak colour \"c49a6c\" texture wood\n\
                 type piece sofa look sage\nstyle own: accent sage, wood oak\nfinish living floor oak walls wall-tile\n\
                 type wall W thickness 200 material concrete\n\
                 shot b in L/space/living look n\n\
                 template t\n  wall W along *\n  space living within A/1 .. B/2 as living\n  \
                 furnish living: sofa on south\n"
                    .to_string(),
            )]
            .into(),
        );
        let (p, d) = load("t.bimowl", &l);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        let g = bimowl_geom::build(&p);
        let c = camera(&p, &g, &p.shots[0]).unwrap();
        let r = room::room(&p, &g, &c, true);
        for want in [
            r#"{"bare":true,"wear":{"accent":["sage",0.5"#,
            r#""boards":["oak"],"tiles":["wall-tile"],"pieces":[{"#,
            r#",["oak",-1.01,1.01,"#,
            r#""name":"L/piece/living.sofa","shape":"sofa","at":[3,0.1,0],"front":[0,1]"#,
            // the looks of the GLB, and only cloth is soft
            r#""soft":["sage"],"blocks":[["sage","#,
        ] {
            assert!(r.contains(want), "{want}\n{r}");
        }
    }

    #[test]
    fn a_mood_lights_the_lamps_and_sets_the_sun() {
        let (p, g) = model();
        let mut c = camera(&p, &g, &p.shots[0]).unwrap();
        assert!(lit(&p, &g, [Mood::Day]).is_empty());
        for (mood, want) in [
            (
                Mood::Dusk,
                r#""wet":1,"sun":{"altitude":0.000,"azimuth":230.000}"#,
            ),
            (Mood::Overcast, r#""wet":0,"sun":{"altitude":40.000"#),
        ] {
            c.mood = mood;
            let f = frame(&c, false, true, "o.png");
            assert!(
                f.contains(&format!(r#""mood":"{mood}""#)) && f.contains(want),
                "{f}"
            );
            assert!(!f.contains(r#""lamps":0,"#) && f.contains(r#""sun_strength":0,"#));
        }
    }

    #[test]
    fn a_picture_says_nothing_about_when_it_was_made() {
        let chunk = |kind: &[u8], data: &[u8]| {
            let n = (data.len() as u32).to_be_bytes();
            [&n[..], kind, data, b"crc!"].concat()
        };
        let (head, end) = (chunk(b"IHDR", b"abc"), chunk(b"IEND", b""));
        let text = chunk(b"tEXt", b"Date 2026");
        let png = [&b"\x89PNG\r\n\x1a\n"[..], &head, &text, &end].concat();
        assert_eq!(untitled(&png), [&png[..8], &head, &end].concat());
        assert_eq!(untitled(b"short"), b"short");
    }

    /// The scripts run as one: a second function of a name would take the place of the first.
    #[test]
    fn no_function_of_the_scripts_is_defined_twice() {
        let mut all: Vec<&str> = SCRIPT
            .lines()
            .filter_map(|l| l.strip_prefix("def ")?.split('(').next())
            .collect();
        assert!(all.len() > 30);
        all.sort_unstable();
        let twice: Vec<_> = all.windows(2).filter(|w| w[0] == w[1]).collect();
        assert!(twice.is_empty(), "{twice:?}");
    }

    #[test]
    fn a_blender_that_does_not_work_is_one_line() {
        let (p, g) = model();
        let out = Path::new("/nonexistent/o.png");
        let run = |b: &str| {
            render(
                &p,
                &g,
                &p.shots[0],
                Quality::Draft,
                false,
                Path::new(b),
                out,
            )
        };
        let e = run("/nonexistent/blender").unwrap_err();
        assert!(e.starts_with("cannot run /nonexistent/blender"), "{e}");
        assert!(!e.contains('\n'));
    }
}
