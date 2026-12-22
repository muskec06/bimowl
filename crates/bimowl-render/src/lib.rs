// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Pictures of the shots of a model. Blender does the rendering as a separate process (D-017,
//! D-066): it gets the GLB, a small JSON with camera and light, and a script of ours. Nothing of
//! it is linked or shipped; GLB and SVG preview work without it.

use bimowl_core::model::{Project, Shot, Stand};
use bimowl_geom::Geometry;
use bimowl_geom::shots::{Camera, camera};
use bimowl_geom::sun::Sun;
use std::path::{Path, PathBuf};
use std::process::Command;

const SCRIPT: &str = include_str!("render.py");
/// Light of a shot that names no time: a clear mid-morning, the sun behind the camera's left.
const HIGH: f64 = 40.0;
const ASIDE: f64 = 50.0;
/// Longest side of a draft in pixels.
const DRAFT: f64 = 640.0;

/// How good a picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quality {
    /// Small and with few samples, to check light and framing.
    Draft,
    Full,
}

/// Pixels of the picture.
pub fn size(c: &Camera, q: Quality) -> (u32, u32) {
    let (w, h) = c.size;
    let longest = f64::from(w.max(h));
    if q == Quality::Full || longest <= DRAFT {
        return c.size;
    }
    let k = |v: u32| (f64::from(v) * DRAFT / longest).round().max(1.0) as u32;
    (k(w), k(h))
}

fn sun(c: &Camera) -> Sun {
    c.sun.unwrap_or_else(|| {
        let ahead = c.forward[0].atan2(c.forward[1]).to_degrees();
        Sun {
            altitude: HIGH,
            azimuth: (ahead + 180.0 + ASIDE).rem_euclid(360.0),
        }
    })
}

fn text(s: &str) -> String {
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

/// The JSON render.py reads.
pub fn job(p: &Project, shot: &Shot, c: &Camera, q: Quality, glb: &str, out: &str) -> String {
    let s = sun(c);
    let inside = !matches!(shot.stand, Stand::Around { .. });
    let used = p.types.looks.keys().map(String::as_str).chain(["glass"]);
    let mut glass: Vec<String> = used
        .map(|name| (name, p.types.finish(name)))
        .filter(|(_, f)| f.opacity < 1.0)
        .map(|(name, f)| {
            let linear = f.colour.map(bimowl_glb::glb::linear);
            format!("{{\"name\":{},\"colour\":{}}}", text(name), list(linear))
        })
        .collect();
    glass.sort();
    glass.dedup();
    let (w, h) = size(c, q);
    let (samples, noise) = match q {
        Quality::Draft => (48, 0.1),
        Quality::Full => (512, 0.015),
    };
    // a room gets its light through the windows only
    let (exposure, white) = if inside { (3.6, 8500) } else { (0.3, 6500) };
    format!(
        "{{\"glb\":{},\"out\":{},\"size\":[{w},{h}],\"samples\":{samples},\"noise\":{noise},\
         \"exposure\":{exposure},\"white\":{white},\"sky_strength\":0.12,\"sun_strength\":3.2,\
         \"sun\":{{\"altitude\":{:.3},\"azimuth\":{:.3}}},\
         \"camera\":{{\"eye\":{},\"forward\":{},\"up\":{},\"right\":{},\"focal\":{},\"shift\":{:.6}}},\
         \"glass\":[{}]}}",
        text(glb),
        text(out),
        s.altitude,
        s.azimuth,
        list(c.eye.map(|v| v / 1000.0)),
        list(c.forward),
        list(c.up),
        list(c.right()),
        c.focal,
        c.shift,
        glass.join(",")
    )
}

/// The Blender to run: the one asked for, `BIMOWL_BLENDER`, the one of setup-blender.sh, or the
/// one on PATH.
pub fn find(asked: Option<&str>) -> Option<PathBuf> {
    if let Some(p) = asked {
        return Some(p.into());
    }
    let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty());
    if let Some(p) = var("BIMOWL_BLENDER") {
        return Some(p.into());
    }
    let home = || var("HOME").map(|h| Path::new(&h).join(".cache"));
    let cache = var("XDG_CACHE_HOME").map(PathBuf::from).or_else(home);
    let cached = cache.map(|c| c.join("bimowl/blender/blender"));
    let path = var("PATH").unwrap_or_default();
    let on_path = std::env::split_paths(&path)
        .flat_map(|d| [d.join("blender"), d.join("blender.exe")])
        .collect::<Vec<_>>();
    cached.into_iter().chain(on_path).find(|p| p.is_file())
}

/// Renders `shot` to the PNG `out`; the error is one line for the user.
pub fn render(
    p: &Project,
    g: &Geometry,
    shot: &Shot,
    q: Quality,
    blender: &Path,
    out: &Path,
) -> Result<(), String> {
    let c = camera(p, g, shot).ok_or("the model has nothing to look at")?;
    let dir = std::env::temp_dir().join(format!("bimowl-render-{}", std::process::id()));
    let fail = |e: std::io::Error| format!("cannot write {}: {e}", dir.display());
    std::fs::create_dir_all(&dir).map_err(fail)?;
    let done = run(p, shot, &c, q, blender, out, &dir);
    let _ = std::fs::remove_dir_all(&dir);
    done
}

fn run(
    p: &Project,
    shot: &Shot,
    c: &Camera,
    q: Quality,
    blender: &Path,
    out: &Path,
    dir: &Path,
) -> Result<(), String> {
    let name = |f: &str| dir.join(f).to_string_lossy().into_owned();
    let (glb, png) = (name("model.glb"), name("shot.png"));
    let write = |f: &str, b: &[u8]| {
        std::fs::write(dir.join(f), b).map_err(|e| format!("cannot write {f}: {e}"))
    };
    write("model.glb", &bimowl_glb::glb::write(p, None))?;
    write("job.json", job(p, shot, c, q, &glb, &png).as_bytes())?;
    write("render.py", SCRIPT.as_bytes())?;
    let ran = Command::new(blender)
        .args([
            "--background",
            "--factory-startup",
            "--python-exit-code",
            "1",
        ])
        .args(["--python", &name("render.py"), "--", &name("job.json")])
        .output()
        .map_err(|e| format!("cannot run {}: {e}", blender.display()))?;
    if !ran.status.success() || !Path::new(&png).is_file() {
        let all = [ran.stdout, ran.stderr].concat();
        let all = String::from_utf8_lossy(&all);
        let error = |l: &&str| l.contains("Error") || l.contains("error");
        let last = all.lines().rev().find(error).or(all.lines().last());
        return Err(format!(
            "Blender failed: {}",
            last.unwrap_or("no output").trim()
        ));
    }
    std::fs::copy(&png, out)
        .map(|_| ())
        .map_err(|e| format!("cannot write {}: {e}", out.display()))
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
        let j = job(&p, &p.shots[0], &c, Quality::Draft, "m \"x\".glb", "o.png");
        for want in [
            r#""glb":"m \"x\".glb","out":"o.png","size":[640,360],"samples":48"#,
            r#""eye":[3,-10.1,1.7],"forward":[0,1,0],"up":[0,0,1],"right":[1,0,0],"focal":30"#,
            r#""sun":{"altitude":40.000,"azimuth":230.000}"#,
            r#"{"name":"tint","colour":[1,0,0]}]}"#,
            r#""exposure":0.3,"white":6500"#,
        ] {
            assert!(j.contains(want), "{want}\n{j}");
        }
        assert!(!j.contains("plain"));
        let c = camera(&p, &g, &p.shots[1]).unwrap();
        assert_eq!(size(&c, Quality::Draft), (400, 300));
        assert!(
            job(&p, &p.shots[1], &c, Quality::Full, "", "")
                .contains(r#""exposure":3.6,"white":8500"#)
        );
    }

    #[test]
    fn a_blender_that_does_not_work_is_one_line() {
        let (p, g) = model();
        let out = Path::new("/nonexistent/o.png");
        let run = |b: &str| render(&p, &g, &p.shots[0], Quality::Draft, Path::new(b), out);
        let e = run("/nonexistent/blender").unwrap_err();
        assert!(e.starts_with("cannot run /nonexistent/blender"), "{e}");
        assert!(!e.contains('\n'));
    }
}
