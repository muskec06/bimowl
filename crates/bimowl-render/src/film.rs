// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A `path` as an MP4. Every picture is a file of its own in a folder beside the film, so a run
//! can stop and go on, and several machines can share the work.

use crate::lamps::Lamp;
use crate::{
    Quality, SCRIPT, Scratch, around, blender, frame, garden, job, lit, scene, size, text,
};
use bimowl_core::model::{Mood, Project, Tour};
use bimowl_geom::Geometry;
use bimowl_geom::film::{Frame, Piece, film};
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};

const JOIN: &str = include_str!("join.py");

/// A film ready to be rendered.
pub struct Plan<'a> {
    p: &'a Project,
    frames: Vec<Frame>,
    pub pieces: Vec<Piece>,
    pub fps: u32,
    quality: Quality,
    glb: Vec<u8>,
    lamps: Vec<Lamp>,
    scene: String,
    dir: PathBuf,
    out: PathBuf,
}

fn fnv64(parts: &[&[u8]]) -> u64 {
    let bytes = parts.iter().flat_map(|p| p.iter());
    bytes.fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    })
}

impl<'a> Plan<'a> {
    pub fn new(
        p: &'a Project,
        g: &Geometry,
        tour: &Tour,
        quality: Quality,
        out: &Path,
    ) -> Result<Plan<'a>, String> {
        let fps = match quality {
            Quality::Full => 25,
            _ => 12,
        };
        let (frames, pieces) = film(p, g, tour, f64::from(fps));
        if frames.is_empty() {
            return Err("the model has nothing to look at".into());
        }
        let glb = bimowl_glb::glb::write(p, None);
        // pictures of another model, path or quality are never mixed in
        let all: Vec<String> = frames
            .iter()
            .map(|f| frame(&f.camera, f.inside, false, ""))
            .collect();
        let lamps = lit(p, g, frames.iter().map(|f| f.camera.mood));
        // a few places along the way are enough to keep it free
        let step = frames.len().div_ceil(20);
        let eyes = frames.iter().step_by(step).chain(frames.last());
        let open: Vec<_> = eyes.filter(|f| !f.inside).map(|f| &f.camera).collect();
        let first: Vec<_> = frames.iter().take(1).map(|f| &f.camera).collect();
        let around = match open.is_empty() {
            true => around::around(p, g, &first, true),
            false => around::around(p, g, &open, false),
        };
        // evening anywhere on the way lights the garden
        let mut moods = frames.iter().map(|f| f.camera.mood);
        let mood = moods.find(|m| *m != Mood::Day).unwrap_or(Mood::Day);
        let scene = scene(None, around, &garden(p, g, mood));
        let all = job(
            p,
            &lamps,
            size(&frames[0].camera, quality),
            quality,
            "",
            &scene,
            &all,
        );
        let key = fnv64(&[&glb, all.as_bytes(), SCRIPT.as_bytes()]) as u32;
        let mut dir = out.as_os_str().to_owned();
        dir.push(format!(".{key:08x}"));
        Ok(Plan {
            p,
            frames,
            pieces,
            fps,
            quality,
            glb,
            lamps,
            scene,
            dir: dir.into(),
            out: out.into(),
        })
    }

    pub fn count(&self) -> usize {
        self.frames.len()
    }

    pub fn size(&self) -> (u32, u32) {
        let (w, h) = size(&self.frames[0].camera, self.quality);
        // H.264 wants even sides
        (w - w % 2, h - h % 2)
    }

    /// Folder of the pictures.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn file(&self, i: usize) -> PathBuf {
        self.dir.join(format!("{:05}.png", i + 1))
    }

    /// Pictures of `range`, counted from 1, that are not there yet.
    pub fn missing(&self, range: &RangeInclusive<usize>) -> Vec<usize> {
        let all = (0..self.count()).filter(|i| range.contains(&(i + 1)));
        all.filter(|i| !self.file(*i).is_file()).collect()
    }

    /// Renders these pictures; the mean time of one in seconds, without setting up the scene.
    pub fn render(&self, which: &[usize], program: &Path) -> Result<f64, String> {
        // the names go into the script as they are, and Blender has its own idea of a folder
        std::fs::create_dir_all(&self.dir)
            .and_then(|()| std::fs::canonicalize(&self.dir))
            .map_err(|e| format!("cannot write {}: {e}", self.dir.display()))
            .and_then(|dir| {
                let tmp = Scratch::new("film")?;
                let glb = tmp.write("model.glb", &self.glb)?;
                let frames: Vec<String> = which
                    .iter()
                    .map(|i| {
                        let f = &self.frames[*i];
                        let out = dir.join(format!("{:05}.png", i + 1));
                        frame(&f.camera, f.inside, false, &out.to_string_lossy())
                    })
                    .collect();
                let job = job(
                    self.p,
                    &self.lamps,
                    self.size(),
                    self.quality,
                    &glb,
                    &self.scene,
                    &frames,
                );
                let job = tmp.write("job.json", job.as_bytes())?;
                let said = blender(program, &tmp.write("render.py", SCRIPT.as_bytes())?, &job)?;
                let times: Vec<f64> = said
                    .lines()
                    .filter_map(|l| l.strip_prefix("bimowl: picture ")?.strip_suffix(" s"))
                    .filter_map(|t| t.parse().ok())
                    .collect();
                Ok(times.iter().sum::<f64>() / times.len().max(1) as f64)
            })
    }

    /// Makes the film of its pictures, which must all be there.
    pub fn join(&self, program: &Path) -> Result<(), String> {
        let fail = |e: std::io::Error| format!("cannot write {}: {e}", self.out.display());
        let dir = std::fs::canonicalize(&self.dir).map_err(fail)?;
        let tmp = Scratch::new("join")?;
        let mp4 = tmp.name("film.mp4");
        let (w, h) = self.size();
        let job = format!(
            "{{\"dir\":{},\"count\":{},\"size\":[{w},{h}],\"fps\":{},\"out\":{}}}",
            text(&dir.to_string_lossy()),
            self.count(),
            self.fps,
            text(&mp4)
        );
        let job = tmp.write("film.json", job.as_bytes())?;
        blender(program, &tmp.write("join.py", JOIN.as_bytes())?, &job)?;
        std::fs::copy(&mp4, &self.out).map(|_| ()).map_err(fail)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimowl_core::resolve::{MemLoader, load};

    #[test]
    fn pictures_are_kept_until_the_film_changes() {
        let project = |seconds: u32| {
            let src = format!(
                "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\n\
                 type wall W thickness 200 material concrete\nshot a from s size 641x361\n\
                 shot b from n\npath way through a, b seconds {seconds}\n\
                 template t\n  wall W along *\n"
            );
            let l = MemLoader([("t.bimowl".to_string(), src)].into());
            load("t.bimowl", &l).0.unwrap()
        };
        let out = std::env::temp_dir().join(format!("bimowl-film-test-{}.mp4", std::process::id()));
        let (p, longer) = (project(2), project(3));
        let g = bimowl_geom::build(&p);
        let plan = |p, q| Plan::new(p, &g, &project(2).tours[0], q, &out).unwrap();
        let a = plan(&p, Quality::Rough);
        assert_eq!((a.count(), a.size(), a.pieces.len()), (24, (480, 270), 2));
        assert_eq!(a.missing(&(1..=24)).len(), 24);
        std::fs::create_dir_all(a.dir()).unwrap();
        std::fs::write(a.file(2), b"").unwrap();
        assert_eq!(a.missing(&(2..=4)), [1, 3]);
        // the same again, another quality, another length
        assert_eq!(plan(&p, Quality::Rough).dir(), a.dir());
        assert_ne!(plan(&p, Quality::Full).dir(), a.dir());
        let l = Plan::new(&longer, &g, &longer.tours[0], Quality::Rough, &out).unwrap();
        assert_ne!(l.dir(), a.dir());
        std::fs::remove_dir_all(a.dir()).unwrap();
    }
}
