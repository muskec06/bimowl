// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Stable element IDs (D-011) and their IFC GlobalIds (D-019).

use super::Kind;
use std::fmt;

/// Path of an element: `<level>/<kind>/<name>`, e.g. `L03/column/C-2`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ElementId(String);

impl ElementId {
    pub fn new(level: &str, kind: Kind, name: &str) -> Self {
        Self(format!("{level}/{kind}/{name}"))
    }

    /// Parses `L03/column/C-2`; `None` unless it has three non-empty parts and a known kind.
    pub fn parse(s: &str) -> Option<Self> {
        let mut parts = s.split('/');
        let (level, kind, name) = (parts.next()?, parts.next()?, parts.next()?);
        if parts.next().is_some() || level.is_empty() || name.is_empty() {
            return None;
        }
        Some(Self::new(level, Kind::parse(kind)?, name))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn level(&self) -> &str {
        self.0.split('/').next().unwrap_or_default()
    }

    pub fn kind(&self) -> Option<Kind> {
        self.0.split('/').nth(1).and_then(Kind::parse)
    }

    pub fn name(&self) -> &str {
        self.0.split('/').nth(2).unwrap_or_default()
    }
}

impl fmt::Display for ElementId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The 64 characters of the IFC GlobalId encoding, in order.
const IFC_CHARS: &[u8; 64] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz_$";

/// 128-bit FNV-1a. Fixed forever: changing it changes every GlobalId ever written.
fn fnv1a_128(parts: &[&[u8]]) -> u128 {
    const OFFSET: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
    const PRIME: u128 = 0x0000_0000_0100_0000_0000_0000_0000_013b;
    let mut h = OFFSET;
    for part in parts {
        for &b in *part {
            h ^= u128::from(b);
            h = h.wrapping_mul(PRIME);
        }
        // separator, so ("ab","c") and ("a","bc") differ
        h ^= 0xff;
        h = h.wrapping_mul(PRIME);
    }
    h
}

/// Deterministic 22-character IFC GlobalId for an element ID within a project namespace
/// (normally the project name, so two buildings with the same paths do not collide).
pub fn ifc_global_id(namespace: &str, id: &ElementId) -> String {
    ifc_global_id_path(namespace, id.as_str())
}

/// GlobalId for any path in the project namespace: element IDs, and container paths such as
/// `site`, `building`, `grid` or a level name, which never contain a `/` like element IDs do.
pub fn ifc_global_id_path(namespace: &str, path: &str) -> String {
    let mut v = fnv1a_128(&[b"bimowl", namespace.as_bytes(), path.as_bytes()]);
    // IFC layout: first char holds the top 2 bits, then 21 chars of 6 bits each.
    let mut out = [0u8; 22];
    for slot in out.iter_mut().skip(1).rev() {
        *slot = IFC_CHARS[(v & 63) as usize];
        v >>= 6;
    }
    out[0] = IFC_CHARS[(v & 3) as usize];
    out.iter().map(|&b| b as char).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_and_parses_paths() {
        let id = ElementId::new("L03", Kind::Column, "C-2");
        assert_eq!(id.as_str(), "L03/column/C-2");
        assert_eq!(ElementId::parse("L03/column/C-2"), Some(id.clone()));
        assert_eq!(
            (id.level(), id.kind(), id.name()),
            ("L03", Some(Kind::Column), "C-2")
        );
        for bad in [
            "L03/column",
            "L03/pillar/C-2",
            "/column/C-2",
            "L03/column/",
            "a/wall/b/c",
        ] {
            assert_eq!(ElementId::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn global_id_is_stable_22_chars_and_distinct() {
        let a = ElementId::new("L03", Kind::Column, "C-2");
        let g = ifc_global_id("Tower", &a);
        assert_eq!(g.len(), 22);
        assert!(g.bytes().all(|b| IFC_CHARS.contains(&b)));
        assert!(matches!(g.as_bytes()[0], b'0'..=b'3'));
        assert_eq!(g, ifc_global_id("Tower", &a));
        // Golden value: if this changes, every GlobalId already written changes.
        assert_eq!(g, "1xvgxp$GwoUvnPwCOe$UUe");
        assert_ne!(g, ifc_global_id("Other", &a));
        assert_ne!(
            g,
            ifc_global_id("Tower", &ElementId::new("L03", Kind::Column, "C-3"))
        );
    }
}
