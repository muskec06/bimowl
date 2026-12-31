# Changes

## What you can rely on

bimowl is before 1.0. Within `0.1.x`:

- **Language.** A model that `check` accepts today is accepted by every later 0.1 and means the same building. New
  words may come; if one takes a word you use as a name, the message says so.
- **Codes.** A code (`W0504`) keeps its meaning and is never given to something else. The wording may change: compare codes,
  not sentences.
- **IDs.** An element keeps its ID (`L03/wall/core.1`) and its IFC GlobalId as long as its level, kind and name stay.
- **Same input, same bytes.** The same version writes the same files on every system.
- **`--json`.** Fields may be added; none goes away or changes its unit.

Not promised: warnings (a later version may find more), the text output meant for reading, layout of drawings, looks of
pictures, exact bytes from one version to the next, the crates as a library, the page in the browser.

A change that breaks a promise makes it 0.2 and is listed here with what to do.

## 0.1.0 (not released yet)

The first version.

- A building as a short text on a grid: levels, templates, overrides, parameters, options, regions, round and leaning
  shapes, pitched roofs, rooms, furniture, styles, shafts and services, a site.
- `check` with located messages; `test` against a brief; `clash`; `structure` and `services` for pre-sizing.
- A numbered set of drawings with title block and cover, in English, Turkish or German.
- The walls of a room from inside, with finishes, doors, windows and furniture and their sizes: `draw --room kitchen`, and
  `sheets rooms kitchen, bath` for the set.
- Works on a building that stands in sections and elevations too (`draw --elevation north --works`), and the plan of a level
  that goes altogether.
- Large models are quicker: `check` of 20,000 elements takes under a second, and the web page shows an edit of them in about one.
  `build --glb x.glb --no-ifc` writes the picture alone.
- The web page shows a building that stands before, after and with its works in colour, in 3D, on plans and in numbers;
  `build --glb works.glb --works` writes that shape. A `shaft` below `works` takes the place of the one with its name.
- `changes`: what is different between two states of a model; `draw --since` puts clouds round it.
- Level terraces and gardens on ground that falls: `site paving … level -3000 wall 250 guard 1000`, with the walls that hold the earth, their guards, and the earth dug and filled in `stats` and `qto` (W0569, W0570);
  `steps east` or `drive north to street` lead from them to the ground or the street, with their risers or slope found by bimowl. Walls, guards, steps and earth have prices of their own (`map … terrace wall`),
  rows in the spreadsheet, and stand on the plot in the IFC, from where `import` reads them back.
- `check` finds doors that lead over a hole or into the air, edges of holes without a guard, and a plot with no way from the
  street to the door (W0571 to W0573).
- `at` of a door, window or opening `on 3 between A and B` counts from the axis named first, whichever way the wall runs. Until now it
  counted from the start of the wall: `bimowl check <model> --recount` lists the lines this moves and what keeps their place.
  `at 300 from B` or `from north` names the end, `hinge west` the side a leaf hangs on. `on 3 between …` also finds a side of a `loop`.
- IFC says how each door swings (`OperationType`), with one type of the same name for each way, and `import` reads it.
- `works`: a line in the model between the building that stands and what is done to it; quantities and cost of taking down
  and of building, `Status` in IFC, `--before` for the state before, a plan in yellow and red (`draw --works`).
- IFC4, GLB, plans, sections and elevations (SVG, DXF, AutoLISP, DWG through a converter of yours), coloured plans.
- Quantities, facade shares, homes with net and gross area, hours of sun and a price list, a budget from your price book (CSV, XLSX).
- IFC of other programs read in, without editing them.
- One page for a phone to choose a home on, without a server.
- Pictures through Blender, if you have it.
- Fire: types say minutes (`fire REI 60 by "…"`), rules ask for them by what lies between; `bimowl fire` finds which rooms burn together and why,
  `draw --fire` and `--ways` show it; exits, dead ends, protected stairs; files for JuPedSim and FDS (docs/FIRE.md).
- Sound: types say the dB of a test (`sound Rw 52 C -2 by "…"`), rules ask for them by what lies between; `AcousticRating` in the IFC, both ways;
  `bimowl sound` adds up what lies between two rooms and what goes round it, and tells steps from above
  by `Lnw` of a slab and `dLw` of its layers or of a `finish … floor` (docs/SOUND.md). `check` tells W0614 where a lift, a riser, plant or a bath of another home lies by a bedroom; `rule quiet` names other rooms;
  W0615 holds rooms against `rule room sound min DnT 52` and `rule room steps max 54`, with the limits of the Turkish regulation in `rules tr`; `draw --sound` shows it, `sound --csv` lists it.
- A year of heat: `site months …`, `site sun …` and `g 0.55` of a window; `bimowl heat --year` tells kWh by month, by part and by home; `bimowl heat <weather>.epw`
  prints the lines from a file of weather.
- `site hot 36` and `bimowl heat --cool`: what each room needs cooled on a hot clear day, at what hour, and what brings most (docs/HEAT.md).
- `shape cooler … cools 2500`: a unit high on a wall, in plan, 3D and IFC; `check` warns where it is too small (W0617).
- `bimowl heat --pipes` tells what the pump of a heating has to give, and the pressure taps ask for; `bimowl air` the fan of each shaft (docs/PIPES.md).
- `bimowl heat --pipes` tells kW of the boiler, litres of hot water and the vessel; `watts` and `litres` of a boiler are judged (W0618, W0619).
- `tank`, a piece that keeps cold water, with `litres`; `rule piece litres min 100 for tank` holds them against the persons (W0620); its water weighs on the columns.
- `finish … floor <material> warm 150`: pipes in the floor; `heat --rooms` tells W/m2, the water it takes, metres and loops, W0583 counts it.
- `bimowl heat <file> --epanet water.inp` writes cold and hot water for EPANET (docs/PIPES.md).
- Warm floors (`finish living floor oak warm 150`, `manifold`), boilers, tanks, units that cool, pumps and water pressure in `heat`, a file for EPANET.
- `bimowl areas`: what is built, level by level and by use. The hole of a stair, ramp or shaft no longer comes off the floor ratio.
- `draw --detail <wall type>`: a strip of the building at 1:20 from footing to roof, with the layers of all it cuts; `--detail <window type>`: its
  sill, head and jamb at 1:10.
- `areas` ends with earth dug for the building (`site pit room 800 slope 60 degrees`), cars against bays (`rule cars 1 for 3 homes up to 80 m2`, W0622) and
  trees (`rule trees 1 for 30 m2`, W0623; `rules tr` has it).
- `forms areas`: the lines of a permit; a wall that crosses under a beam is no clash.
- `parking` may lie on the plot beside the building, on the storey at the ground.
- `draw --areas`: the sheet of areas, storeys with their parts numbered and the tables beside them; part of a set where the model says what counts.
- `areas --units`, `unit shop-1 with store-1`, `shares 1000 by gross`: what one can own, its part of what is common and of the land.
- `rule ratio not …`: what does not count for the floor ratio; `rules tr` has the lines of Turkish regulations, so the ratio of a model with it changes.
- Walls moved by `offset` join their neighbours at corners and tees; no W0502 for them any more.
- `bimowl heat --areas`: heated area, volume and the envelope by where it looks, as a certificate asks.
- `bimowl heat --idf` for EnergyPlus and `--gbxml`: rooms, faces with layers, windows (docs/HEAT.md, with both results side by side).
- Damp: `bimowl heat --damp` tells whether water gathers inside a wall or roof in winter and dries again, `check` warns with W0616;
  `vapour brick 8` and `vapour foil sd 100` say how well a layer holds vapour back (docs/HEAT.md).
- Light: lamps from the IES and LDT files you have, lux from place to place, evenness, glare, a lamp chosen from a folder (docs/LIGHT.md).
- `bimowl ways`: how far one walks from each room to a stair or outside, and `rule room way max`; a stair without a door is told.
- A wing at an angle with axes of its own: `grid x P..R every 6000 turned 30 at D/3`.
- Lifts: `shaft lift within lift levels L00..L05 cars P8 doors south` puts the cars and a door on every level
  (`stops L00, L15..L29`: on some), `walls W20` the walls of any shaft; rules for their size.
- `people 10 m2 for office` and `bimowl people`: persons by level, lift traffic on a morning, storeys and steps of each stair;
  stairs with `riser 160`; rules `from 4 storeys` and `without lift`, number of lifts, steps without a landing.
- Floors half a storey apart: `level E01 at 1500 use living part east`, `stair … up half`; plans show both halves.
- `edit` takes several places in one call, finds a line that has moved and can end with `test --final`.
- `bimowl schedule`: `work` lines of the price book give weeks, a picture by level and money by month; `preview --week N` draws the site then.
- Loads of services: `demand` lines say what rooms take; `bimowl services` adds it up by shaft and run, with speeds.
- Foundations: pads, strips and rafts by what stands on them, their plan, concrete and pressure on the soil;
  every example has some.
- Round roofs: `vault 4000 along x` and `dome 4000`. Facades in front of the floors: `wall SKIN loop A/1 .. D/3 out 600`,
  and screens of `fins 50 every 600` or `louvres 40 every 300`.
- Walls that lean, straight and round: `wall C20 circle C/2 radius 14700 lean 450 out`.
- Stairs with a landing, fitted into a region: `stair within well from south turn right as st`.
- The limits of Turkish regulations that can be measured, with their articles (`rules tr`).
- `bimowl mcp` for agents, a language card and small whole models (`forms`).
- The same compiler in a web page.
- Homes laid out alike in one line: `rooms in flat-1, flat-2 …`, `door … between hall and bath of flat-1, flat-2`.
