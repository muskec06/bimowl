# Phase 12 history

### phase-12/01-rooms-with-doors — done (be0cae9)
- What exists: crates/bimowl-lint/src/access.rs (`access`, W0539, raster walk per level); doors in residential-6, tower-30, the start of the residential evals, docs/AGENT-PROMPT.md and docs/FORMS.md; 38 of 48 recorded runs pass as before
- Next step will use: bimowl-render render.py and `shot` lines; nothing of this step
- Run: `cargo test -q -p bimowl-lint rooms_can_be_entered`
- Decision: D-114; interiors D-112, D-113 (planned between steps)
- Finding: every finding looked at was real, no false alarm; the prompt card itself had shown rooms without doors
- Open: residential-6 has columns in the middle of its corridor and no landing in its core (now in 02d); fixture guggenheim keeps one shut room; whether a stair core itself can be left is judged only through the rooms

### phase-12/02a-mood-light — done (8d70c8b)
- What exists: `Mood` in core shot.rs, `mood day|dusk|overcast` on a `shot`; assets/skies.txt (2 skies); bimowl-render `lamps::lamps(p, g)`, `light(mood, inside)`; render.py `edge`, `rained`, `hang`, photographed sky; examples podium-tower and house have a shot `evening`
- Next step will use: `lamps::Lamp{at,small,warm}` hangs in every room; job.json `lamps`, `edges`, `skies`; a room is a space up to 60 m2
- Run: `bimowl assets fetch && bimowl render examples/podium-tower --shot evening --draft`
- Decision: D-115 (skies from Poly Haven, lamps only in the picture, no random seed)
- Open: puddles only within 35 m of the camera (farther they look like a sea); all lamps are plain squares or bars until 02f; the ground is empty until 02b

### phase-12/02c-furniture — done (40aa3f6)
- What exists: `furnish <room>: <piece> <place>` and `type piece` (core resolve/furnish.rs, `Piece`, `PiecePlace`, `PIECES`); bimowl-geom furniture.rs; plan layers A-FURN and P-FIXT; IFC furniture and sanitary terminals; count and price; `bimowl forms furniture`; tests/fixtures/flat
- Next step will use: `furniture::frames(p, items)` gives every piece its `Frame{back,front,width,depth}` or the reason it has none; `furniture::clear(items, space)` is the room between its walls
- Run: `bimowl draw tests/fixtures/flat --level L00 -o plan.svg`
- Decision: D-116 (relation in the model, place in geometry, own shapes from sizes)
- Open: pieces may overlap each other, columns or door swings unseen until 02d; IFC import leaves furniture out; the examples have none until 02f
