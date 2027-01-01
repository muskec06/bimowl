# bimowl — project definition

Do not read end to end in a working session; grep the section you need.

## 1. Goal
An AI agent turns a brief ("30 storeys, two cores, 7.5 m grid, 4 flats per floor") into a
verifiable building model and its deliverables: IFC for Revit/ArchiCAD, DXF plans and
sections, a 3D preview, quantities and a cost estimate. The building is a short text model;
everything else is compiled from it. The user drives it with the agent they already have
(Claude, another model, a local model): no per-seat licence, works offline, data stays local.

First user: a contractor-side budget engineer. The path model → quantities → cost → progress
payments is the part no competitor serves, so it gets depth first; design breadth follows.

## 2. Positioning (scan of 2026-12)
| Group | Examples | Gap we use |
| --- | --- | --- |
| Commercial agent BIM | Snaptrude Agent, Motif Design, Autodesk Forma + Revit MCP | Closed, cloud, architect-focused, paid per seat |
| Incumbent BIM | Revit (~$3,000/yr), Archicad, Vectorworks | Price; not built for agents |
| Open text/agent BIM | BuildingML (text → IFC4, Rust), HarnessBIM (agents + IfcOpenShell), MCP4IFC, Text2BIM, text2IFC | Early, no traction, no drawings/DXF, no cost chain |
| Free GUI BIM | Bonsai (Blender), FreeCAD BIM | Not agent-native |
| Building blocks | IFClite (Rust/WASM IFC toolkit, MPL-2.0), IfcOpenShell (LGPL) | We reuse them (§6) |

Not seen anywhere in the scan: constraint/grid-based placement instead of coordinates,
dimensioned DXF sheets, a quantities → cost items → budget chain, a contractor focus.
We do not try to out-build Snaptrude or Motif as a general design platform.

## 3. Architecture
```
brief ──agent──▶ .bimowl text model ──parse──▶ AST ──resolve──▶ semantic model (bimowl-core)
                                                                  │
          ┌────────────────┬───────────────┬───────────────┬──────┴────────┐
          ▼                ▼               ▼               ▼               ▼
      IFC4 / GLB       views → DXF     quantities      checks          bridges
      (own writer)     SVG, PDF        → cost          (lint, brief    (Revit MCP,
                                                        tests, clash)   AutoLISP)
```
- Semantic model: project, site, levels, grids, types, elements (wall, slab, column, beam,
  opening, door, window, stair, space), relations, stable IDs. Most elements are prisms, so no
  heavy solid kernel is needed; openings are 2D polygon operations on the host profile.
- Progressive design: brief → massing → cores and grid → typical floor → detail. Each level is
  a small file; lower levels are produced by rules. Storeys are "template + overrides".
- Brief as tests: the brief becomes a machine-checkable requirements file; the agent edits the
  model until the checks pass.
- Checks feed back to the agent as short located diagnostics.

## 4. Language (draft; fixed in phase-0/02)
```
building "Sample Tower"
grid x A..F every 7500
grid y 1..4 every 6000
level L00 at 0
levels L01..L28 from 3200 step 3000 use typical

type wall   W20 thickness 200 material concrete
type column C60 section 600x600 material concrete
type slab   S25 thickness 250

template typical
  column C60 at grid *,*
  slab S25 within A/1 .. F/4
  wall W20 along 1 from A to F
  door D90 in wall 1 between A and B offset 1200

override L10
  remove column at C/2
```
File extension `.bimowl` (D-012). Multi-file projects import storey, type and check files.

## 5. Phases
| Phase | Name | Outcome |
| --- | --- | --- |
| 0 | Foundation | Model core, language v0, resolver, `bimowl check`, three example buildings |
| 1 | IFC and 3D | Own IFC4 STEP writer, GLB export with per-type materials, axonometric SVG preview the agent can look at, IfcOpenShell validation in CI |
| 2 | Quantities and cost | Takeoff from the model; cost from a user-supplied price book; budget export (CSV/XLSX) |
| 3 | Checks | Brief-as-tests, geometric lint, clash, IDS |
| 4 | Agent tooling | MCP server, AGENTS.md, system prompt, evals (tokens, success rate) |
| 5 | Drawings | Plan, section, elevation → SVG and layered, dimensioned DXF |
| 6 | IFC in | Reader adapter (IFClite), takeoff and checks on models from other tools |
| 7 | Constraints and options | Constraint placement, progressive design workflow, option comparison |
| 8 | Visualization | Photorealistic stills and walkthrough video for marketing: shots (camera, sun, season) declared in the model, facade detail, material library, headless Blender render bridge |
| 9 | Structure | Column/beam continuity, pre-sizing warnings, analytical model export |
| 10 | Bridges | Revit MCP bridge, AutoLISP target, DWG via converter, clean export for Twinmotion/D5/Lumion |
| 11 | Building services | Shafts, plant rooms, ceiling void; main ducts, pipes and trays by relation; clash, clear height, takeoff (preliminary design, D-094) |
| 12 | Productization | WASM playground with a clean 3D viewer, showcase gallery, docs site, release, regional rule and cost packs |
| 13 | Real buildings | Stairs with landings, an example by the rules, ways to an exit, wings at an angle, half storeys, first foundations |
| 14 | Whole buildings, fewer mistakes | Agents that finish in fewer calls, foundations in every example, rough loads of services, order of building, cladding in front of columns, domes |
| 15 | To show and to sell | Homes with net and gross areas, sales plans, PDF, a catalogue in one command, boards, a villa, sun and prices, a page to choose a home on |
| 16 | Checks and shapes left over | Agents that size before they draw, footings at two depths and punching, holes in roofs and leaning walls, the garden on plans |
| 17 | The plot and a set of drawings | What the plot allows (coverage, floor ratio, distances), lists of doors, windows and rooms, one numbered PDF set, ground that falls |
| 18 | Buildings that change | Doors that open, sheets in the language of the model, what changed since the last issue, work on standing buildings, a model of 20,000 elements, walls that hold earth |
| 19 | Rooms, doors and gardens one can use | A way to every door and no hole without a guard, doors placed as one means them, steps and drives of terraces, the walls of a room as sheets, works in sections and on the page, large models on the page |
| 20 | Fewer rounds, sheets for the site | The words one says and answers that name the line to write, pictures of drawings for the agent, plans and gardens that share a sheet, sizes and points for fitters, works told in full, guards of flights, quick checks |
| 21 | Fewer looks, a house one can heat | Answers that end the looking, the last flaws of plans, landings and points, U-values of walls and roofs with their limits, the ground in the IFC |
| 22 | Roofs, looks and warmth by room | What live runs met, looks that survive an IFC, gutters and outlets, dormers, the heat each room needs and its radiator |
| 23 | What one sees | Elevations that hide what is behind, plans and coats of attics, furniture that comes back from an IFC, pipes for radiators |
| 24 | Corners, names and water | Walls that meet under a roof, names one can read on plans, water and waste pipes found like those for heating |
| 25 | Pipes one can see | Diagrams of risers, stacks and vents to the roof, pipes in pictures, finishes that come back from an IFC |
| 26 | Works one can price | Finishes for one room or level, works that cost what changes, pipes of works in 3D and in renders, beams in the way of waste, furniture under slopes |
| 27 | Pipes one need not look for | Where waste is seen and what hides it in one answer, pipes that stand stay in works, radiators that fit the need, pipes that cross |
| 28 | Power one can wire | Circuits from a board to the sockets, switches and lights that are there, ways and metres of cable, a plan and a board diagram for the electrician, circuits in the IFC and in works |
| 29 | Air one can breathe | Rooms without air are named, extract air finds its way to a shaft with sizes, in sheets, IFC, quantities and works |
| 30 | Ceilings one looks up at | One answer to what hangs over a room and how low its ceiling comes, a plan of ceilings with lights and grilles, ceilings with edges, strips and light in the pictures |
| 31 | Light one can plan | How bright the lamps make a room, lamps in even rows from one line, lamps with a shape, a list and their light in pictures by night |
| 32 | Shafts one need not search | Waste judged along its way, casings of shafts with one word, a place for a shaft and the wet room round it found by the program, what is left over of lamps |
| 33 | Light one can measure | Lamps from the IES and LDT files of makers that the user has, lux from place to place with what surfaces give back, evenness and glare, curves on the plan and colours in 3D, a lamp chosen from a folder of files (D-259) |
| 34 | Fire one can plan for | Which rooms a wall or slab lies between; minutes of fire and dB of sound a type says, in the IFC too; ways out, exits and dead ends, compartments and whether their walls hold long enough, by rules one writes; a file for FDS or JuPedSim |
| 35 | Quiet one can plan for | Sound through walls and slabs from room to room, a first estimate from the values makers measured, noisy rooms beside quiet ones; a list for a program of acoustics |
| 36 | Warmth one can count | Damp inside a wall, what a building needs in a year as a first estimate; files for EnergyPlus and gbXML; a list of what an energy certificate asks |
| 37 | Pipes one can run | What pressure the farthest radiator, tap and fan ask for, and the pump or booster for it; what each room needs cooled and the size of its unit; litres of tanks and expansion vessels, the kW of a boiler with hot water; loops of a warm floor on the plan; a file for EPANET |
| 38 | Drawings a permit asks | What is built, level by level and by use; the floor ratio a town counts, by lines one can read; homes with their share of what is common; a sheet of areas; sections through walls and roofs at 1:20, cuts where parts meet; earth dug out, cars and trees asked |
| 39 | Fewer calls for a model | Where the calls of recorded runs go; several questions in one call; the numbers of the reports in the last answer; hints with a place that was tried and with the line's own numbers |
| 40 | Air that is brought in | What outside air takes of heating and cooling; a unit that gets heat back; ducts of supply found as those of extract are; sheets, IFC and quantities; the way back from the halls; what the fans must press |
| 41 | Cars that reach their bays | The way from the street to each bay for a car of a given width and turn; slopes, heights and breaks; room to turn in; the curves on a sheet |
| 42 | Ways without steps | Which rooms one reaches on wheels from the street and from the bays; room to turn; slopes for people beside steps; lifts and bays wide enough; the ways on a sheet |
| 43 | Daylight one can measure | What part of the light outside comes to a table, through windows and skylights and past what stands outside; light thrown back; hours of sun by room and garden; curves on a plan; what it saves of the lamps |
| 44 | Carbon one can count | Kilograms of CO2 of what is built, from values the user has for materials and a book of them like that of prices; what heating, air and lamps give off in a year; two ways to build the same wall side by side; a limit in the brief; a sheet |
| 45 | Timber one can build | What carries is told and nothing carried by nothing passes; walls of timber and studs carry; rules of thumb for timber and masonry; timber in drawings, pictures and files; an example |
| 46 | Facades, stairs and gardens one can show | Boards, panels and seams of a facade as a word of its look; stairs with a material that is counted; hedges, fences, beds and furniture outside; studs in every sum |
| 47 | A house that holds on a second look | A wall over an opening with nothing under it is told; furniture before doors; doors that slide and gates with leaves; lamps of the garden and pictures by night; a planting plan with its list |
| 48 | From the street to the door | A path named by the door it leads to, with its steps; gates that hang on paths; trees, beds and terraces that leave ways free; halls, landings and service rooms furnished |
Order (D-014): quantities come right after geometry because they are cheap, dependency-free
and prove the geometry (volumes and areas must add up). Checks and agent tooling come before
the long-tail phases so the language is measured with real agents while it is still cheap to
change. Drawings follow on a stable language; foreign IFC is the first phase with an
external dependency.
Visualization (D-017) sits after constraints because photoreal quality is limited by model
detail, not by the renderer: it needs facade elements (balconies, railings, frames, curtain
walls), materials and site context first, and it can then also render foreign IFC (phase 6).
After phase 14 (not scheduled): placed devices of services, roofs in depth, free-form geometry adapter.
Each phase must be useful on its own. The last step of a phase writes the next phase's steps.

## 6. Dependency policy (D-003, D-010)
| Tool | Use | Risk | Fallback |
| --- | --- | --- | --- |
| IFClite | IFC reading, viewer | Medium: moves fast | Adapter crate; pin; own minimal reader for the subset we need |
| IfcOpenShell | CI oracle only | Low | Skip the oracle job, keep golden tests |
| BuildingML | Ideas and MIT code for the language/STEP writer | High as a dependency | Not a dependency; borrow with attribution |
| Revit MCP server | Optional bridge | Medium: tech preview | Feature is optional |
| PyNite or similar | Optional structure checks | Low | Feature is optional |
Rules: core has no external dependencies; one adapter crate per tool; pinned versions; golden
outputs compared on every upgrade; no GPL code in-process (Bonsai, Sculta: separate process at most).

## 7. Acceptance criteria (product level)
- A 30-storey frame-and-core tower (about 20,000 elements) compiles to IFC in under 2 s.
- Its source is under 150 lines and an agent can change the typical floor in one edit.
- The exported IFC opens in Revit and in one open viewer with correct storeys and element classes.
- Quantities from our model and from the re-imported IFC agree within 0.5 %.
- Agent eval: a reference brief reaches passing checks in a bounded number of tool calls;
  tokens per task are reported in README from a script.

## 8. Out of scope
- Structural analysis and any engineering sign-off; licensed-engineer responsibility stays with people.
- Construction-document quality sheet sets (target is concept and preliminary design).
- Native DWG or RVT writing (DXF, IFC and bridges instead).
- Free-form geometry in the core (later, as an optional geometry adapter).
- A render engine of our own (D-016, D-017): photoreal output comes from Blender driven as a
  separate process; AI image/video enhancement is an optional adapter decided later.

## 9. Open questions
- Regional cost packs (Turkey first): source and licence of official cost items; needed for
  phase 12, not for phase 2 (D-015).
- Check of Turkish quantity/cost software for AI and IFC support before phase 12 packs.
- Name availability on crates.io, npm and as a domain before any publish.
- Visualization: asset packs must be CC0 or similarly free and are downloaded, never committed;
  AI enhancement (external service or local GPU model) is a cost decision for the owner.
- Income model: hosted version, regional packs, support, link to buildowl.
