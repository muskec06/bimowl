// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Texture packs: listed with licence and checksum in assets/looks.txt, kept in a cache outside
//! the project.

use crate::{Scratch, blender, cache};
use std::path::{Path, PathBuf};

const LIST: &str = include_str!("../../../assets/looks.txt");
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

/// Downloads what is not in the cache; how many packs that were.
pub fn fetch(program: &Path) -> Result<usize, String> {
    let missing: Vec<Asset> = all().into_iter().filter(|a| !a.cached()).collect();
    if missing.is_empty() {
        return Ok(0);
    }
    let dir = cache()
        .ok_or("no home folder for the cache")?
        .join("assets");
    std::fs::create_dir_all(&dir).map_err(|e| format!("cannot write {}: {e}", dir.display()))?;
    let line = |a: &Asset| {
        Some(format!(
            "{} {} {}\n",
            a.sha256,
            a.source,
            a.file()?.display()
        ))
    };
    let list: String = missing.iter().filter_map(line).collect();
    let tmp = Scratch::new("fetch")?;
    let list = tmp.write("list.txt", list.as_bytes())?;
    blender(program, &tmp.write("fetch.py", FETCH.as_bytes())?, &list)?;
    Ok(missing.len())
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
}
