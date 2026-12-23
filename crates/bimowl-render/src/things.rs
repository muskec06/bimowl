// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What stands where in a picture: the element under every point, for those who change the picture
//! afterwards and shall not change the building.

use crate::text;
use bimowl_core::json::{Json, parse};

/// Points along the longer side.
const LONG: u32 = 800;

/// The things with the picture, or without because it is there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Want {
    Too,
    Only,
}

/// The names of what is seen and, line by line from the top left, which of them a point shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Things {
    pub width: usize,
    pub height: usize,
    /// The first is the empty name of what is no thing: the sky, the paper.
    pub names: Vec<String>,
    pub ids: Vec<u16>,
}

/// The job with the wish for them.
pub(crate) fn ask(job: &str, out: &str, only: bool) -> String {
    let base = job.strip_suffix('}').unwrap_or(job);
    let out = text(out);
    format!("{base},\"things\":{{\"out\":{out},\"long\":{LONG},\"only\":{only}}}}}")
}

impl Things {
    /// What render.py wrote.
    pub(crate) fn read(bytes: &[u8]) -> Result<Things, String> {
        let bad = || "Blender wrote no list of things".to_string();
        let cut = bytes.iter().position(|b| *b == b'\n').ok_or_else(bad)?;
        let head = std::str::from_utf8(&bytes[..cut]).map_err(|_| bad())?;
        let head = parse(head).map_err(|_| bad())?;
        let list = |key: &str| match head.get(key) {
            Some(Json::Arr(v)) => v.clone(),
            _ => Vec::new(),
        };
        let size = list("size").into_iter().filter_map(|v| match v {
            Json::Num(n) => Some(n as usize),
            _ => None,
        });
        let [width, height] = size.collect::<Vec<_>>()[..] else {
            return Err(bad());
        };
        let names: Vec<String> = (list("names").iter())
            .filter_map(|n| n.as_str().map(str::to_string))
            .collect();
        let ids = bytes[cut + 1..].as_chunks::<2>().0.iter();
        let ids: Vec<u16> = ids.map(|b| u16::from_le_bytes(*b)).collect();
        match ids.len() == width * height && ids.iter().all(|i| usize::from(*i) < names.len()) {
            true => Ok(Things {
                width,
                height,
                names,
                ids,
            }),
            false => Err(bad()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_the_script_writes() {
        let mut b = br#"{"size": [2, 1], "names": ["", "L00/door/d"]}"#.to_vec();
        b.extend(b"\n\x01\0\0\0");
        let t = Things::read(&b).unwrap();
        assert_eq!((t.width, t.height, &t.ids[..]), (2, 1, &[1, 0][..]));
        assert_eq!(t.names[1], "L00/door/d");
        b.pop();
        assert!(Things::read(&b).is_err());
        assert_eq!(
            ask("{\"a\":1}", "/t", true),
            "{\"a\":1,\"things\":{\"out\":\"/t\",\"long\":800,\"only\":true}}"
        );
    }
}
