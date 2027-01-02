// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A short builder for assembling models in tests and examples. It does not validate:
//! references are checked by the resolver (phase-0/03).

use super::{
    Anchor, Axis, Beam, BeamType, Column, ColumnType, Door, DoorType, Element, ElementData, Frame,
    GridRef, Level, Mm, Opening, OpeningHost, Project, Section, Slab, SlabType, Space, Stair, Wall,
    WallPath, WallType, Window, WindowType,
};

/// Parses `A/1` for builder calls.
///
/// # Panics
/// On a malformed reference; the builder is for code written by hand, not for user input.
fn gref(s: &str) -> GridRef {
    GridRef::parse(s).unwrap_or_else(|| panic!("malformed grid reference {s:?}, expected A/1"))
}

fn anchors(refs: &[&str]) -> Vec<Anchor> {
    refs.iter().map(|r| Anchor::at(gref(r))).collect()
}

/// Corners of the rectangle spanned by two intersections, counter-clockwise from `a`.
fn rect(a: &str, b: &str) -> Vec<Anchor> {
    let (a, b) = (gref(a), gref(b));
    [
        GridRef::new(&a.x, &a.y),
        GridRef::new(&b.x, &a.y),
        GridRef::new(&b.x, &b.y),
        GridRef::new(&a.x, &b.y),
    ]
    .into_iter()
    .map(Anchor::at)
    .collect()
}

#[derive(Debug, Default)]
pub struct ProjectBuilder {
    p: Project,
}

impl ProjectBuilder {
    pub fn new(name: impl Into<String>) -> Self {
        let mut b = Self::default();
        b.p.name = name.into();
        b
    }

    /// X axes (lines `x = const`) with the given names, `spacing` apart, the first at 0.
    pub fn grid_x(mut self, names: &[&str], spacing: Mm) -> Self {
        self.p.grid.x = spaced(names, spacing);
        self
    }

    /// Y axes (lines `y = const`) with the given names, `spacing` apart, the first at 0.
    pub fn grid_y(mut self, names: &[&str], spacing: Mm) -> Self {
        self.p.grid.y = spaced(names, spacing);
        self
    }

    pub fn level(mut self, name: &str, elevation: Mm) -> Self {
        self.p.levels.push(Level {
            name: name.into(),
            elevation,
            part: None,
            stairhead: false,
        });
        self
    }

    /// `count` levels named `<prefix>00`, `<prefix>01`, … from `first` every `step`.
    pub fn levels(mut self, prefix: &str, count: usize, first: Mm, step: Mm) -> Self {
        for i in 0..count {
            self = self.level(&format!("{prefix}{i:02}"), first + step * i as Mm);
        }
        self
    }

    pub fn wall_type(mut self, name: &str, thickness: Mm, material: &str) -> Self {
        let t = WallType {
            thickness,
            material: material.into(),
            layers: Vec::new(),
            curtain: None,
        };
        self.p.types.wall.insert(name.into(), t);
        self
    }

    pub fn slab_type(mut self, name: &str, thickness: Mm, material: &str) -> Self {
        let t = SlabType {
            thickness,
            material: material.into(),
            layers: Vec::new(),
        };
        self.p.types.slab.insert(name.into(), t);
        self
    }

    pub fn column_type(mut self, name: &str, width: Mm, depth: Mm, material: &str) -> Self {
        let t = ColumnType {
            section: Section::Rect { width, depth },
            material: material.into(),
        };
        self.p.types.column.insert(name.into(), t);
        self
    }

    pub fn beam_type(mut self, name: &str, width: Mm, depth: Mm, material: &str) -> Self {
        let t = BeamType {
            section: Section::Rect { width, depth },
            material: material.into(),
        };
        self.p.types.beam.insert(name.into(), t);
        self
    }

    pub fn door_type(mut self, name: &str, width: Mm, height: Mm) -> Self {
        self.p.types.door.insert(
            name.into(),
            DoorType {
                width,
                height,
                frame: Frame::door(width, height),
                slides: false,
                sill: 0.0,
            },
        );
        self
    }

    pub fn window_type(mut self, name: &str, width: Mm, height: Mm, sill: Mm) -> Self {
        let t = WindowType {
            width,
            height,
            sill,
            every: None,
            frame: Frame::window(width, height),
            opens: None,
        };
        self.p.types.window.insert(name.into(), t);
        self
    }

    /// Adds any element; the other element methods are shortcuts for this.
    pub fn element(mut self, level: &str, name: &str, data: ElementData) -> Self {
        self.p.elements.push(Element {
            level: level.into(),
            name: name.into(),
            data,
            arcs: Vec::new(),
        });
        self
    }

    /// Column at an anchor, named after its intersection (`A/1` → `A-1`).
    pub fn column(self, level: &str, column_type: &str, at: Anchor) -> Self {
        let name = at.grid.id_name();
        let c = Column {
            column_type: column_type.into(),
            at,
            rotation: 0.0,
            height: None,
            lean: Default::default(),
        };
        self.element(level, &name, ElementData::Column(c))
    }

    /// Column at `A/1`.
    pub fn column_at(self, level: &str, column_type: &str, at: &str) -> Self {
        self.column(level, column_type, Anchor::at(gref(at)))
    }

    /// One column at every grid intersection (`column C60 at grid *,*`).
    pub fn columns_everywhere(mut self, level: &str, column_type: &str) -> Self {
        let refs: Vec<GridRef> = self.p.grid.intersections().collect();
        for r in refs {
            self = self.column(level, column_type, Anchor::at(r));
        }
        self
    }

    /// Slab over a polygon of intersections.
    pub fn slab(self, level: &str, name: &str, slab_type: &str, boundary: Vec<Anchor>) -> Self {
        let s = Slab {
            slab_type: slab_type.into(),
            boundary,
            balcony: false,
            pitch: None,
            dormer: None,
        };
        self.element(level, name, ElementData::Slab(s))
    }

    /// Slab over the rectangle `a .. b` (`slab S25 within A/1 .. F/4`).
    pub fn slab_within(self, level: &str, name: &str, slab_type: &str, a: &str, b: &str) -> Self {
        self.slab(level, name, slab_type, rect(a, b))
    }

    /// Wall along an axis between two crossing axes (`wall W20 along 1 from A to F`).
    pub fn wall_along(
        self,
        level: &str,
        name: &str,
        wall_type: &str,
        axis: &str,
        from: &str,
        to: &str,
    ) -> Self {
        let path = WallPath::Along {
            axis: axis.into(),
            from: from.into(),
            to: to.into(),
            offset: 0.0,
        };
        self.wall(level, name, wall_type, path)
    }

    pub fn wall(self, level: &str, name: &str, wall_type: &str, path: WallPath) -> Self {
        let w = Wall {
            wall_type: wall_type.into(),
            path,
            height: None,
            lean: 0.0,
            under: false,
            dormer: None,
        };
        self.element(level, name, ElementData::Wall(w))
    }

    pub fn beam(self, level: &str, name: &str, beam_type: &str, start: &str, end: &str) -> Self {
        let b = Beam {
            beam_type: beam_type.into(),
            start: Anchor::at(gref(start)),
            end: Anchor::at(gref(end)),
            top_offset: 0.0,
            rise: 0.0,
        };
        self.element(level, name, ElementData::Beam(b))
    }

    pub fn door(self, level: &str, name: &str, door_type: &str, wall: &str, at: Mm) -> Self {
        let d = Door {
            door_type: door_type.into(),
            wall: wall.into(),
            at,
            into: None,
            hinge: None,
        };
        self.element(level, name, ElementData::Door(d))
    }

    pub fn window(self, level: &str, name: &str, window_type: &str, wall: &str, at: Mm) -> Self {
        let w = Window {
            window_type: window_type.into(),
            wall: wall.into(),
            at,
            sill: None,
            corner: [None; 2],
            lies: None,
        };
        self.element(level, name, ElementData::Window(w))
    }

    /// Void through a slab (shaft, stair well).
    pub fn slab_void(self, level: &str, name: &str, slab: &str, boundary: Vec<Anchor>) -> Self {
        let host = OpeningHost::Slab {
            slab: slab.into(),
            boundary,
        };
        self.element(level, name, ElementData::Opening(Opening { host }))
    }

    pub fn space(self, level: &str, name: &str, usage: &str, corners: &[&str]) -> Self {
        let s = Space {
            usage: usage.into(),
            boundary: anchors(corners),
            massing: false,
        };
        self.element(level, name, ElementData::Space(s))
    }

    pub fn stair(self, level: &str, name: &str, stair: Stair) -> Self {
        self.element(level, name, ElementData::Stair(stair))
    }

    /// Finishes the model with levels sorted by elevation.
    pub fn build(mut self) -> Project {
        self.p
            .levels
            .sort_by(|a, b| a.elevation.total_cmp(&b.elevation));
        self.p
    }
}

fn spaced(names: &[&str], spacing: Mm) -> Vec<Axis> {
    names
        .iter()
        .enumerate()
        .map(|(i, n)| Axis {
            name: (*n).into(),
            position: spacing * i as Mm,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ElementId, Kind, Point2};

    fn frame() -> Project {
        let mut b = ProjectBuilder::new("Frame")
            .grid_x(&["A", "B", "C"], 7500.0)
            .grid_y(&["1", "2"], 6000.0)
            .levels("L", 3, 0.0, 3000.0)
            .column_type("C60", 600.0, 600.0, "concrete")
            .slab_type("S25", 250.0, "concrete");
        for l in ["L00", "L01", "L02"] {
            b = b
                .columns_everywhere(l, "C60")
                .slab_within(l, "S1", "S25", "A/1", "C/2");
        }
        b.build()
    }

    #[test]
    fn three_storey_frame_counts() {
        let p = frame();
        assert_eq!(p.levels.len(), 3);
        assert_eq!(p.elements.len(), 21);
        assert_eq!(p.count_by_kind(), [(Kind::Slab, 3), (Kind::Column, 18)]);
        assert_eq!(p.elements_on("L01").count(), 7);
        assert_eq!(
            p.elements_on("L01")
                .filter(|e| e.kind() == Kind::Column)
                .count(),
            6
        );
        assert_eq!(p.storey_height("L00"), Some(3000.0));
        assert_eq!(p.storey_height("L02"), None);
    }

    #[test]
    fn ids_and_lookup() {
        let p = frame();
        let id = ElementId::parse("L02/column/B-2").unwrap();
        let c = p.element(&id).expect("column B-2 on L02");
        assert_eq!(c.type_name(), Some("C60"));
        let ElementData::Column(col) = &c.data else {
            panic!("not a column")
        };
        assert_eq!(p.grid.resolve(&col.at), Some(Point2::new(7500.0, 6000.0)));
        let ids: Vec<String> = p.elements_on("L00").map(|e| e.id().to_string()).collect();
        assert_eq!(ids[0], "L00/column/A-1");
        assert_eq!(ids[6], "L00/slab/S1");
        // same input, same IDs
        assert_eq!(
            ids,
            frame()
                .elements_on("L00")
                .map(|e| e.id().to_string())
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn levels_sorted_by_elevation() {
        let p = ProjectBuilder::new("x")
            .level("L01", 3000.0)
            .level("B01", -3000.0)
            .level("L00", 0.0)
            .build();
        let names: Vec<&str> = p.levels.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(names, ["B01", "L00", "L01"]);
        assert_eq!(p.level_above("B01").map(|l| l.name.as_str()), Some("L00"));
    }

    #[test]
    fn core_walls_shaft_stair_and_doors_are_expressible() {
        let core = |dx: Mm, dy: Mm| Anchor::at(GridRef::new("B", "1")).offset(dx, dy);
        let p = ProjectBuilder::new("Core")
            .grid_x(&["A", "B", "C"], 7500.0)
            .grid_y(&["1", "2"], 6000.0)
            .levels("L", 2, 0.0, 3000.0)
            .wall_type("W30", 300.0, "concrete")
            .slab_type("S25", 250.0, "concrete")
            .door_type("D90", 900.0, 2100.0)
            .window_type("F12", 1200.0, 1500.0, 900.0)
            .slab_within("L01", "S1", "S25", "A/1", "C/2")
            .wall(
                "L01",
                "core-s",
                "W30",
                WallPath::Between {
                    start: core(0.0, 1000.0),
                    end: core(3000.0, 1000.0),
                },
            )
            .wall_along("L01", "facade-1", "W30", "1", "A", "C")
            .door("L01", "D1", "D90", "core-s", 1000.0)
            .window("L01", "F1", "F12", "facade-1", 2000.0)
            .slab_void(
                "L01",
                "shaft",
                "S1",
                vec![
                    core(0.0, 1000.0),
                    core(3000.0, 1000.0),
                    core(3000.0, 4000.0),
                    core(0.0, 4000.0),
                ],
            )
            .stair(
                "L00",
                "ST1",
                Stair {
                    stair_type: String::new(),
                    start: core(500.0, 1500.0),
                    end: core(500.0, 4000.0),
                    width: 1200.0,
                    to_level: "L01".into(),
                    back: None,
                    riser: Stair::MAX_RISER,
                },
            )
            .space("L01", "office", "office", &["A/1", "B/1", "B/2", "A/2"])
            .beam("L01", "B1-2", "BM", "B/1", "B/2")
            .build();
        assert_eq!(p.elements.len(), 9);
        let wall = |n: &str| {
            let e = p.element(&ElementId::new("L01", Kind::Wall, n)).unwrap();
            let ElementData::Wall(w) = &e.data else {
                panic!()
            };
            p.wall_endpoints(&w.path).unwrap()
        };
        assert_eq!(
            wall("core-s"),
            (Point2::new(7500.0, 1000.0), Point2::new(10500.0, 1000.0))
        );
        assert_eq!(
            wall("facade-1"),
            (Point2::new(0.0, 0.0), Point2::new(15000.0, 0.0))
        );
        let bad = WallPath::Along {
            axis: "1".into(),
            from: "A".into(),
            to: "2".into(),
            offset: 0.0,
        };
        assert_eq!(p.wall_endpoints(&bad), None);
        let off = WallPath::Along {
            axis: "B".into(),
            from: "1".into(),
            to: "2".into(),
            offset: -150.0,
        };
        assert_eq!(
            p.wall_endpoints(&off),
            Some((Point2::new(7350.0, 0.0), Point2::new(7350.0, 6000.0)))
        );
    }

    #[test]
    #[should_panic(expected = "malformed grid reference")]
    fn builder_rejects_malformed_ref() {
        let _ = ProjectBuilder::new("x").column_at("L00", "C60", "A1");
    }
}
