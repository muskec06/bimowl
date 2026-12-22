# Phase 8 history

### phase-8/01a-railings — done (65b34ad)
- What exists: `Kind::Railing` (last kind), model `Railing{railing_type, path}`, `RailingType`,
  `Infill`; geom `railing(t, a, b, z)`; IFC `IfcRailing` out and in; layer A-HRAL; lint W0508;
  sample price item RAILING; goldens lang/err-railings, resolve/railings. Step 01 split in 01a/01b.
- Next step will use: elements.rs `ElementData::Railing` and `B::hosted` (each bay), qto summary.rs
  `summary`, lint W0507 `GRID_MARGIN`.
- Run: `cargo run -q -p bimowl-cli -- preview tests/golden/resolve/railings.bimowl -o /tmp/r.svg`
- Decision: D-057.
- Open: no example uses a railing yet; no curved or sloping (stair) rails; clash ignores railings.

### phase-8/01b-balconies — done (225edcc)
- What exists: resolve/balconies.rs (`B::balcony`, E0127), rooms.rs `half_on`, `Slab.balcony`,
  `Draft.balcony` (`remove/replace balcony`), `at` with `each bay`, doors `each bay`; qto
  `Summary.balcony`; lint W0509; IFC ObjectType BALCONY out and in; draw `balcony_points`;
  residential-6: 25 balconies, 145 → 132 m of railing to stay inside its budget.
- Next step will use: bimowl-glb/src/svg.rs (`faces`, coverage raster, `write_geometry`).
- Run: `cargo run -q -p bimowl-cli -- check examples/residential-6`
- Decision: D-058.
- Open: preview paints some hidden walls over roofs (older than this step) → 01c; wide doors are
  drawn as one leaf; balconies only on the outermost axes.

### phase-8/01c-preview-order — done (5a06611)
- What exists: bimowl-glb/src/svg.rs `scene(&[Shape]) -> Scene{all, order, size}`, `front` (depth
  buffer), `paint_order` (cheapest face first when solids run into each other).
- Next step will use: geom `openings`/window solids, `WindowType`, ifc window and door writers.
- Run: `cargo run -q -p bimowl-cli -- preview examples/residential-6 -o /tmp/r.svg`
- Decision: D-059.
- Open: thin strips of columns are lost where a wall runs through them (under 2 % of pixels);
  wide doors are drawn as one leaf.

### phase-8/02a-frames — done (80d6aa5)
- What exists: model `Frame{width, panes, material, glass}` (`window`, `door`, `glazed`,
  `glass_area`) on both types; geom frames.rs → `Item.parts: Vec<Part{pane, material, solids}>`;
  glb `Shape.parts`, shared meshes; `write_detailed`, `--detail`; qto `GlassArea`; E0128.
- Next step will use: `Item.parts`, `Part`, `WallType`, glb `shape(item, detail)`, `glazing`.
- Run: `cargo run -q -p bimowl-cli -- draw examples/residential-6 --elevation south -o /tmp/e.svg`
- Decision: D-060.
- Open: IFC detail carries one body without a material per part; doors swing always to one side.

### phase-8/02b-curtain-walls — done (652fedc)
- What exists: `WallType.curtain: Option<Curtain{mullion, every, spandrel}>`; geom frames.rs
  `curtain(&Facade, &Curtain, voids)`, `crossings`; qto `MullionLength`; ifc `detailed`; glb
  `sheet` (from afar), svg.rs `cut` (faces that run into each other), `drawn`.
- Next step will use: glb `colour`, `Shape.parts` material words, glb.rs materials, type props.
- Run: `cargo run -q -p bimowl-cli -- preview examples/tower-30 -o /tmp/t.svg`
- Decision: D-061 (tower-30 now 5,016 elements: 2,744 windows became mullions).
- Open: a curtain wall is `IfcWall`, not `IfcCurtainWall`, and comes back as one glass wall;
  the glass stands on the column axis, so columns show through the facade.

### phase-8/03a-looks — done (f9c9ff5)
- What exists: core `Finish` (`built_in`), `Worn`, `Types::{looks, worn, finish}`; parser `look`; resolver `check_looks`; geom `Item.{worn, sides}` (`outside`, `sides`); scripts/glb-check.js
- Next step will use: a `StmtKind` with `declare`, as `look` does; `Types::finish(word)` for ground and streets; `Ifc::new` for location and true north
- Run: `NODE_PATH=target/node/node_modules node scripts/glb-check.js examples/house`
- Decision: D-062 (looks; glTF validator in CI)
- Open: a look does not reach the IFC; steel and aluminium are metal in GLB and need an environment light in viewers

### phase-8/03b-site — done (88c9a22)
- What exists: core model/site.rs `Site{place, ground, streets, neighbours}`, `Project::plot()`; parser `site`; `bimowl_geom::site::site(p, g) -> Vec<Body{name, look, solid}>`; glb `site`, `preview --site`; W0510; svg `projected`
- Next step will use: `Place{latitude, longitude, north}` for the sun, `Project::plot`, svg `scene`/`projected` (fixed axonometric view)
- Run: `cargo run -q -p bimowl-cli -- preview examples/tower-30 --site -o /tmp/t.svg`
- Decision: D-063. Preview: small faces go only if they show little of themselves (test: at most 0.1 % of pixels change)
- Open: plot and neighbours are not in the IFC, and an imported IFC loses its place

### phase-8/04a-shots — done (b3f5e52)
- What exists: core model/shot.rs `Shot{name, stand, lens}`, `Stand`, `Compass`, `Tour`; geom `shots::camera(p, g, shot) -> Option<Camera>` (`project`, `right`, `aspect`, `shift`), `blocked`, `sees_building`; geom `sun::position`; `bimowl shots`; W0511 to W0513
- Next step will use: `Camera::project` (x right, y up in picture widths, depth), svg.rs `Face.plane`, `front`, `cut`, `paint_order`, glb `shapes`, `site`
- Run: `cargo run -q -p bimowl-cli -- shots examples/house`
- Decision: D-064
- Open: `Camera.sun` azimuth is from plan north, not true north; pictures of the shots not looked at yet

### phase-8/04b-shot-previews — done (6606d0c)
- What exists: glb view.rs `seen(shapes, camera)`, `size`; svg.rs `write_shot(p, g, camera)`, `arrange`, `repair`, `paint`; `Face.inverse`; `preview --shot`; site body `around` (500 m of land, not in `preview --site`)
- Next step will use: `glb::write` (building, site and land, always detailed), `bimowl_geom::shots::camera` (eye, forward, up, focal on 36 mm, `shift` in picture widths as Blender's `shift_y`), `Camera.sun` (altitude, azimuth from plan north), `Types::finish`
- Run: `cargo run -q -p bimowl-cli -- preview examples/tower-30 --shot plaza -o /tmp/t.svg`
- Decision: D-065
- Open: no shadows, glass is opaque in the preview; tower-30 preview takes 2 s (0.7 s before 03b)

### phase-8/05-blender-bridge — done (72ab7da)
- What exists: crate `bimowl-render` (`render(p, g, shot, Quality, blender, out)`, `job`, `find`, src/render.py inside Blender); `bimowl render --shot <name> [--draft]`; scripts/setup-blender.sh (4.5.9, 38 s); workflow `render` (manual)
- Next step will use: `job` JSON (samples, noise, exposure, white), `glass` list, GLB material names = look names; render.py `pane` as the pattern for replacing a material
- Run: `bash scripts/setup-blender.sh && cargo run -q --release -p bimowl-cli -- render examples/house --shot garden --draft`
- Decision: D-066
- Open: on 4 CPU cores a draft (640 px) takes 8-12 s outside and 21-33 s inside; full 1920x1080 took 265 s (residential-6 street) and 873 s (tower-30 office); surfaces are plain colours

### phase-8/06a-material-library — done (0783e51)
- What exists: assets/looks.txt; `bimowl_render::assets` (`all`, `Asset::file`, `fetch`), `Scratch`, `blender(program, script, input)`, `untitled` (PNG without dates); render.py `surface`, `picture`; core `Finish.texture`, `TEXTURES`; `bimowl assets [fetch]`
- Next step will use: `Asset` list and `fetch.py` for the tree's files, `geom::site::site` bodies, `SiteStmt`, `job` patterns
- Run: `cargo run -q --release -p bimowl-cli -- assets fetch`, then `render examples/residential-6 --shot street --draft`
- Decision: D-067
- Open: full 1920x1080 on 4 CPU cores: 138 s outside, 528 s inside (128 samples); draft 15 s and up to 49 s; Plaster001's real size is an estimate; no interior finishes, rooms look like a bare shell

### phase-8/06b-trees — done (f0fdd29)
- What exists: `site trees`; core `Trees`; geom `site::trees(p) -> Vec<Tree{name, at, z, height, side}>`, stand-in bodies `tree.N.stem|low|middle|top`; assets/models.txt, `assets::models()`, `Model::file`; render.py `plant`; W0514
- Next step will use: `Project` paths (`Tour`), `shots::camera`, `blocked`; `job` for one camera, render.py (scene set-up once, then many cameras); `untitled`
- Run: `cargo run -q --release -p bimowl-cli -- render examples/residential-6 --shot street`
- Decision: D-068
- Open: full 159 s (residential-6 street), 155 s (tower-30 plaza, 1200x1800); no people; `blocked` does not know the trees

### phase-8/07-walkthrough-video — done (1934434)
- What exists: geom `film::film(p, g, tour, fps) -> (Vec<Frame>, Vec<Piece>)`; render `film::Plan` (`missing`, `render`, `join`), src/join.py; render.py takes `frames`; `render --path tour [--draft] [--frames 1..100] [--estimate]`
- Next step will use: docs/PROJECT.md §5 and §7, D-009, scripts/eval.py
- Run: `cargo run -q --release -p bimowl-cli -- render examples/house --path tour --draft --estimate`
- Decision: D-069
- Open: draft of the house (12 s, 144 pictures of 480x270) took 17 min 47 s on 4 CPU cores; final quality is about 25 pictures a second at minutes each, so it needs a GPU or many machines (owner's decision); no way through doors

### phase-8/08-phase-9-plan — done (f55fd07)
- What exists: docs/steps/phase-9/01…06; eval task residential-sales (balconies, looks, site, trees, two shots) with `expect` in task.json (scripts/eval.py `shows`), live runs haiku-1 and sonnet-1
- Next step will use: lint `W0504` (crates/bimowl-lint/src/lib.rs), geom element solids and `Obstacles` as a pattern, crate layout of bimowl-lint
- Run: `python3 scripts/eval.py residential-sales`
- Decision: none
- Open: owner's decisions: a GPU machine for final films, paid AI image enhancement; `bimowl show | head` panics on the closed pipe (phase-9/05)

## Phase 8 steps

| Step | Status | Commit |
| --- | --- | --- |
| [01a-railings](../steps/phase-8/01a-railings.md) | done | 65b34ad |
| [01b-balconies](../steps/phase-8/01b-balconies.md) | done | 225edcc |
| [01c-preview-order](../steps/phase-8/01c-preview-order.md) | done | 5a06611 |
| [02a-frames](../steps/phase-8/02a-frames.md) | done | 80d6aa5 |
| [02b-curtain-walls](../steps/phase-8/02b-curtain-walls.md) | done | 652fedc |
| [03a-looks](../steps/phase-8/03a-looks.md) | done | f9c9ff5 |
| [03b-site](../steps/phase-8/03b-site.md) | done | 88c9a22 |
| [04a-shots](../steps/phase-8/04a-shots.md) | done | b3f5e52 |
| [04b-shot-previews](../steps/phase-8/04b-shot-previews.md) | done | 6606d0c |
| [05-blender-bridge](../steps/phase-8/05-blender-bridge.md) | done | 72ab7da |
| [06a-material-library](../steps/phase-8/06a-material-library.md) | done | 0783e51 |
| [06b-trees](../steps/phase-8/06b-trees.md) | done | f0fdd29 |
| [07-walkthrough-video](../steps/phase-8/07-walkthrough-video.md) | done | 1934434 |
| [08-phase-9-plan](../steps/phase-8/08-phase-9-plan.md) | done | f55fd07 |
