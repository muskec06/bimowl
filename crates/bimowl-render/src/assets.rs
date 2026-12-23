// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Texture packs and models: listed with licence and checksum in assets/, kept in a cache outside
//! the project.

use crate::{Scratch, blender, cache};
use bimowl_core::model::Mood;
use std::path::{Path, PathBuf};

const LIST: &str = include_str!("../../../assets/looks.txt");
const MODELS: &str = include_str!("../../../assets/models.txt");
const SKIES: &str = include_str!("../../../assets/skies.txt");
const FETCH: &str = include_str!("fetch.py");

/// One line of assets/looks.txt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Asset {
    /// The word of `look … texture <word>`.
    pub texture: &'static str,
    pub name: &'static str,
    /// Real size of the picture in mm.
    pub size: (f64, f64),
    pub licence: &'static str,
    pub sha256: &'static str,
    pub source: &'static str,
}

impl Asset {
    /// The pack in the cache, whether it is there or not.
    pub fn file(&self) -> Option<PathBuf> {
        // the checksum in the name: a changed list never meets an old file
        let name = format!("{}-{}.zip", self.name, self.sha256.get(..8)?);
        Some(cache()?.join("assets").join(name))
    }

    pub fn cached(&self) -> bool {
        self.file().is_some_and(|f| f.is_file())
    }
}

pub fn all() -> Vec<Asset> {
    let lines = LIST.lines().filter(|l| !l.starts_with('#'));
    lines
        .filter_map(|l| {
            let w: Vec<&str> = l.split_whitespace().collect();
            let [texture, name, width, height, licence, sha256, source] = w[..] else {
                return None;
            };
            Some(Asset {
                texture,
                name,
                size: (width.parse().ok()?, height.parse().ok()?),
                licence,
                sha256,
                source,
            })
        })
        .collect()
}

/// A model of several files, from assets/models.txt; its first file is the glTF.
#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    /// What it stands for: `tree`.
    pub what: &'static str,
    pub name: &'static str,
    pub height: f64,
    pub licence: &'static str,
    /// SHA-256, source and name inside the model's folder.
    files: Vec<[&'static str; 3]>,
}

impl Model {
    fn paths(&self) -> Option<Vec<PathBuf>> {
        let dir = format!("{}-{}", self.name, self.files.first()?[0].get(..8)?);
        let dir = cache()?.join("assets").join(dir);
        Some(self.files.iter().map(|f| dir.join(f[2])).collect())
    }

    /// The glTF in the cache; `None` unless every file is there.
    pub fn file(&self) -> Option<PathBuf> {
        let all = self.paths()?;
        let there = all.iter().all(|f| f.is_file());
        all.into_iter().next().filter(|_| there)
    }
}

pub fn models() -> Vec<Model> {
    let mut out: Vec<Model> = Vec::new();
    for l in MODELS.lines().filter(|l| !l.starts_with('#')) {
        let w: Vec<&str> = l.split_whitespace().collect();
        let [what, name, height, licence, sha256, source, file] = w[..] else {
            continue;
        };
        let file = [sha256, source, file];
        match out.last_mut().filter(|m| m.name == name) {
            Some(m) => m.files.push(file),
            None => out.push(Model {
                what,
                name,
                height: height.parse().unwrap_or(1000.0),
                licence,
                files: vec![file],
            }),
        }
    }
    out
}

/// A picture of the whole sky, from assets/skies.txt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sky {
    pub mood: Mood,
    pub name: &'static str,
    /// Degrees from its left edge to its brightest part.
    pub glow: f64,
    pub licence: &'static str,
    pub sha256: &'static str,
    pub source: &'static str,
}

impl Sky {
    pub fn file(&self) -> Option<PathBuf> {
        let name = format!("{}-{}.hdr", self.name, self.sha256.get(..8)?);
        Some(cache()?.join("assets").join(name))
    }

    pub fn cached(&self) -> bool {
        self.file().is_some_and(|f| f.is_file())
    }
}

pub fn skies() -> Vec<Sky> {
    let lines = SKIES.lines().filter(|l| !l.starts_with('#'));
    lines
        .filter_map(|l| {
            let w: Vec<&str> = l.split_whitespace().collect();
            let [mood, name, glow, licence, sha256, source] = w[..] else {
                return None;
            };
            Some(Sky {
                mood: Mood::parse(mood)?,
                name,
                glow: glow.parse().ok()?,
                licence,
                sha256,
                source,
            })
        })
        .collect()
}

/// Downloads what is not in the cache; how many files that were.
pub fn fetch(program: &Path) -> Result<usize, String> {
    const HOME: &str = "no home folder for the cache";
    let mut wanted: Vec<([&str; 2], PathBuf)> = Vec::new();
    for a in all() {
        wanted.push(([a.sha256, a.source], a.file().ok_or(HOME)?));
    }
    for s in skies() {
        wanted.push(([s.sha256, s.source], s.file().ok_or(HOME)?));
    }
    for m in models() {
        let to = m.paths().ok_or(HOME)?;
        wanted.extend(m.files.iter().map(|f| [f[0], f[1]]).zip(to));
    }
    wanted.retain(|(_, to)| !to.is_file());
    if wanted.is_empty() {
        return Ok(0);
    }
    let line = |([sha256, source], to): &([&str; 2], PathBuf)| {
        format!("{sha256} {source} {}\n", to.display())
    };
    let list: String = wanted.iter().map(line).collect();
    let tmp = Scratch::new("fetch")?;
    let list = tmp.write("list.txt", list.as_bytes())?;
    blender(program, &tmp.write("fetch.py", FETCH.as_bytes())?, &list)?;
    Ok(wanted.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimowl_core::model::TEXTURES;

    #[test]
    fn every_texture_has_a_free_pack_with_a_checksum() {
        let a = all();
        assert_eq!(a.iter().map(|a| a.texture).collect::<Vec<_>>(), TEXTURES);
        for a in a {
            assert_eq!(a.licence, "CC0-1.0", "{a:?}");
            assert!(
                a.sha256.len() == 64 && a.source.starts_with("https://"),
                "{a:?}"
            );
            assert!(a.size.0 >= 100.0 && a.size.1 >= 100.0, "{a:?}");
        }
    }

    #[test]
    fn every_mood_but_the_day_has_a_free_sky() {
        let s = skies();
        let moods: Vec<Mood> = s.iter().map(|s| s.mood).collect();
        assert_eq!(moods, Mood::ALL[1..]);
        for s in s {
            assert_eq!((s.licence, s.sha256.len()), ("CC0-1.0", 64), "{s:?}");
            assert!(s.source.starts_with("https://") && (0.0..360.0).contains(&s.glow));
        }
    }

    #[test]
    fn the_tree_is_free_and_starts_with_its_gltf() {
        let m = models();
        assert_eq!(m.len(), 1);
        assert_eq!((m[0].what, m[0].licence), ("tree", "CC0-1.0"));
        assert!(m[0].height > 1000.0 && m[0].files[0][2].ends_with(".gltf"));
        for [sha256, source, file] in &m[0].files {
            assert!(
                sha256.len() == 64 && source.starts_with("https://"),
                "{file}"
            );
            assert!(!file.contains("..") && !file.starts_with('/'), "{file}");
        }
    }
}
