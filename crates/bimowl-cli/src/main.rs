// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The `bimowl` command. Commands are added phase by phase (docs/PROJECT.md §5).

use bimowl_core::math::Exact;
mod access;
mod air;
mod also;
mod areas;
mod between;
mod board;
mod built;
mod carbon;
mod cars;
mod changes;
mod choose;
mod circuits;
mod compare;
mod cool;
mod day;
mod exits;
mod fire;
mod furnish;
mod heat;
mod homes;
mod light;
mod load;
mod numbers;
mod options;
mod over;
mod places;
mod shafts;
mod since;
mod sound;
mod told;
mod works;
mod year;

use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{Descent, Look, Stage};
use load::{entry, load_ok};
use std::process::ExitCode;

const USAGE: &str = "\
bimowl — BIM as code, built for AI agents

Usage: bimowl <command> [options]

Commands:
  check <file|dir> [--no-lint] [--recount] [--also \"…\"]
                     Parse and resolve a model, then lint its geometry (W05xx);
                     print diagnostics and a summary. A directory means
                     <dir>/main.bimowl. Exit code 1 on errors. --recount only lists
                     where `at` counts from another axis than before 0.1.0.
  build <file|dir> [-o out.ifc | --no-ifc] [--glb out.glb [--works] [--services] [--lux | --day]] [--analytical out.ifc]
        [--detail low|high]
                     Write IFC4 (default: <name>.ifc in the current directory),
                     and glTF binary with --glb (--works: grey stands, yellow comes
                     down, red is new; --services: the building
                     faint, pipes for heating, water and waste, with --works
                     what becomes of them; --lux: how bright lamps make
                     each room, in colours on its floor; --day: how much
                     daylight it has, the same way; --no-ifc: it alone, which is quicker).
                     Windows and doors are one block each in the IFC; --detail
                     high gives them frames and panes.
                     --analytical: nodes, members, surfaces and loads for an
                     engineer's program, as IFC and as CSV tables beside it.
  preview <file|dir> [-o out.svg] [--level L03 | --site | --shot street]
                     [--services] [--week 20 --prices <book>]
                     Axonometric SVG picture of the model, one level, or the
                     model on its site; or what the camera of a shot sees.
  import <file.ifc> [--stats]
                     Read an IFC4 file from another tool: levels, elements by
                     kind, and what was skipped and why. --stats: elements per
                     level and volume per kind. The commands that only read
                     (check, test, clash, qto, cost, show, where, draw,
                     preview, stats) also take the .ifc in place of a model.
  draw <file|dir> (--level L01 [--services | --power | --ceilings | --lux | --day | --fire | --sound | --ways | --cars | --access | --foundations | --works [--services]] | --section S1 [--works] | --elevation north [--works] | --site [-o file]
                  | --room kitchen | --risers | --boards | --areas | --planting | --carbon --prices my.prices | --detail <wall or window type> | --lists [--csv] [-o dir] | --all [--cover picture.jpg] [-o dir]) [--tell] [--since <old>] [--paper A1] [--pdf | --png [--width 1568] | --dxf | --lisp | --dwg [--converter program]]
                     Floor plans cut 1.2 m above the level, a declared section or
                     an elevation (the facade seen from north/south/east/west; --garden: with trees,
                     hedges and fences beside and behind it and somebody for the scale),
                     dimensioned, on an A3 sheet at the smallest standard scale
                     that fits, as SVG (or layered DXF R2000 with --dxf or -o plan.dxf, or DWG
                     with --dwg by a converter you have installed: ODA File
                     Converter or LibreDWG). --lisp: an AutoLISP file whose
                     command BIMOWL draws it into the open AutoCAD drawing and
                     replaces it on the next run. --site: the
                     ground floor in its plot, with `site` lines. --risers: heating, water
                     and waste from source to last tap, extract air by shaft, storey by storey, with sizes. --areas: each
                     storey with its parts numbered, and the tables of `areas`. --planting: a mark
                     on every tree, hedge and bed with their list. --detail: an outer wall from footing to roof at
                     1:20 with the layers of all it cuts, or sill, head and jamb of a type of window at 1:10 (all: each type). --lists:
                     each type of door and window once, from outside with its
                     sizes, opening and number per level, and the rooms with
                     area, height and finishes (--csv: the rows). --room:
                     a room (its name or use, L00/kitchen) with each of its
                     walls from inside: finishes, doors, windows, furniture,
                     1:20 or 1:25. --all:
                     the whole set: a cover with the list of drawings, the plot,
                     plans, sections, elevations, rooms of `sheets rooms`
                     lines and lists, numbered, plans in one
                     scale and sections and elevations in one; a `title` line
                     of the model (client, by, date) fills the title block.
                     --since: the issue before, a model as it was: a cloud round
                     what each sheet shows otherwise, and on the cover the
                     sheets that changed and those that did not; `title issue`
                     names both.
                     --paper A2 or A1: up to that size where A3 is too small for
                     1:100. --power: lights, switches and sockets with their circuits;
                     --ceilings: what one sees looking up, with heights and lights;
                     --lux: how bright its lamps make it, in curves;
                     --day: how much of the light outside comes in, in curves;
                     --fire: minutes its walls and doors hold, red where less
                     than asked, and which rooms burn together;
                     --sound: dB its walls and doors keep out, and what rooms hear;
                     --ways: the way out of each room, exits with their people;
                     --cars: the strip a car sweeps into the worst bay (in --all too);
                     --access: the ways on wheels into the rooms (in --all where the model asks for them);
                     --boards: every board as a diagram. --services: the ducts,
                     pipes and trays of the level over its plan in grey (--all
                     has it for each level with any). --pdf, or -o with a name
                     that ends in .pdf: PDF at true scale, with --all every
                     sheet as a page of one file; also for the two below.
                     --png, or -o plan.png: a picture, to look at a sheet instead
                     of reading its SVG; --width: its longer side in points.
                     --tell: with --level, --room, --site or --all, the sheet in at most 15
                     lines of words: what stands at each wall of a room from
                     left to right, or what is on each side of the rooms of a
                     level; no file unless -o or a format is given.
  draw <file|dir> (--level L01 [-o file] | --all [-o dir]) --colour <palette> [--by use|finish|home]
                     Coloured plans for a brochure (SVG, A3): floors by use or
                     by finish, shadows, furniture, names, areas and a legend in
                     the `language` of the model. Palettes: warm, fresh, grey.
                     --by home: each home in a tint of its own.
  draw <file|dir> --home flat-1 [--colour <palette>] [--by use|finish] [-o file]
                     The sales plan of one home (SVG, A3): it alone, its rooms
                     numbered from the entrance, net and gross area.
  catalogue <file|dir> [--colour <palette>] [--by use|finish] [--cover picture.jpg] [--sun] [--prices <book>] [-o file.pdf|dir]
                     What an office sends to buyers, as one PDF (or SVG pages in
                     a folder): a cover, a page for each type of home with the
                     names and levels of all homes of it, a table of all homes.
                     --sun: hours of sun in the living rooms; --prices: what each
                     is offered for; in both this and `board`.
  catalogue <file|dir> --web [--prices <book>] [--state homes.state] [--colour <palette>] [--by use|finish] [-o page.html]
                     The same as one page for a phone, without a server: the building
                     in 3D, a plan, areas and sun of each home, filters; prices only
                     if asked for; free, held or sold from homes.state beside the model.
  board <file|dir> [<name>] [--colour <palette>] [--by use|finish] [--pictures dir] [--sun] [--prices <book>] [-o file.pdf|file.svg|dir]
                     The sheets of the `board` lines, A3 or A1: pictures, plans,
                     sections and figures. A shot is street.jpg or .png of the
                     folder of pictures, or drawn if there is none.
  qto <file|dir> [--by type|level|element|use|layer|product|point|between] [--json]
  facade <file|dir> [--json]            outer walls by side and type: area, share of glass, cladding
                     Quantity takeoff (m, m2, m3, pcs), net of openings, after
                     wall joins; totals per kind and type by default.
                     --by use: area of every space usage, level by level;
                     --by layer: layers of walls and slabs beside the core, finishes.
                     --by product: pieces with a maker, code, price or model file.
                     --by point: water, waste, power, sockets, switches, lights, by use.
  schedule <file|dir> --prices <book> [--json] [-o plan.svg]
                     Weeks, bars and money by month from the `work` lines of the book
  cost <file|dir> --prices <book> [--json] [--csv out.csv] [--xlsx out.xlsx]
                     Budget from a price book (docs/PRICEBOOK.md): quantity,
                     unit price and amount per item, total, unpriced elements;
                     also as CSV and as XLSX (Budget and Takeoff sheets).
  carbon <file|dir> --prices <book> [--years 50 [--hours 8-18]] [--json]
                     Kilograms of CO2 of what is built, from the `carbon` of each item
                     of the book: by item, for a m2, and what has no value. --years: with what
                     heating, air and lamps give off, from the `energy` lines.
  test <file|dir> [--brief brief.req] [--final] [--also \"…\"] [--json]
                     Check the model against its brief (docs/BRIEF.md; default
                     <dir>/brief.req): failures located on the brief, a pass/fail
                     summary. While levels are still massing, requirements that
                     depend on them are listed as `later`. Exit code 1 on any
                     failure. --final: is the design finished? Also runs check and
                     clash; ends with `done: ...` (exit code 0) or `not done, left:
                     ...` (any failure, `later`, error or clash).
                     Warnings are named, but do not fail it. --also \"areas; heat
                     --rooms; show L01/door/*\": these reports of the same model
                     under the answer (also after check and edit --check);
                     a drawing too: \"draw --level L01 -o l01.png\".
  clash <file|dir> [--json]
                     Structural elements whose solids overlap (more than 1 mm),
                     beyond wall joins and normal bearing; a count per kind pair,
                     then the first 20 clashes located on the model. Exit code 1
                     on any clash.
  structure <file|dir> [--loads] [--json]
                     Load path: what columns, bearing walls, beam ends and slabs rest
                     on; pre-sizing by rules of thumb (`rule` lines change them).
                     Its warnings are also in `check`. Not a structural check. --json lists every element.
                     --loads: floor area and rough load of every column and bearing
                     wall, unfactored, from densities and `load` lines.
  services <file|dir> [--json]
                     Which shaft each room is on for what it `needs`, rooms that reach
                     none, wet rooms that do not lie over each other. No sizing. Its
                     warnings are also in `check`. --json lists every room.
  homes <file|dir> [--sun] [--prices <book>] [--json] [--csv out.csv]
                     Flats and houses: type, rooms as 2+1, net and gross area, balconies,
                     storeys, the sides they look to; the mix, and their share of the floor.
                     --sun: hours of sun in the living room on 21 December, 21 March and
                     21 June. --prices: a price for each from the `price home` lines.
  areas <file|dir> [--units] [--json] [--csv out.csv]
                     What is built, level by level: cellars, homes, rooms, stairs, lifts and shafts
                     to the outside of their walls, balconies and terraces; by use; what
                     counts for the floor ratio by `rule ratio not` lines. --units: homes and what
                     `unit` lines name: net, gross, balcony, stores, a part of what is common and of
                     the land (`shares 1000 by gross`).
  heat <file|dir> [--rooms | --cool | --pipes | --damp | --year | --areas [--csv <file>]] [--json]
       [--idf <file>] [--gbxml <file>] [--epanet <file>]
                     U-values of outer walls, roofs, floors, windows and doors with their
                     areas, the mean, what loses most. A first estimate, no certificate.
                     --rooms: what each needs on the coldest day; --cool: the same on a hot clear day, and when;
                     --pipes: from the boiler to the radiators, and the pump;
                     --damp: whether water gathers inside walls and roofs in winter and dries again;
                     --year: kWh that heating takes in a year, and the air ducts bring
                     ([--hours 8-18] a day). heat <weather>.epw: `site months`, `site sun`.
                     --areas: heated area, volume and the envelope by where it looks, as a certificate asks.
                     --idf: rooms and what lies between for EnergyPlus; --gbxml: the same for others.
                     --epanet: cold water as a network for EPANET, hot in a file beside it.
  circuits <file|dir> [--json]
                     Per home which lights, sockets and machines hang on which
                     circuit of its board, and metres of cable. Found, not written; no design.
  air <file|dir> [--json | --shaft [--write]]
                     Which rooms have a window to the open air, a shaft for air or a duct,
                     and which have none, for the uses a `rule room window|extract` names;
                     the ways of extract to a shaft for air, their sizes and what they
                     need under the slab. --shaft: places for a shaft for those
                     that have none; --write puts the best into the model.
  access <file|dir> [--json]
                     Which rooms one reaches from the street on wheels: over the plot,
                     through doors, by lifts and ramps; what ends the way to others.
  cars <file|dir> [--json]
                     Whether a car gets from the street to each parking bay: through
                     gates, down ramps, along aisles, with cars in the other bays.
  light <file|dir> [--lux <n> | --lamps] [--json]
                     How bright the lights of each room make a table in it on the
                     mean, by its size, height and colours; --lux: the lumens that
                     it lacks to be so bright, --lamps: the list of lamps by type.
                     What a room needs is not said.
  light <file|dir> --points [<room>] [--json]
                     How bright it is from place to place: the least, the mean, the
                     most and how even; of one room a map of numbers.
  light <file|dir> --day [<room>] [--json]
                     Daylight: what part of the light outside comes to a table under an
                     overcast sky, by room; of one room a map of percent.
  light <file|dir> --sun [<room>] [--on <month-day,…>] [--json]
                     Hours of sun of rooms, paving and pools on 21 December, March
                     and June or the days written; of one room also when.
  light <file|dir> --year [--hours 8-18] [--json]
                     What the lamps take in a year, used every day in these hours,
                     and how much of it daylight saves: a first estimate.
  light <file|dir> --choose <folder> [--room <room> --lux <n>]
        [--even <0..1>] [--glare <n>] [--write]
                     Which of the lamps whose files (IES, LDT) are in the folder would
                     do in that room, or in all rooms by the rules of the model
                     (`rule room light min 500 for office`), how many of each in even rows, with watts, lux
                     and how even; --write puts the one of the fewest watts in.
  light --file <lamp.ies|lamp.ldt> [-o <file.svg>]
                     What the file of a lamp holds: lumens, watts, beam and size;
                     -o draws its light by angle.
  people <file|dir> [--json]
                     Persons per level, waits for the lifts, how far they walk.
  fire <file|dir> [--minutes 60] [--all] [--json] [--fds <file> [--level L00] [--cell 200]]
                     Which rooms burn together: compartments with m2 and levels, and
                     what in them is open or says too few minutes (`fire EI 60` of
                     types; a border holds EI 30 or what `rule compartment` says);
                     --fds: walls, floors and doors as input for FDS (docs/FIRE.md)
  sound <file|dir> [--all] [--json] [--csv <file>]
                     How much quieter it is from room to room (DnT,w) through what
                     lies between and round it, by dB of types (`sound Rw 52`), areas
                     and volume, the worst first, with what lets most through; a
                     first estimate (docs/SOUND.md). Then steps from above (L'nT,w)
                     by `Lnw` and `dLw`, the loudest first. --all: within homes too
  ways <file|dir> [--rooms | --people | --jupedsim <folder>] [--json]
                     How far it is from the farthest point of each room to a stair or
                     outside, walked round walls; the longest of each level, --rooms:
                     of every room. A length, not a check of escape routes.
                     --people: persons of each level by the exit they take, what
                     its width carries (`rule exit`), and when one is lost;
                     --jupedsim: a file and a script for JuPedSim (docs/FIRE.md)
  rules [<pack>]     The limits of a country that `rules tr` in a model takes, with their articles.
  forms [<topic> …]  Statement forms of topics (services, furniture, interiors, site, rules, heat, homes, …), as a model.
  compare <file|dir> [<file|dir|file.ifc> ...] [--options a,b] [--swap W30=W30T] [--prices <book>]
          [--brief brief.req] [--json]
                     One column per variant: the model as it is, then its `option`
                     blocks (all, or those named), or the other models given, or
                     with --swap itself with one type for another (as often as one likes).
                     Levels, gross, net and facade area, concrete, cost, kg of CO2 (a
                     book with `carbon`), kWh of heating (`site months`), brief and clashes, with the difference from the first column.
  changes <old> <new> [--prices <book>] [--all] [--json]
                     What the new state of a model has that the old one had not:
                     levels, types, elements new, gone, moved, of another size or
                     name, quantities, cost by item. --all: every row.
  works <file|dir> [--prices <book>] [--all] [--json]
                     A model with a `works` line: what of the standing building comes
                     down, what is built, quantities and cost of each. `cost` prices
                     only the works then.
  show <file|dir> <id|glob> [--json]
                     Elements matching an id (`*` wildcards, e.g. L05/column/*):
                     kind, type, source file:line:col, its block, quantities.
  where <file|dir> <file:line>
                     Which elements one source line makes: count per level and
                     the first ids (see the effect of editing a template line).
  edit <file> [--line N] --old <text> --new <text> [[--line N] --old … --new …]
       [--check <file|dir> [--final] [--also \"…\"]]
                     Replace lines that still read <text>, by one or several; many
                     places in one call, all or none, counted as before the call.
                     A line that moved is found if it reads so only once. Then
                     run check, or test --final.
  furnish <file|dir> [<room> ...] [--for <n>] [--as living[,dining]] [--with shower,washer]
                     [--level L01] [--dressed]
                     [--anew]: in place of what furnishes the rooms named, with --write
          [--write]  A first layout for rooms, by name or usage (none: all that
                     have a set and no furniture), as `furnish` lines to change;
                     --write puts them into the model, then runs check. --for:
                     people, or desks of an office; several times in one call, each
                     after its room (open --for 14 cafe --for 8).
                     What does not fit is said.
                     --dressed: a panel, curtains, lamps, a plant and a picture too.
                     Sets: living, dining, kitchen, bedroom, child, study, bath,
                     wc, office, private, meeting, waiting, reception, cafe, hall,
                     landing, utility, store, dressing.
          [--pipes]  A bath or wc, furnished or not: of all layouts that pass the one
                     whose waste hangs least low, and if a ceiling can hide it below;
                     where none is enough also a place for a shaft of its own.
                     --write puts them in place of what stands there.
  mcp [--root <dir>]  Model Context Protocol server on stdio: the commands above as
                     agent tools, paths relative to the root (default: current
                     directory).
  shots <file|dir>   The cameras of `shot` lines: where each stands, what it looks at,
                     lens, size and sun, and what is in its picture (pool 12 %) and what is
                     not; and the paths through them.
                     A model without such a line is seen from the side of its entrance, from
                     above and in its largest furnished rooms (street, above, living …), here
                     and in preview and render; --write puts these lines into the model.
  shots <file|dir> [<name> …] -o <dir>
                     All there is to look at, as PNG in one call: each shot, the site plan,
                     each storey that is not as the one below, the four sides; or those named
                     (garden L00 site north).
  render <file|dir> --shot <name> [-o out.png] [--draft] [--bare] [--blender <path>]
                     Photorealistic picture of a shot by Blender, which runs as its
                     own process and must be installed; --draft is small and quick.
                     Rooms get books, cushions, a mirror, the plot a town around it:
                     --bare shows the model only. --services looks through the building
                     at its pipes and radiators, from a shot outside.
                     --finish fast|fine: also through your own Google Gemini, paid by you ($0.05 or
                     $0.13), refused when it changes the design; --from <png>: of a picture made before.
  render <file|dir> --plan L01 [--by finish|use] [--colour <palette>] [-o out.png|out.svg]
                     The coloured plan of draw --colour with the level itself in it:
                     cut, furnished, in daylight. As .svg names and lines stay sharp.
  render <file|dir> --path <name> [-o out.mp4] [--draft] [--frames 1..100] [--estimate]
                     Film along a `path`. It cuts where a wall is in the way. Pictures
                     stay in a folder beside it: run again to go on where it stopped.
  assets [fetch] [--blender <path>]
                     Textures and skies for render: their licence and
                     whether they are downloaded; fetch downloads the missing ones.
  stats <file|dir> [--json]
                     Element counts per kind and per level, source lines and
                     resolve time; with `site ground` what the building takes
                     of its plot. --json for scripts.

Every command that loads a model also takes
  --set <name>=<number>[,...]
                     Replace the value of a `let` parameter for this run.
  --option <name>    Apply an `option` block of the model for this run.
  --before           The state before the `works` line: draw, build, preview, qto of what stands.
  --style <name>     Take this style for this run: warm-minimal, japandi, stone-bronze,
                     light-nordic, office-calm, office-club.

Options:
  -h, --help       Print this help
  -V, --version    Print the version";

/// What a shell reports for a program stopped by a closed pipe (128 + SIGPIPE).
const PIPE_CLOSED: i32 = 141;

/// `-o` names a folder: `dir/`, or one that is there.
fn folder(out: &str) -> bool {
    out.ends_with('/') || std::path::Path::new(out).is_dir()
}

fn main() -> ExitCode {
    // `bimowl show … | head`: the reader has seen enough, end like any other program there
    let report = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |why| {
        let text = why.payload().downcast_ref::<String>();
        // Windows tells it by number, in the language of the system
        let closed = ["Broken pipe", "(os error 109)", "(os error 232)"];
        if text.is_some_and(|t| {
            t.starts_with("failed printing to std") && closed.iter().any(|c| t.contains(c))
        }) {
            std::process::exit(PIPE_CLOSED);
        }
        report(why);
    }));
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(why) = load::read_sets(&args) {
        eprintln!("bimowl: {why}\n  hint: bimowl check tower.bimowl --set bay=8100 --option slim");
        return ExitCode::from(2);
    }
    let text = |i: usize| i > 0 && ["--old", "--new"].contains(&args[i - 1].as_str());
    if (1..args.len()).any(|i| ["-h", "--help"].contains(&args[i].as_str()) && !text(i))
        && let Some(help) = help_of(&args[0])
    {
        println!("{help}");
        return ExitCode::SUCCESS;
    }
    if let Some(why) = options::unknown(&args) {
        eprintln!("{why}");
        return ExitCode::from(2);
    }
    let also = match also::asked(&args) {
        None => Vec::new(),
        Some(Ok(asks)) => asks,
        Some(Err(why)) => {
            eprintln!(
                "bimowl {}: {why}\n  hint: bimowl test . --final --also \"areas; heat --rooms; show L01/door/*\"",
                args[0]
            );
            return ExitCode::from(2);
        }
    };
    let code = run(&args);
    if !also.is_empty() {
        also::answer(&also);
    }
    code
}

/// One command, its options looked at before.
fn run(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        None | Some("-h" | "--help" | "help") => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some("-V" | "--version") => {
            // a package says what it was built from (scripts/package.sh)
            let from = option_env!("BIMOWL_COMMIT").and_then(|c| c.get(..9));
            let from = from.map_or(String::new(), |c| format!(" ({c})"));
            println!("bimowl {}{from}", bimowl_core::VERSION);
            ExitCode::SUCCESS
        }
        Some("check") => match positional(args) {
            Some(path) if args.iter().any(|a| a == "--recount") => recount(path),
            Some(path) => check(path, !args.iter().any(|a| a == "--no-lint")),
            None => {
                eprintln!("bimowl check: missing <file|dir>\n  hint: bimowl check tower.bimowl");
                ExitCode::from(2)
            }
        },
        Some("build") => match positional(args) {
            Some(path) => build(
                path,
                flag(args, "-o"),
                flag(args, "--glb"),
                flag(args, "--analytical"),
                flag(args, "--detail").unwrap_or("low"),
                args.iter().any(|a| a == "--no-ifc"),
                match ["--works", "--services", "--lux", "--day"]
                    .map(|w| args.iter().any(|a| a == w))
                {
                    [true, services, ..] => Some(View3::Works { services }),
                    [_, true, ..] => Some(View3::Services),
                    [_, _, true, _] => Some(View3::Lux),
                    [.., true] => Some(View3::Day),
                    _ => None,
                },
            ),
            None => {
                eprintln!(
                    "bimowl build: missing <file|dir>\n  hint: bimowl build tower.bimowl -o tower.ifc"
                );
                ExitCode::from(2)
            }
        },
        Some("preview") => match positional(args) {
            Some(path) => {
                let site = args.iter().any(|a| a == "--site");
                let shot = flag(args, "--shot");
                let level = flag(args, "--level");
                let week = match (flag(args, "--week"), flag(args, "--prices")) {
                    (None, _) => None,
                    (Some(w), Some(book)) if w.parse::<usize>().is_ok() => {
                        Some((w.parse().unwrap_or(0), book))
                    }
                    _ => {
                        eprintln!(
                            "bimowl preview: --week takes a number and --prices <book>\n  hint: bimowl preview tower.bimowl --week 20 --prices sample.prices"
                        );
                        return ExitCode::from(2);
                    }
                };
                let services = args.iter().any(|a| a == "--services");
                let seen = Seen {
                    level,
                    site,
                    shot,
                    services,
                };
                preview(path, flag(args, "-o"), &seen, week)
            }
            None => {
                eprintln!(
                    "bimowl preview: missing <file|dir>\n  hint: bimowl preview tower.bimowl --level L03"
                );
                ExitCode::from(2)
            }
        },
        Some("import") => match positional(args) {
            Some(path) => import(path, args.iter().any(|a| a == "--stats")),
            None => {
                eprintln!(
                    "bimowl import: missing <file.ifc>\n  hint: bimowl import other.ifc --stats"
                );
                ExitCode::from(2)
            }
        },
        Some("draw") => {
            let picture = match Format::png(args) {
                Ok(f) => f.unwrap_or(Format::Svg),
                Err(e) => {
                    println!("bimowl draw: {e}");
                    return ExitCode::from(2);
                }
            };
            let views = match (
                flag(args, "--level"),
                flag(args, "--section"),
                flag(args, "--elevation"),
                args.iter().any(|a| a == "--all"),
            ) {
                (Some(l), None, None, false) => {
                    let asks = |w: &str| args.iter().any(|a| a == w);
                    Some(match (asks("--services"), asks("--foundations")) {
                        _ if asks("--ceilings") => View::Ceilings(l.to_string()),
                        _ if asks("--lux") => View::Lux(l.to_string()),
                        _ if asks("--day") => View::Day(l.to_string()),
                        _ if asks("--fire") => View::Fire(l.to_string()),
                        _ if asks("--sound") => View::Sound(l.to_string()),
                        _ if asks("--ways") => View::Ways(l.to_string()),
                        _ if asks("--cars") => View::Cars(l.to_string()),
                        _ if asks("--access") => View::Access(l.to_string()),
                        _ if asks("--power") => View::Power(l.to_string()),
                        (true, _) if asks("--works") => View::WorksPipes(l.to_string()),
                        _ if asks("--works") => View::Works(l.to_string()),
                        (true, _) => View::Services(l.to_string()),
                        (_, true) => View::Foundations(l.to_string()),
                        _ => View::Plan(l.to_string()),
                    })
                }
                (None, Some(s), None, false) if args.iter().any(|a| a == "--works") => {
                    Some(View::WorksSection(s.to_string()))
                }
                (None, None, Some(e), false) if args.iter().any(|a| a == "--works") => {
                    Some(View::WorksElevation(e.to_string()))
                }
                (None, Some(s), None, false) => Some(View::Section(s.to_string())),
                (None, None, Some(e), false) if args.iter().any(|a| a == "--garden") => {
                    Some(View::Garden(e.to_string()))
                }
                (None, None, Some(e), false) => Some(View::Elevation(e.to_string())),
                (None, None, None, true) => Some(View::All),
                (None, None, None, false) if flag(args, "--room").is_some() => {
                    flag(args, "--room").map(|r| View::Room(r.to_string()))
                }
                (None, None, None, false) if args.iter().any(|a| a == "--site") => Some(View::Site),
                (None, None, None, false) if args.iter().any(|a| a == "--risers") => {
                    Some(View::Risers)
                }
                (None, None, None, false) if args.iter().any(|a| a == "--boards") => {
                    Some(View::Boards)
                }
                (None, None, None, false) if args.iter().any(|a| a == "--lists") => {
                    Some(View::Lists)
                }
                (None, None, None, false) if args.iter().any(|a| a == "--areas") => {
                    Some(View::Areas)
                }
                (None, None, None, false) if args.iter().any(|a| a == "--planting") => {
                    Some(View::Planting)
                }
                (None, None, None, false) if args.iter().any(|a| a == "--carbon") => {
                    Some(View::Carbon)
                }
                (None, None, None, false) if flag(args, "--detail").is_some() => {
                    flag(args, "--detail").map(|t| View::Detail(t.to_string()))
                }
                _ => None,
            };
            if args.iter().any(|a| a == "--colour" || a == "--home")
                && flag(args, "--since").is_some()
            {
                println!(
                    "bimowl draw: --since is for the drawings of the set\n  hint: without --colour and --home"
                );
                return ExitCode::from(2);
            }
            if args.iter().any(|a| a == "--home") {
                let Some(path) = positional(args) else {
                    eprintln!("bimowl draw: missing <file|dir>");
                    return ExitCode::from(2);
                };
                let flags = ["--home", "--colour", "--by", "-o"].map(|w| flag(args, w));
                return homes::drawn(path, flags, Pages::of(args));
            }
            let views = match (flag(args, "--colour"), views) {
                (None, v) if !args.iter().any(|a| a == "--colour") => v,
                (pal, v) => {
                    let level = match &v {
                        Some(View::Plan(l)) => Some(l.as_str()),
                        Some(View::All) => None,
                        _ => {
                            println!(
                                "bimowl draw: --colour is for plans\n  hint: bimowl draw examples/house --level L00 --colour warm"
                            );
                            return ExitCode::from(2);
                        }
                    };
                    let Some(path) = positional(args) else {
                        eprintln!("bimowl draw: missing <file|dir>");
                        return ExitCode::from(2);
                    };
                    return coloured(
                        path,
                        level,
                        pal,
                        flag(args, "--by"),
                        flag(args, "-o"),
                        Pages::of(args),
                    );
                }
            };
            let named = flag(args, "-o").and_then(Format::named);
            let other = args.iter().map(String::as_str).find_map(Format::of);
            let other = other.or(named);
            if args.iter().any(|a| a == "--tell") {
                let code = told(positional(args), views.as_ref());
                // with the name of a file or a format the sheet is written too
                let writes = flag(args, "-o").is_some() || other.is_some();
                let writes = writes || args.iter().any(|a| a == "--png" || a == "--pdf");
                if code != ExitCode::SUCCESS || !writes {
                    return code;
                }
            }
            match (positional(args), views) {
                (Some(path), Some(v)) => draw(
                    path,
                    v,
                    flag(args, "-o"),
                    other.unwrap_or(picture),
                    Pages::of(args),
                    Wishes {
                        converter: flag(args, "--converter"),
                        paper: flag(args, "--paper"),
                        cover: flag(args, "--cover"),
                        prices: flag(args, "--prices"),
                        since: flag(args, "--since"),
                    },
                ),
                _ => {
                    eprintln!(
                        "bimowl draw: needs <file|dir> and one of --level <L> [--services | --power | --ceilings | --lux | --day | --fire | --sound | --ways | --cars | --access | --foundations | --works], --section <S> [--works], --elevation <north|south|east|west> [--works], --room <L00/kitchen>, --site, --risers, --boards, --lists or --all\n  hint: bimowl draw examples/house --level L00 -o plan.svg"
                    );
                    ExitCode::from(2)
                }
            }
        }
        Some("qto") => match positional(args) {
            Some(path) => qto(
                path,
                flag(args, "--by").unwrap_or("type"),
                args.iter().any(|a| a == "--json"),
            ),
            None => {
                eprintln!(
                    "bimowl qto: missing <file|dir>\n  hint: bimowl qto tower.bimowl --by level"
                );
                ExitCode::from(2)
            }
        },
        Some("facade") => match positional(args) {
            Some(path) => facade(path, args.iter().any(|a| a == "--json")),
            None => {
                eprintln!(
                    "bimowl facade: missing <file|dir>\n  hint: bimowl facade examples/office"
                );
                ExitCode::from(2)
            }
        },
        Some("carbon") => match (positional(args), flag(args, "--prices")) {
            (Some(path), Some(book)) => carbon::carbon(
                path,
                book,
                (flag(args, "--years"), flag(args, "--hours")),
                args.iter().any(|a| a == "--json"),
            ),
            _ => {
                eprintln!(
                    "bimowl carbon: needs <file|dir> and --prices <book>\n  hint: bimowl carbon tower.bimowl --prices sample.prices"
                );
                ExitCode::from(2)
            }
        },
        Some("cost") => match (positional(args), flag(args, "--prices")) {
            (Some(path), Some(book)) => cost(
                path,
                book,
                args.iter().any(|a| a == "--json"),
                (flag(args, "--csv"), flag(args, "--xlsx")),
            ),
            _ => {
                eprintln!(
                    "bimowl cost: needs <file|dir> and --prices <book>\n  hint: bimowl cost tower.bimowl --prices sample.prices"
                );
                ExitCode::from(2)
            }
        },
        Some("schedule") => match (positional(args), flag(args, "--prices")) {
            (Some(path), Some(book)) => schedule(
                path,
                book,
                args.iter().any(|a| a == "--json"),
                flag(args, "-o"),
            ),
            _ => {
                eprintln!(
                    "bimowl schedule: needs <file|dir> and --prices <book> with `work` lines\n  hint: bimowl schedule tower.bimowl --prices sample.prices -o plan.svg"
                );
                ExitCode::from(2)
            }
        },
        Some("test") => match positional(args) {
            Some(path) => test(
                path,
                flag(args, "--brief"),
                args.iter().any(|a| a == "--json"),
                args.iter().any(|a| a == "--final"),
            ),
            None => {
                eprintln!("bimowl test: missing <file|dir>\n  hint: bimowl test examples/tower-30");
                ExitCode::from(2)
            }
        },
        Some("clash") => match positional(args) {
            Some(path) => clash(path, args.iter().any(|a| a == "--json")),
            None => {
                eprintln!(
                    "bimowl clash: missing <file|dir>\n  hint: bimowl clash examples/tower-30"
                );
                ExitCode::from(2)
            }
        },
        Some("compare") => {
            let models = positionals(args);
            if models.is_empty() {
                eprintln!(
                    "bimowl compare: missing <file|dir>\n  hint: bimowl compare examples/tower-30 --options wide-bay,short"
                );
                return ExitCode::from(2);
            }
            compare::run(
                &models,
                (flag(args, "--options"), &flags(args, "--swap")),
                flag(args, "--prices"),
                flag(args, "--brief"),
                args.iter().any(|a| a == "--json"),
            )
        }
        Some("changes") => match positionals(args)[..] {
            [old, new] => changes::run(
                old,
                new,
                flag(args, "--prices"),
                args.iter().any(|a| a == "--all"),
                args.iter().any(|a| a == "--json"),
            ),
            _ => {
                eprintln!(
                    "bimowl changes: needs <old> and <new>, two files or directories\n  hint: git worktree add ../issue-1 <tag> brings an old state back beside this one"
                );
                ExitCode::from(2)
            }
        },
        Some("works") => match positional(args) {
            Some(path) => works::run(
                path,
                flag(args, "--prices"),
                args.iter().any(|a| a == "--all"),
                args.iter().any(|a| a == "--json"),
            ),
            None => {
                eprintln!("bimowl works: missing <file|dir>");
                ExitCode::from(2)
            }
        },
        Some("show") => match (positional(args), positionals(args).get(1).copied()) {
            (Some(path), Some(pat)) if pat != path => {
                show(path, pat, args.iter().any(|a| a == "--json"))
            }
            _ => {
                eprintln!(
                    "bimowl show: needs <file|dir> and <id|glob>\n  hint: bimowl show examples/tower-30 'L05/column/B-*'"
                );
                ExitCode::from(2)
            }
        },
        Some("where") => match (args.get(1), args.get(2)) {
            (Some(path), Some(at)) => where_line(path, at),
            _ => {
                eprintln!(
                    "bimowl where: needs <file|dir> and <file:line>\n  hint: bimowl where examples/tower-30 main.bimowl:29"
                );
                ExitCode::from(2)
            }
        },
        Some("furnish") => match positionals(args).split_first() {
            Some((path, rooms)) => furnish::run(&furnish::Ask {
                path,
                rooms,
                sets: flag(args, "--as"),
                counts: &furnish_for(args),
                with: flag(args, "--with"),
                level: flag(args, "--level"),
                dressed: args.iter().any(|a| a == "--dressed"),
                write: args.iter().any(|a| a == "--write"),
                pipes: args.iter().any(|a| a == "--pipes"),
                anew: args.iter().any(|a| a == "--anew"),
            }),
            None => {
                eprintln!(
                    "bimowl furnish: missing <file|dir>\n  hint: bimowl furnish house.bimowl living --for 4"
                );
                ExitCode::from(2)
            }
        },
        Some("edit") => match (args.get(1), swaps(args)) {
            (Some(file), Some(swaps)) if !file.starts_with('-') => {
                let last = args.iter().any(|a| a == "--final");
                edit(file, &swaps, flag(args, "--check"), last)
            }
            _ => {
                eprintln!(
                    "bimowl edit: needs <file> --line N --old <text> --new <text>, as often as there are places\n  hint: bimowl edit main.bimowl --line 29 --old '  column C60 at */*' --new '  column C70 at */*' --check ."
                );
                ExitCode::from(2)
            }
        },
        Some("mcp") => mcp(flag(args, "--root").unwrap_or(".")),
        Some("render") => match positional(args) {
            Some(path) => render(path, args),
            None => {
                eprintln!(
                    "bimowl render: missing <file|dir>\n  hint: bimowl render examples/house --shot garden --draft"
                );
                ExitCode::from(2)
            }
        },
        Some("assets") => assets(args),
        Some("structure") => match positional(args) {
            Some(path) => {
                let has = |s: &str| args.iter().any(|a| a == s);
                match has("--loads") {
                    true => loads(path, has("--json")),
                    false => structure(path, has("--json")),
                }
            }
            None => {
                eprintln!(
                    "bimowl structure: missing <file|dir>\n  hint: bimowl structure examples/tower-30"
                );
                ExitCode::from(2)
            }
        },
        Some("rules") => rules(args.iter().skip(1).find(|a| !a.starts_with('-'))),
        Some("forms") => forms(&positionals(args)),
        Some("services") => match positional(args) {
            Some(path) => services(path, args.iter().any(|a| a == "--json")),
            None => {
                eprintln!(
                    "bimowl services: missing <file|dir>\n  hint: bimowl services examples/residential-6"
                );
                ExitCode::from(2)
            }
        },
        Some("board") => match positional(args) {
            Some(path) => {
                let flags = ["--colour", "--by", "--pictures", "-o"].map(|w| flag(args, w));
                let sun = args.iter().any(|a| a == "--sun");
                let more = (sun, flag(args, "--prices"));
                board::run(path, second(args), flags, more)
            }
            None => {
                eprintln!(
                    "bimowl board: missing <file|dir>\n  hint: bimowl board examples/bend sales -o sales.pdf"
                );
                ExitCode::from(2)
            }
        },
        Some("catalogue") => match positional(args) {
            Some(path) => {
                let flags = ["--colour", "--by", "--cover", "-o"].map(|w| flag(args, w));
                if args.iter().any(|a| a == "--web") {
                    let more = ["--prices", "--state"].map(|w| flag(args, w));
                    return homes::web(path, flags, more);
                }
                let sun = args.iter().any(|a| a == "--sun");
                homes::catalogue(path, flags, (sun, flag(args, "--prices")))
            }
            None => {
                eprintln!(
                    "bimowl catalogue: missing <file|dir>\n  hint: bimowl catalogue examples/residential-6 -o flats.pdf"
                );
                ExitCode::from(2)
            }
        },
        Some("areas") => match positional(args) {
            Some(path) => {
                let json = args.iter().any(|a| a == "--json");
                let units = args.iter().any(|a| a == "--units");
                built::run(path, (json, units), flag(args, "--csv"))
            }
            None => {
                eprintln!(
                    "bimowl areas: missing <file|dir>\n  hint: bimowl areas examples/residential-6"
                );
                ExitCode::from(2)
            }
        },
        Some("homes") => match positional(args) {
            Some(path) => {
                let json = args.iter().any(|a| a == "--json");
                let flags = homes::Flags {
                    json,
                    csv: flag(args, "--csv"),
                    sun: args.iter().any(|a| a == "--sun"),
                    prices: flag(args, "--prices"),
                };
                homes::run(path, flags)
            }
            None => {
                eprintln!(
                    "bimowl homes: missing <file|dir>\n  hint: bimowl homes examples/residential-6"
                );
                ExitCode::from(2)
            }
        },
        Some("people") => match positional(args) {
            Some(path) => people(path, args.iter().any(|a| a == "--json")),
            None => {
                eprintln!(
                    "bimowl people: missing <file|dir>\n  hint: bimowl people examples/tower-30"
                );
                ExitCode::from(2)
            }
        },
        Some("heat") => match positional(args) {
            Some(path) => {
                let has = |f: &str| args.iter().any(|a| a == f);
                match has("--pipes") {
                    _ if flag(args, "--epanet").is_some() => {
                        heat::epanet(path, flag(args, "--epanet").unwrap_or_default())
                    }
                    true => heat::pipes(path, has("--json")),
                    false if path.ends_with(".epw") => year::weather(path),
                    false if flag(args, "--idf").or(flag(args, "--gbxml")).is_some() => {
                        year::files(path, flag(args, "--idf"), flag(args, "--gbxml"))
                    }
                    false if has("--year") => year::run(path, flag(args, "--hours"), has("--json")),
                    false if has("--areas") => areas::run(path, has("--json"), flag(args, "--csv")),
                    false if has("--cool") => cool::run(path, has("--json")),
                    false if has("--damp") => heat::damp(path, has("--json")),
                    false => heat::run(path, has("--rooms"), has("--json")),
                }
            }
            None => {
                eprintln!("bimowl heat: missing <file|dir>\n  hint: bimowl heat examples/villa");
                ExitCode::from(2)
            }
        },
        Some("light") => match positional(args) {
            None if args.iter().any(|a| a == "--file") => match flag(args, "--file") {
                Some(path) => light::file(path, flag(args, "-o")),
                None => {
                    eprintln!(
                        "bimowl light: --file takes the file of a lamp\n  hint: --file lamps/spot.ies"
                    );
                    ExitCode::from(2)
                }
            },
            Some(path) if args.iter().any(|a| a == "--choose") => {
                let number = |w: &str| flag(args, w).map(str::parse::<f64>);
                let has = |w: &str| args.iter().any(|a| a == w);
                let room = match (flag(args, "--room"), number("--lux")) {
                    (Some(room), Some(Ok(lux))) if (1.0..=10_000.0).contains(&lux) => {
                        Some(Some((room, lux)))
                    }
                    (None, None) if !has("--room") && !has("--lux") => Some(None),
                    _ => None,
                };
                let wish = flag(args, "--choose").zip(room);
                let limit = |w: &str, most: f64| match number(w) {
                    None => Ok(None),
                    Some(Ok(v)) if (0.0..=most).contains(&v) => Ok(Some(v)),
                    Some(_) => Err(()),
                };
                match (wish, limit("--even", 0.99), limit("--glare", 40.0)) {
                    (Some((folder, room)), Ok(even), Ok(glare)) => choose::run(&choose::Wish {
                        path,
                        folder,
                        room,
                        even,
                        glare,
                        write: args.iter().any(|a| a == "--write"),
                    }),
                    _ => {
                        eprintln!(
                            "bimowl light: --choose takes a folder; --room and --lux go together, without them all rooms are lit by the rules of the model\n  hint: bimowl light house --choose lamps --room office --lux 500 --even 0.6 --glare 20"
                        );
                        ExitCode::from(2)
                    }
                }
            }
            Some(path) if args.iter().any(|a| a == "--year") => day::year(
                path,
                flag(args, "--hours"),
                args.iter().any(|a| a == "--json"),
            ),
            Some(path) if args.iter().any(|a| a == "--sun") => day::sun(
                path,
                flag(args, "--sun").filter(|r| !r.starts_with('-') && *r != path),
                flag(args, "--on"),
                args.iter().any(|a| a == "--json"),
            ),
            Some(path) if args.iter().any(|a| a == "--day") => day::run(
                path,
                flag(args, "--day").filter(|r| !r.starts_with('-') && *r != path),
                args.iter().any(|a| a == "--json"),
            ),
            Some(path) if args.iter().any(|a| a == "--points") => light::points(
                path,
                flag(args, "--points").filter(|r| !r.starts_with('-')),
                args.iter().any(|a| a == "--json"),
            ),
            Some(path) => light::run(
                path,
                flag(args, "--lux"),
                args.iter().any(|a| a == "--lamps"),
                args.iter().any(|a| a == "--json"),
            ),
            None => {
                eprintln!("bimowl light: missing <file|dir>\n  hint: bimowl light examples/villa");
                ExitCode::from(2)
            }
        },
        Some("air") => match positional(args) {
            Some(path) if args.iter().any(|a| a == "--shaft") => {
                air::shaft(path, args.iter().any(|a| a == "--write"))
            }
            Some(path) => air::run(path, args.iter().any(|a| a == "--json")),
            None => {
                eprintln!("bimowl air: missing <file|dir>\n  hint: bimowl air examples/villa");
                ExitCode::from(2)
            }
        },
        Some("access") => match positional(args) {
            Some(path) => access::run(path, args.iter().any(|a| a == "--json")),
            None => {
                eprintln!(
                    "bimowl access: missing <file|dir>\n  hint: bimowl access examples/podium-tower"
                );
                ExitCode::from(2)
            }
        },
        Some("cars") => match positional(args) {
            Some(path) => cars::run(path, args.iter().any(|a| a == "--json")),
            None => {
                eprintln!(
                    "bimowl cars: missing <file|dir>\n  hint: bimowl cars examples/podium-tower"
                );
                ExitCode::from(2)
            }
        },
        Some("circuits") => match positional(args) {
            Some(path) => circuits::run(path, args.iter().any(|a| a == "--json")),
            None => {
                eprintln!(
                    "bimowl circuits: missing <file|dir>\n  hint: bimowl circuits examples/villa"
                );
                ExitCode::from(2)
            }
        },
        Some("fire") => match positional(args) {
            Some(path) => {
                let has = |w: &str| args.iter().any(|a| a == w);
                if let Some(to) = flag(args, "--fds") {
                    let (level, cell) = (flag(args, "--level"), flag(args, "--cell"));
                    return fire::hand_over(path, to, level, cell);
                }
                fire::run(path, flag(args, "--minutes"), has("--all"), has("--json"))
            }
            None => {
                eprintln!("bimowl fire: missing <file|dir>\n  hint: bimowl fire examples/office");
                ExitCode::from(2)
            }
        },
        Some("sound") => match positional(args) {
            Some(path) => {
                let has = |w: &str| args.iter().any(|a| a == w);
                sound::run(path, has("--all"), has("--json"), flag(args, "--csv"))
            }
            None => {
                eprintln!(
                    "bimowl sound: missing <file|dir>\n  hint: bimowl sound examples/residential-6"
                );
                ExitCode::from(2)
            }
        },
        Some("ways") => match positional(args) {
            Some(path) => {
                let has = |w: &str| args.iter().any(|a| a == w);
                if let Some(to) = flag(args, "--jupedsim") {
                    return exits::hand_over(path, to);
                }
                if has("--people") {
                    return exits::run(path, has("--json"));
                }
                ways(path, has("--rooms"), has("--json"))
            }
            None => {
                eprintln!("bimowl ways: missing <file|dir>\n  hint: bimowl ways examples/tower-30");
                ExitCode::from(2)
            }
        },
        Some("shots") => match positional(args) {
            Some(path) => match flag(args, "-o") {
                Some(dir) => looks(path, &positionals(args)[1..], dir),
                None if args.iter().any(|a| a == "--write") => shots_kept(path),
                None => shots(path),
            },
            None => {
                eprintln!("bimowl shots: missing <file|dir>\n  hint: bimowl shots examples/house");
                ExitCode::from(2)
            }
        },
        Some("stats") => {
            let json = args.iter().any(|a| a == "--json");
            match positional(args) {
                Some(path) => stats(path, json),
                None => {
                    eprintln!(
                        "bimowl stats: missing <file|dir>\n  hint: bimowl stats tower.bimowl"
                    );
                    ExitCode::from(2)
                }
            }
        }
        Some(other) => {
            eprintln!("bimowl: unknown command \"{other}\"\n  hint: run `bimowl --help`");
            ExitCode::from(2)
        }
    }
}

/// What went with its room and no other room has again: one of its type at the same place.
fn not_again(p: &bimowl_core::model::Project, loaded: &load::Model) -> Vec<String> {
    use bimowl_core::model::Works;
    use bimowl_geom::furniture::frames;
    let Some(Works::Before(b)) = p.works.as_deref().filter(|_| !loaded.along.is_empty()) else {
        return loaded.along.clone();
    };
    let old = frames(b, &bimowl_geom::build(b).items);
    let new = frames(p, &bimowl_geom::build(p).items);
    let gone = |id: &&String| {
        let whole = id.replacen('/', "/piece/", 1);
        let was = old
            .iter()
            .find(|x| b.elements[x.0].id().to_string() == whole);
        let Some((i, Ok(at))) = was else { return true };
        let was = &b.elements[*i];
        !new.iter().any(|(k, to)| {
            let e = &p.elements[*k];
            let near = to.as_ref().is_ok_and(|to| {
                (to.back.x - at.back.x).abs() + (to.back.y - at.back.y).abs() < 30.0
            });
            near && e.level == was.level && e.type_name() == was.type_name()
        })
    };
    loaded.along.iter().filter(gone).cloned().collect()
}

fn check(path: &str, lint: bool) -> ExitCode {
    use bimowl_core::resolve;
    let mut loaded = load::model(path);
    let mut diags = std::mem::take(&mut loaded.diags);
    let project = loaded.project.take();
    let mut shown = Vec::new();
    if lint && let Some(p) = &project {
        let g = loaded.geometry(p);
        shown.extend(over::seen(p, &bimowl_ceilings::over(p, &g)));
        shown.extend(bimowl_fire::note(p));
        shown.extend(bimowl_sound::note(p));
        shown.extend(bimowl_areas::sums::note(p, &g));
        shown.extend(bimowl_sound::nowhere(p, &g));
        shown.extend(bimowl_lint::bare_stacks(p));
        shown.extend(too_warm(p, &g));
        shown.extend(unheated(p, &g));
        diags.extend(lints(p, &g, &loaded.origins));
        diags.sort_by(|a, b| (&a.file, a.line, a.col).cmp(&(&b.file, b.line, b.col)));
    }
    for d in &diags {
        println!("{d}");
    }
    println!("{}", resolve::summary(project.as_ref(), &diags));
    for l in shown {
        println!("{l}");
    }
    // in a building that stands a radiator gone with its room is work, and a room without heat
    if let Some(p) = &project
        && p.works.is_some()
        && let along = not_again(p, &loaded)
        && !along.is_empty()
    {
        let n = along.len();
        let more = if n > 6 { ", …" } else { "" };
        let first = &along[..n.min(6)];
        println!(
            "note: gone with the rooms removed: {}{more}; a new room there needs its own, and what is written again in its place stands in `works` as it stood",
            first.join(", ")
        );
    }
    let mut broken = false;
    if project.is_some()
        && let Some((ok, lines)) = options_ok(path, &loaded.options, &diags)
    {
        lines.iter().for_each(|l| println!("{l}"));
        broken = !ok;
    }
    if let Some(p) = &project
        && p.stage() != Stage::Detail
    {
        println!(
            "stage: {}, open: {}; next: {}",
            p.stage().name(),
            p.level_ranges(&p.open_levels()),
            p.stage().next()
        );
    }
    if project.is_some() && !broken {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

/// Where an `at` puts something else than before 0.1.0, and what to write to keep the place.
fn recount(path: &str) -> ExitCode {
    let loaded = load::model(path);
    for ((file, line, col), what) in &loaded.recount {
        println!("{file}:{line}:{col} {what}");
    }
    let n = bimowl_core::resolve::count(loaded.recount.len(), "line");
    println!("{n} to look at: `at` counts from the axis `between` names first");
    match loaded.project {
        Some(_) => ExitCode::SUCCESS,
        None => ExitCode::from(1),
    }
}

/// A line for radiators that give much more than their rooms need; no warning, they are only dear.
fn too_warm(p: &bimowl_core::model::Project, g: &bimowl_geom::Geometry) -> Option<String> {
    let at = p.site.cold?;
    let mut types = p.elements.iter().filter_map(|e| e.type_name());
    if !types.any(|t| p.types.heats(t).is_some()) {
        return None;
    }
    let h = bimowl_heat::need(p, g, &bimowl_heat::envelope(p, g), at, |_| 0.0);
    let own = h.rooms.iter().filter_map(|n| Some((n.has?, n.watts())));
    let (has, needs) = own.fold((0.0, 0.0), |a, x| (a.0 + x.0, a.1 + x.1));
    (has > 2.0 * needs && has - needs > 1000.0).then(|| {
        format!(
            "note: radiators give {:.1} times what their rooms need ({:.1} kW for {:.1}), right only if the water is cooler than their `watts` are for; `heat --rooms` says which would do",
            has / needs.max(1.0),
            has / 1000.0,
            needs / 1000.0
        )
    })
}

/// A line that names rooms without a radiator in a house that has some; no warning, one may want a hall cool.
fn unheated(p: &bimowl_core::model::Project, g: &bimowl_geom::Geometry) -> Option<String> {
    let at = p.site.cold?;
    let mut types = p.elements.iter().filter_map(|e| e.type_name());
    if !types.any(|t| p.types.heats(t).is_some()) {
        return None;
    }
    let h = bimowl_heat::need(p, g, &bimowl_heat::envelope(p, g), at, |_| 0.0);
    let none = h
        .rooms
        .iter()
        .filter(|n| n.has.is_none() && n.floor.is_none() && n.watts() > 100.0);
    let mut none: Vec<_> = none.map(|n| (n.room, n.watts())).collect();
    none.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let first = none.iter().take(4);
    let first = first.map(|(i, w)| format!("{} ({w:.0} W)", p.elements[*i].id()));
    let first: Vec<String> = first.collect();
    let more = match none.len() {
        0 => return None,
        n if n > 4 => format!(" and {} more", n - 4),
        _ => String::new(),
    };
    Some(format!("note: no radiator in {}{more}", first.join(", ")))
}

/// Levels with parking bays.
fn parked(p: &bimowl_core::model::Project, g: &bimowl_geom::Geometry) -> Vec<String> {
    let bays = |l: &str| {
        (p.numbered_on(l)).any(|(i, e)| {
            e.kind() == bimowl_core::model::Kind::Parking && !g.items[i].solids.is_empty()
        })
    };
    let all = p.levels.iter().map(|l| l.name.clone());
    all.filter(|l| bays(l)).collect()
}

/// The levels with rooms, where a model asks for ways on wheels.
fn wheeled(p: &bimowl_core::model::Project) -> Vec<String> {
    if bimowl_access::asked(p).is_none() {
        return Vec::new();
    }
    let room = |l: &str| {
        let mut all = p.numbered_on(l);
        all.any(|(_, e)| e.kind() == bimowl_core::model::Kind::Space)
    };
    let all = p.levels.iter().map(|l| l.name.clone());
    all.filter(|l| room(l)).collect()
}

/// What `check` finds in the geometry of a model that resolves.
fn lints(
    p: &bimowl_core::model::Project,
    g: &bimowl_geom::Geometry,
    origins: &[(String, u32, u32)],
) -> Vec<Diagnostic> {
    let mut v = bimowl_lint::lint(p, g, origins);
    v.extend(bimowl_structure::warnings(p, g, origins));
    v.extend(bimowl_services::warnings(p, g, origins));
    v.extend(bimowl_product::warnings(p));
    v.extend(bimowl_points::warnings(p, g));
    v.extend(bimowl_light::warnings(
        p,
        || bimowl_lux::rooms(p, g),
        origins,
    ));
    v.extend(bimowl_lux::warnings(p, g, origins));
    v.extend(bimowl_day::warnings(p, g, origins));
    v.extend(bimowl_day::sun::warnings(p, g, origins));
    v.extend(bimowl_fire::warnings(p, g, origins));
    v.extend(bimowl_sound::warnings(p, g, origins));
    v.extend(bimowl_sound::beside(p, g, origins));
    v.extend(bimowl_sound::judged(p, g, origins));
    v.extend(bimowl_lint::flow::warnings(p, g, origins));
    v.extend(bimowl_heat::warnings(p, g, origins));
    v.extend(bimowl_plant::warnings(p, g, origins));
    let rooms = bimowl_services::rooms(p, g);
    if let Some(f) = bimowl_services::fresh(p, g, &rooms, &bimowl_services::takes(p, g)) {
        v.extend(bimowl_services::fresh_warnings(p, &f, origins));
    }
    v.extend(bimowl_areas::sums::warnings(p, g, origins));
    v.extend(bimowl_power::warnings(p, g, origins));
    v.extend(bimowl_air::warnings(p, &bimowl_air::rooms(p, g), origins));
    v.extend(bimowl_air::untold(p, &bimowl_air::ways(p, g), origins));
    v.extend(bimowl_cars::warnings(p, g, origins));
    v.extend(bimowl_access::warnings(p, g, origins));
    let over = bimowl_ceilings::over(p, g);
    v.extend(bimowl_ceilings::warnings(p, g, &over, origins));
    let drops = bimowl_ceilings::drops(&over);
    v.extend(bimowl_pipes::warnings(p, g, origins, &drops));
    // whether the runs fit is asked here; `clash` tells about everything else
    if p.elements.iter().any(|e| e.kind().is_run()) {
        let run = |i: usize| p.elements[i].kind().is_run();
        let found = bimowl_lint::clashes(p, g);
        let of_run = |c: &bimowl_lint::Clash| run(c.a) || run(c.b);
        let found: Vec<_> = found.into_iter().filter(of_run).collect();
        v.extend(clash_warnings(p, g, origins, &found));
    }
    v
}

/// Resolves the model with each of its options: whether all do, and what is wrong only there.
/// `None` without options, or when one is chosen.
fn options_ok(path: &str, options: &[String], known: &[Diagnostic]) -> Option<(bool, Vec<String>)> {
    let given = load::given();
    if options.is_empty() || given.option.is_some() {
        return None;
    }
    let (mut state, mut lines) = (Vec::new(), Vec::new());
    let mut ok = true;
    for o in options {
        let mut v = given.clone();
        v.option = Some(o.clone());
        let m = load::variant(path, &v);
        let new = m.diags.iter().filter(|d| !known.contains(d));
        lines.extend(new.map(|d| d.to_string()));
        ok &= m.project.is_some();
        state.push(match m.project {
            Some(_) => o.clone(),
            None => format!("{o} (errors)"),
        });
    }
    lines.push(format!("options: {}", state.join(", ")));
    Some((ok, lines))
}

/// How ground falls, and its height along the outer axes on both sides; nothing for level ground.
fn falling(p: &bimowl_core::model::Project) -> String {
    let fall = p.site.ground.as_ref().and_then(|g| g.falls);
    let (Some(f), Some((at, k))) = (fall, p.lie()) else {
        return String::new();
    };
    let ends = |v: &[bimowl_core::model::Axis]| {
        v.iter().fold((f64::MAX, f64::MIN), |e, a| {
            (e.0.min(a.position), e.1.max(a.position))
        })
    };
    let (x, y) = (ends(&p.grid.x), ends(&p.grid.y));
    let deep = if k.x == 0.0 { y.1 - y.0 } else { x.1 - x.0 };
    let high = p.earth(at);
    let low = high - deep * (k.x.abs() + k.y.abs());
    format!(
        " falling {} mm {} ({:+.2} to {:+.2} m at the building)",
        f.by,
        f.to.name(),
        high / 1000.0,
        low / 1000.0
    )
}

fn ways_json(t: &bimowl_geom::terraces::Terrace) -> String {
    use bimowl_qto::fmt3;
    let one = |w: &bimowl_geom::terraces::Down| {
        let own = match w.kind {
            Descent::Drive | Descent::Ramp => format!("\"slope\":{}", fmt3(w.slope)),
            Descent::Steps => format!(
                "\"risers\":{},\"riser\":{},\"going\":{}",
                w.risers,
                fmt3(w.riser),
                fmt3(w.going)
            ),
        };
        format!(
            "{{\"kind\":\"{}\",\"side\":\"{}\",\"width\":{},\"length\":{},{own}}}",
            w.kind.name(),
            w.side.name(),
            fmt3(w.width),
            fmt3(w.length)
        )
    };
    match t.ways.is_empty() {
        true => String::new(),
        false => {
            let all: Vec<String> = t.ways.iter().map(one).collect();
            format!(",\"ways\":[{}]", all.join(","))
        }
    }
}

/// Steps or a slope from a terrace.
fn way(w: &bimowl_geom::terraces::Down) -> String {
    let (side, wide, long) = (w.side.name(), w.width, w.length);
    match w.kind {
        Descent::Drive | Descent::Ramp => format!(
            "{} {side} {wide:.1} m wide, {long:.1} m long, {:.1} %; ",
            w.kind.name(),
            w.slope
        ),
        Descent::Steps => format!(
            "steps {side} {wide:.1} m wide, {} x {:.0}/{:.0} mm; ",
            w.risers, w.riser, w.going
        ),
    }
}

/// The lamps of the garden, with the power they take: `8 lights outside, 62 W: 3 at paving, 1 at doors`.
fn lit(p: &bimowl_core::model::Project, g: &bimowl_geom::Geometry) -> Option<String> {
    let all = bimowl_geom::garden::lamps(p, &g.items);
    let watts: f64 = all.iter().map(|l| l.watts).sum();
    let at = bimowl_core::model::Outdoors::ALL.iter().filter_map(|k| {
        let n = all.iter().filter(|l| l.kind == *k).count();
        (n > 0).then(|| format!("{n} at {}", k.name()))
    });
    let at = at.collect::<Vec<_>>().join(", ");
    let n = bimowl_core::resolve::count(all.len(), "light");
    (!all.is_empty()).then(|| format!("{n} outside, {watts:.0} W: {at}"))
}

/// What a terrace needs: its walls and the earth it moves.
fn terrace(t: &bimowl_geom::terraces::Terrace) -> String {
    let sides: Vec<&str> = t.sides.iter().map(|s| s.name()).collect();
    let walls = match sides.is_empty() {
        true => String::new(),
        false => format!(
            "walls {} {:.1} m, {:.1} m3, up to {:.0} mm of earth; ",
            sides.join(", "),
            t.length,
            t.volume,
            t.high
        ),
    };
    let guard = match t.guard > 0.0 {
        true => format!("guard {:.1} m; ", t.guard),
        false => String::new(),
    };
    let ways: Vec<String> = t.ways.iter().map(way).collect();
    format!(
        "terrace {}: {walls}{guard}{}earth {:.1} m3 dug, {:.1} m3 filled",
        t.number,
        ways.concat(),
        t.cut,
        t.fill
    )
}

fn stats(path: &str, json: bool) -> ExitCode {
    use bimowl_core::model::Kind;
    use bimowl_core::resolve::{count, thousands};
    let start = std::time::Instant::now();
    let mut loaded = load::model(path);
    let ms = start.elapsed().as_secs_f64() * 1000.0;
    let Some(p) = loaded.project.take() else {
        return loaded.fail();
    };
    let lines: usize = loaded.files.iter().map(|f| f.1).sum();
    let kinds = p.count_by_kind();
    let per_level: Vec<(String, Vec<usize>)> = p
        .levels
        .iter()
        .map(|l| {
            let mut v = vec![0; Kind::ALL.len()];
            for e in p.elements_on(&l.name) {
                v[Kind::ALL.iter().position(|k| *k == e.kind()).unwrap_or(0)] += 1;
            }
            (l.name.clone(), v)
        })
        .collect();
    if json {
        let kv = |items: Vec<(String, usize)>| {
            items
                .iter()
                .map(|(k, v)| format!("\"{k}\":{v}"))
                .collect::<Vec<_>>()
                .join(",")
        };
        let k = kv(kinds
            .iter()
            .map(|(k, n)| (k.as_str().to_string(), *n))
            .collect());
        let l = kv(per_level
            .iter()
            .map(|(n, v)| (n.clone(), v.iter().sum()))
            .collect());
        // net geometric volume per kind (prisms minus voids), m³: a check value, not a quantity take-off
        let mut vol = std::collections::BTreeMap::new();
        for it in loaded.geometry(&p).items {
            *vol.entry(it.kind.as_str()).or_insert(0.0) += it.net_volume() / 1e9;
        }
        let v = vol
            .iter()
            .map(|(k, m3)| format!("\"{k}\":{m3:.3}"))
            .collect::<Vec<_>>()
            .join(",");
        println!(
            "{{\"building\":\"{}\",\"levels\":{},\"elements\":{},\"files\":{},\"source_lines\":{lines},\"resolve_ms\":{ms:.1},\"kinds\":{{{k}}},\"per_level\":{{{l}}},\"volume_m3\":{{{v}}}}}",
            p.name.replace('"', "'"),
            p.levels.len(),
            p.elements.len(),
            loaded.files.len(),
        );
        return ExitCode::SUCCESS;
    }
    println!(
        "{}: {}, {}, {} in {}, resolved in {ms:.0} ms",
        p.name,
        count(p.levels.len(), "level"),
        count(p.elements.len(), "element"),
        count(lines, "source line"),
        count(loaded.files.len(), "file"),
    );
    let lies = |e: &&bimowl_core::model::Element| match &e.data {
        bimowl_core::model::ElementData::Window(w) => w.lies.is_some(),
        _ => false,
    };
    let skylights = match p.elements.iter().filter(lies).count() {
        0 => String::new(),
        n => format!("  ({})", count(n, "skylight")),
    };
    for (k, n) in &kinds {
        let of = if *k == Kind::Window { &skylights } else { "" };
        println!("  {:<12} {:>7}{of}", k.as_str(), thousands(*n));
    }
    for s in &p.shafts {
        let ends = [s.levels.first(), s.levels.last()].map(|l| l.map_or("", String::as_str));
        let what = match s.media.is_empty() {
            true => String::new(),
            false => format!(" for {}", s.media.join(", ")),
        };
        println!("  shaft {} {}..{}{what}", s.name, ends[0], ends[1]);
    }
    if let Some((a, b)) = p.plot() {
        // only where there are any
        let laid = |n: usize, what: &str| match n {
            0 => String::new(),
            _ => format!(", {}", count(n, what)),
        };
        let patches = |pool: bool| {
            p.site
                .patches
                .iter()
                .filter(|x| x.rim.is_some() == pool && !x.path)
                .count()
        };
        let garden: String = bimowl_core::model::EdgingKind::ALL
            .iter()
            .map(|k| {
                let all = p.site.edgings.iter().filter(|x| x.kind == *k);
                laid(all.count(), k.name())
            })
            .collect();
        println!(
            "  site: ground {} m2{}, {}, {}, {}{}{}{}{garden}",
            thousands(((b.x - a.x) * (b.y - a.y) / 1e6).round() as usize),
            falling(&p),
            count(p.site.streets.len(), "street"),
            count(p.site.neighbours.len(), "neighbour"),
            count(bimowl_geom::site::trees(&p).len(), "tree"),
            laid(patches(true), "pool"),
            laid(patches(false), "terrace"),
            laid(
                p.site
                    .patches
                    .iter()
                    .filter(|x| x.path && x.gap < 1.0)
                    .count(),
                "path"
            ),
        );
        if let Some(s) = lit(&p, &loaded.geometry(&p)) {
            println!("  {s}");
        }
        for t in bimowl_geom::terraces::terraces(&p) {
            println!("  {}", terrace(&t));
        }
        if let Some(x) = bimowl_areas::ratio::plot(&p, &loaded.geometry(&p)) {
            let r = |v: f64, n: usize| format!("{v:.n$}");
            println!(
                "  plot: {} m2 covered ({} %), {} m2 of floor in {} (ratio {}{}), free {}",
                r(x.covered, 1),
                r(x.coverage(), 1),
                r(x.floor(), 1),
                count(x.storeys.len(), "storey"),
                r(x.ratio(), 2),
                x.counts.map_or(String::new(), |c| format!(
                    " by the {} m2 that count",
                    r(c, 1)
                )),
                Look::ALL
                    .iter()
                    .map(|l| format!("{} {}", l.name(), r(x.free[*l as usize] / 1000.0, 2)))
                    .collect::<Vec<_>>()
                    .join(", ")
                    + " m"
            );
        }
    }
    // runs of consecutive levels with identical counts print as one row
    let mut i = 0;
    while i < per_level.len() {
        let mut j = i;
        while j + 1 < per_level.len() && per_level[j + 1].1 == per_level[i].1 {
            j += 1;
        }
        let total: usize = per_level[i].1.iter().sum();
        let (name, each) = if j > i {
            (format!("{}..{}", per_level[i].0, per_level[j].0), " each")
        } else {
            (per_level[i].0.clone(), "")
        };
        println!("  {name:<12} {:>7}{each}", thousands(total));
        i = j + 1;
    }
    ExitCode::SUCCESS
}

/// Value after `name` (`-o out.ifc`).
fn flag<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    let i = args.iter().position(|a| a == name)?;
    args.get(i + 1).map(String::as_str)
}

/// The value of each `--for` and how many rooms stand before it.
fn furnish_for(args: &[String]) -> Vec<(&str, usize)> {
    let at = (0..args.len()).filter(|i| args[*i] == "--for");
    at.map(|i| {
        let value = args.get(i + 1).map_or("", String::as_str);
        // the first of them is the model
        (value, positionals(&args[..i]).len().saturating_sub(1))
    })
    .collect()
}

/// What follows each `name`.
fn flags<'a>(args: &'a [String], name: &str) -> Vec<&'a str> {
    let all = args.iter().zip(args.iter().skip(1));
    all.filter(|x| x.0 == name).map(|x| x.1.as_str()).collect()
}

fn no_works(command: &str) -> ExitCode {
    println!(
        "bimowl {command}: the model does not say what stands\n  hint: a line `works` in the main file: bimowl forms works"
    );
    ExitCode::from(1)
}

/// Flags that stand alone; every other one is followed by its value.
const SWITCHES: [&str; 52] = [
    "--planting",
    "--carbon",
    "--areas",
    "--units",
    "--ways",
    "--cars",
    "--access",
    "--people",
    "--fire",
    "--sound",
    "--areas",
    "--damp",
    "--cool",
    "--year",
    "--shaft",
    "--ceilings",
    "--points",
    "--day",
    "--power",
    "--boards",
    "--recount",
    "--services",
    "--foundations",
    "--site",
    "--rooms",
    "--pipes",
    "--sun",
    "--web",
    "--dressed",
    "--anew",
    "--garden",
    "--tell",
    "--png",
    "--no-ifc",
    "--works",
    "--before",
    "--lists",
    "--risers",
    "--pdf",
    "--bare",
    "--write",
    "--estimate",
    "--loads",
    "--draft",
    "--json",
    "--no-lint",
    "--all",
    "--dxf",
    "--dwg",
    "--lisp",
    "--stats",
    "--final",
];

/// Arguments after the command that are neither a flag nor a flag's value.
fn positionals(args: &[String]) -> Vec<&str> {
    let mut out = Vec::new();
    let mut i = 1;
    while i < args.len() {
        if !args[i].starts_with('-') {
            out.push(args[i].as_str());
        } else if !SWITCHES.contains(&args[i].as_str())
            // rows of the lists; elsewhere a file
            && !(args[0] == "draw" && args[i] == "--csv")
            // lux as a number, a room by day only for `light`
            && !(["draw", "build"].contains(&args[0].as_str()) && ["--lux", "--day"].contains(&args[i].as_str()))
        {
            i += 1;
        }
        i += 1;
    }
    out
}

fn second(args: &[String]) -> Option<&str> {
    positionals(args).get(1).copied()
}

fn positional(args: &[String]) -> Option<&str> {
    positionals(args).first().copied()
}

/// Default output name: `<dir name or file stem>.<ext>` in the current directory.
fn default_out(path: &str, ext: &str) -> String {
    let pth = std::path::Path::new(path.trim_end_matches('/'));
    let stem = if pth.is_dir() {
        pth.file_name()
    } else {
        pth.file_stem()
    };
    format!(
        "{}.{ext}",
        stem.map_or("model".into(), |s| s.to_string_lossy())
    )
}

fn write_out(out: &str, bytes: &[u8]) -> bool {
    if let Some(dir) = std::path::Path::new(out).parent()
        && !dir.as_os_str().is_empty()
    {
        let _ = std::fs::create_dir_all(dir);
    }
    match std::fs::write(out, bytes) {
        Ok(()) => true,
        Err(e) => {
            eprintln!("bimowl: cannot write {out}: {e}");
            false
        }
    }
}

/// What `preview` shows.
struct Seen<'a> {
    level: Option<&'a str>,
    site: bool,
    shot: Option<&'a str>,
    /// The building faint and its pipes.
    services: bool,
}

fn preview(path: &str, out: Option<&str>, seen: &Seen, week: Option<(usize, &str)>) -> ExitCode {
    use bimowl_core::resolve::thousands;
    let &Seen {
        level,
        site,
        shot,
        services,
    } = seen;
    let Some((mut p, mut g)) = load_ok(path, false) else {
        return ExitCode::from(1);
    };
    if let Some((week, prices)) = week {
        let Some(plan) = planned(&p, &g, prices) else {
            return ExitCode::from(1);
        };
        let s = &plan.1;
        for (e, it) in p.elements.iter().zip(&mut g.items) {
            if !s.stands(e.id().as_str(), week) {
                *it = bimowl_geom::Item::empty(e.id(), e.kind());
            }
        }
        println!("week {week} of {}", s.weeks());
    }
    if let Some(l) = level
        && p.level(l).is_none()
    {
        println!("bimowl preview: unknown level \"{l}\"");
        return ExitCode::from(1);
    }
    if site && bimowl_geom::site::site(&p, &g).is_empty() {
        println!("bimowl preview: the model has no site\n  hint: site ground 8000");
        return ExitCode::from(1);
    }
    let out = out.map_or_else(|| default_out(path, "svg"), str::to_string);
    let pv = if let Some(name) = shot {
        own_shots(&mut p, &g);
        let found = p.shots.iter().find(|s| s.name == name);
        let Some(c) = found.and_then(|s| bimowl_geom::shots::camera(&p, &g, s)) else {
            let names: Vec<&str> = p.shots.iter().map(|s| s.name.as_str()).collect();
            println!(
                "bimowl preview: unknown shot \"{name}\"\n  hint: shots: {}",
                names.join(", ")
            );
            return ExitCode::from(1);
        };
        match services {
            true => bimowl_glb::svg::write_services(&p, &g, None, Some(&c)),
            false => bimowl_glb::svg::write_shot(&p, &g, &c),
        }
    } else if services {
        bimowl_glb::svg::write_services(&p, &g, level, None)
    } else {
        bimowl_glb::svg::write_geometry(&p, &g, level, site && level.is_none())
    };
    let Some(size) = write_sheet(&out, &pv.svg, bimowl_png::LONG) else {
        return ExitCode::from(1);
    };
    println!(
        "wrote {out}: {} elements drawn, {} faces, {} bytes",
        thousands(pv.elements),
        thousands(pv.faces),
        thousands(size)
    );
    ExitCode::SUCCESS
}

fn assets(args: &[String]) -> ExitCode {
    use bimowl_render::{assets, find};
    match args
        .get(1)
        .map(String::as_str)
        .filter(|a| !a.starts_with('-'))
    {
        None => {
            for a in assets::all() {
                let there = if a.cached() { "there" } else { "not fetched" };
                println!("{} {} {} {there}", a.texture, a.name, a.licence);
            }
            for s in assets::skies() {
                let there = if s.cached() { "there" } else { "not fetched" };
                println!("{} {} {} {there}", s.mood, s.name, s.licence);
            }
            ExitCode::SUCCESS
        }
        Some("fetch") => {
            let done = find(flag(args, "--blender"))
                .ok_or("no Blender found, whose Python does the download".to_string())
                .and_then(|b| assets::fetch(&b));
            match done {
                Ok(n) => {
                    println!("assets: {n} files fetched, all there");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    println!("bimowl assets: {e}");
                    ExitCode::from(1)
                }
            }
        }
        Some(w) => {
            eprintln!("bimowl assets: unknown word \"{w}\"\n  hint: bimowl assets fetch");
            ExitCode::from(2)
        }
    }
}

/// `render --path tour`: every picture of the path, then the film.
fn film(
    p: &bimowl_core::model::Project,
    g: &bimowl_geom::Geometry,
    name: &str,
    args: &[String],
) -> Result<(), String> {
    use bimowl_render::{Quality, film::Plan, find};
    let Some(tour) = p.tours.iter().find(|t| t.name == name) else {
        let names: Vec<&str> = p.tours.iter().map(|t| t.name.as_str()).collect();
        let names = names.join(", ");
        return Err(format!("unknown path \"{name}\"\n  hint: paths: {names}"));
    };
    let blender = find(flag(args, "--blender"))
        .ok_or("no Blender found\n  hint: install it and use --blender <path>")?;
    let q = match args.iter().any(|a| a == "--draft") {
        true => Quality::Rough,
        false => Quality::Full,
    };
    let out = flag(args, "-o").map_or_else(|| format!("{name}.mp4"), str::to_string);
    let plan = Plan::new(p, g, tour, q, std::path::Path::new(&out))?;
    let n = plan.count();
    let range = match flag(args, "--frames") {
        None => 1..=n,
        Some(r) => {
            let ends = r.split_once("..");
            let ends = ends.and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)));
            match ends {
                Some((a, b)) if 1 <= a && a <= b && b <= n => a..=b,
                _ => return Err(format!("bad --frames {r}\n  hint: --frames 1..{n}")),
            }
        }
    };
    let (w, h) = plan.size();
    println!("{name}: {n} pictures of {w}x{h}, {} a second", plan.fps);
    for x in &plan.pieces {
        let (a, b) = (x.frames.start + 1, x.frames.end);
        println!("  {a}..{b} {}", x.shots.join(" to "));
    }
    let mut todo = plan.missing(&range);
    let there = range.clone().count() - todo.len();
    if there > 0 {
        println!("{there} are there already");
    }
    let estimate = args.iter().any(|a| a == "--estimate");
    if todo.len() > 3 || estimate && !todo.is_empty() {
        // the first, the middle and the last one say how long the rest takes
        let mut probe = vec![todo[0], todo[todo.len() / 2], todo[todo.len() - 1]];
        probe.dedup();
        let one = plan.render(&probe, &blender)?;
        todo.retain(|i| !probe.contains(i));
        println!(
            "{one:.1} s a picture: about {:.0} min for the other {}",
            (one * todo.len() as f64 / 60.0).ceil(),
            todo.len()
        );
    }
    if estimate {
        return Ok(());
    }
    if !todo.is_empty() {
        plan.render(&todo, &blender)?;
    }
    let left = plan.missing(&(1..=n)).len();
    if left > 0 {
        println!(
            "{left} pictures of {} are still missing, no film yet",
            plan.dir().display()
        );
        return Ok(());
    }
    plan.join(&blender)?;
    println!("wrote {out}; its pictures are in {}", plan.dir().display());
    Ok(())
}

fn render(path: &str, args: &[String]) -> ExitCode {
    use bimowl_render::{Quality, find, render, size};
    let Some((mut p, g)) = load_ok(path, false) else {
        return ExitCode::from(1);
    };
    if let Some(name) = flag(args, "--path") {
        return match film(&p, &g, name, args) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                println!("bimowl render: {e}");
                ExitCode::from(1)
            }
        };
    }
    for w in bimowl_product::warnings(&p) {
        println!("{w}");
    }
    if let Some(level) = flag(args, "--plan") {
        return match rendered_plan(&p, &g, level, args) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                println!("bimowl render: {e}");
                ExitCode::from(1)
            }
        };
    }
    own_shots(&mut p, &g);
    let names: Vec<&str> = p.shots.iter().map(|s| s.name.as_str()).collect();
    let asked = flag(args, "--shot");
    let Some(shot) = p.shots.iter().find(|s| Some(s.name.as_str()) == asked) else {
        let what = asked.map_or("missing --shot".into(), |n| format!("unknown shot \"{n}\""));
        let hint = match names.is_empty() {
            true => "add a line to the model: shot street from sw".into(),
            false => format!("shots: {}", names.join(", ")),
        };
        println!("bimowl render: {what}\n  hint: {hint}");
        return ExitCode::from(1);
    };
    let Some(blender) = find(flag(args, "--blender")) else {
        println!(
            "bimowl render: no Blender found\n  hint: install it and use --blender <path>; `bimowl preview --shot {}` works without",
            shot.name
        );
        return ExitCode::from(1);
    };
    let q = match args.iter().any(|a| a == "--draft") {
        true => Quality::Draft,
        false => Quality::Full,
    };
    let bare = args.iter().any(|a| a == "--bare");
    let services = args.iter().any(|a| a == "--services");
    let end = if services { "-pipes" } else { "" };
    let out = flag(args, "-o").map_or_else(|| format!("{}{end}.png", shot.name), str::to_string);
    if services && args.iter().any(|a| a == "--finish") {
        println!(
            "bimowl render: --finish is for a shot without --services\n  hint: leave one of them out"
        );
        return ExitCode::from(1);
    }
    if args.iter().any(|a| a == "--finish") {
        return match finished_shot(&p, &g, shot, (q, bare), &blender, &out, args) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                println!("bimowl render: {e}");
                ExitCode::from(1)
            }
        };
    }
    let start = std::time::Instant::now();
    let to = std::path::Path::new(&out);
    let made = match services {
        true => bimowl_render::pipes::render(&p, &g, shot, q, &blender, to),
        false => render(&p, &g, shot, q, bare, &blender, to),
    };
    if let Err(e) = made {
        println!("bimowl render: {e}");
        return ExitCode::from(1);
    }
    let (w, h) = bimowl_geom::shots::camera(&p, &g, shot).map_or((0, 0), |c| match services {
        true => bimowl_render::pipes::pixels(&c, q),
        false => size(&c, q),
    });
    println!(
        "wrote {out}: {w}x{h}, {:.0} s",
        start.elapsed().as_secs_f64()
    );
    let all = bimowl_render::assets::all();
    let missing = all.iter().filter(|a| !a.cached()).count();
    let skies = bimowl_render::assets::skies();
    let mood = shot.lens.mood;
    if skies.iter().any(|s| s.mood == mood && !s.cached()) {
        println!("note: a plain sky, the one for {mood} is not there\n  hint: bimowl assets fetch");
    }
    if missing > 0 {
        println!(
            "note: plain colours, {missing} of {} textures are not there\n  hint: bimowl assets fetch",
            all.len()
        );
    }
    ExitCode::SUCCESS
}

/// `render --plan L03`: the coloured plan with the level itself in it.
fn rendered_plan(
    p: &bimowl_core::model::Project,
    g: &bimowl_geom::Geometry,
    level: &str,
    args: &[String],
) -> Result<(), String> {
    use bimowl_render::{Quality, find, plan};
    let pal = palette(flag(args, "--colour"))?;
    let by = colours_by(flag(args, "--by").or(Some("finish")))?;
    if p.level(level).is_none() {
        let names: Vec<&str> = p.levels.iter().map(|l| l.name.as_str()).collect();
        let names = names.join(", ");
        return Err(format!("no level \"{level}\"\n  hint: levels: {names}"));
    }
    let picture = bimowl_draw::colour::picture(p, g, level, &pal, by)
        .ok_or_else(|| format!("nothing to show on {level}"))?;
    let blender = find(flag(args, "--blender")).ok_or(
        "no Blender found\n  hint: install it and use --blender <path>; `bimowl draw --colour warm` works without",
    )?;
    let q = match args.iter().any(|a| a == "--draft") {
        true => Quality::Draft,
        false => Quality::Full,
    };
    let out = flag(args, "-o").map_or_else(|| format!("{level}-plan.png"), str::to_string);
    let start = std::time::Instant::now();
    let m = finisher(args)?;
    let file = std::path::Path::new(&out);
    if flag(args, "--from").is_some() {
        return Err("--from is for a shot; a plan is rendered in seconds".into());
    }
    let seen = match m {
        Some(_) => Some(plan::take(p, level, &picture, q, &blender, file)?),
        None => {
            plan::render(p, level, &picture, q, &blender, file)?;
            None
        }
    };
    let (w, h) = plan::size(q);
    let took = start.elapsed().as_secs_f64();
    println!(
        "wrote {out}: A3 sheet, {w}x{h}, 1:{}, {took:.0} s",
        picture.scale
    );
    let (Some(m), Some(seen)) = (m, seen) else {
        return Ok(());
    };
    let paper = [0, 2, 4].map(|i| {
        let part = picture.paper.get(i..i + 2);
        part.and_then(|h| u8::from_str_radix(h, 16).ok())
            .unwrap_or(255)
    });
    finished(m, (&out, false), |file| {
        let kind = bimowl_finish::Kind::Plan;
        let f = bimowl_finish::finish(&seen.picture, &seen.things, kind, paper, m, &blender)?;
        let to = file(&f);
        // the names are ours again, over the new picture
        let path = std::path::Path::new(&to);
        plan::again(p, level, &picture, q, &blender, path, &f.picture)?;
        if !to.ends_with(".svg") {
            let sheet = std::fs::read(&to).map_err(|e| format!("cannot read {to}: {e}"))?;
            write_file(&to, &bimowl_finish::marked(&sheet, m))?;
        }
        Ok(f)
    })
}

fn write_file(to: &str, bytes: &[u8]) -> Result<(), String> {
    std::fs::write(to, bytes).map_err(|e| format!("cannot write {to}: {e}"))
}

/// The image model `--finish` names, asked for before anything is rendered.
fn finisher(args: &[String]) -> Result<Option<&'static bimowl_finish::Model>, String> {
    if !args.iter().any(|a| a == "--finish") {
        return match flag(args, "--from") {
            Some(_) => Err("--from is for --finish".into()),
            None => Ok(None),
        };
    }
    let m = bimowl_finish::model(flag(args, "--finish").unwrap_or(""))?;
    bimowl_finish::ready(|k| std::env::var(k).ok())?;
    Ok(Some(m))
}

/// Says what the call costs, makes it and says what came back. The picture lies beside ours, and
/// under another name when something in it changed.
fn finished(
    m: &bimowl_finish::Model,
    (ours, from): (&str, bool),
    call: impl FnOnce(
        &dyn Fn(&bimowl_finish::Finished) -> String,
    ) -> Result<bimowl_finish::Finished, String>,
) -> Result<(), String> {
    println!("{}", bimowl_finish::notice(m));
    let (stem, end) = ours.rsplit_once('.').unwrap_or((ours, "png"));
    let name = |f: &bimowl_finish::Finished| match f.changed.is_empty() {
        true => format!("{stem}-finished.{end}"),
        false => format!("{stem}-refused.{end}"),
    };
    let start = std::time::Instant::now();
    let f = call(&name).map_err(|e| format!("{e}\n  hint: {ours} is as it was"))?;
    let took = start.elapsed().as_secs_f64();
    let to = name(&f);
    if f.changed.is_empty() {
        println!(
            "wrote {to}: finished by an image model, {took:.0} s; nothing seen to move or change"
        );
        return Ok(());
    }
    println!("refused, use {ours}: the image model changed the design ({to}, {took:.0} s)");
    for c in f.changed.iter().take(3) {
        println!("  {c}");
    }
    if f.changed.len() > 3 {
        println!("  and {} more", f.changed.len() - 3);
    }
    let other = match m.name {
        "fast" => "fine",
        _ => "fast",
    };
    let from = match from {
        true => format!(" --from {ours}"),
        false => String::new(),
    };
    println!("  hint: look at both; another call: --finish {other}{from}");
    Ok(())
}

/// `render --shot … --finish fast`: our picture, or one rendered before, and then the finish.
fn finished_shot(
    p: &bimowl_core::model::Project,
    g: &bimowl_geom::Geometry,
    shot: &bimowl_core::model::Shot,
    (q, bare): (bimowl_render::Quality, bool),
    blender: &std::path::Path,
    out: &str,
    args: &[String],
) -> Result<(), String> {
    use bimowl_finish::Kind;
    use bimowl_render::{Want, take};
    let Some(m) = finisher(args)? else {
        return Ok(());
    };
    let start = std::time::Instant::now();
    let there = flag(args, "--from");
    let given = there.map(|f| std::fs::read(f).map_err(|e| format!("cannot read {f}: {e}")));
    let given = given.transpose()?;
    let want = match given {
        Some(_) => Want::Only,
        None => Want::Too,
    };
    let (made, things) = take(p, g, shot, q, bare, blender, Some(want))?;
    if let Some(b) = &made {
        write_file(out, b)?;
        println!("wrote {out}: {:.0} s", start.elapsed().as_secs_f64());
    }
    let (Some(picture), Some(things)) = (given.or(made), things) else {
        return Err("Blender wrote no picture".into());
    };
    let kind = match bimowl_geom::shots::outside(p, g, shot) {
        true => Kind::Outside,
        false => Kind::Room,
    };
    finished(m, (there.unwrap_or(out), true), |file| {
        let f = bimowl_finish::finish(&picture, &things, kind, [255; 3], m, blender)?;
        write_file(&file(&f), &f.picture)?;
        Ok(f)
    })
}

/// A model that names no camera gets those of its own.
fn own_shots(p: &mut bimowl_core::model::Project, g: &bimowl_geom::Geometry) -> bool {
    let none = p.shots.is_empty();
    if none {
        p.shots = bimowl_geom::own::own(p, g);
    }
    none
}

/// Puts the cameras of its own into a model that names none.
fn shots_kept(path: &str) -> ExitCode {
    let Some((mut p, g)) = load_ok(path, false) else {
        return ExitCode::from(1);
    };
    if !own_shots(&mut p, &g) {
        println!(
            "bimowl shots: the model has {} of its own, nothing written",
            p.shots.len()
        );
        return ExitCode::SUCCESS;
    }
    let path = std::path::Path::new(path);
    let file = match path.is_dir() {
        true => path.join("main.bimowl"),
        false => path.to_path_buf(),
    };
    let lines: String = p.shots.iter().map(|s| format!("{s}\n")).collect();
    let text = match std::fs::read_to_string(&file) {
        Ok(t) => format!("{}\n\n{lines}", t.trim_end()),
        Err(e) => {
            println!("bimowl shots: cannot read {}: {e}", file.display());
            return ExitCode::from(1);
        }
    };
    if let Err(e) = std::fs::write(&file, text) {
        println!("bimowl shots: cannot write {}: {e}", file.display());
        return ExitCode::from(1);
    }
    print!("{lines}");
    println!("wrote {} lines to {}", p.shots.len(), file.display());
    ExitCode::SUCCESS
}

/// Pictures of a model in one call: shots, site plan, storeys, sides; or only those in `names`.
fn looks(path: &str, names: &[&str], dir: &str) -> ExitCode {
    let Some((mut p, g)) = load_ok(path, false) else {
        return ExitCode::from(1);
    };
    own_shots(&mut p, &g);
    // each with its file and the command that draws it
    let mut all: Vec<(String, String, Vec<&str>)> = Vec::new();
    for s in &p.shots {
        let file = format!("shot-{}", s.name);
        all.push((s.name.clone(), file, vec!["preview", "--shot", &s.name]));
    }
    if p.plot().is_some() {
        all.push(("site".into(), "site".into(), vec!["draw", "--site"]));
    }
    let on = |level: &str| -> Vec<(&str, &str)> {
        let own = p.elements.iter().filter(|e| e.level == level);
        own.map(|e| (e.kind().as_str(), e.name.as_str())).collect()
    };
    let mut below: Option<Vec<(&str, &str)>> = None;
    for l in &p.levels {
        let here = on(&l.name);
        let asked = names.contains(&l.name.as_str());
        if asked || !here.is_empty() && below.as_ref() != Some(&here) {
            all.push((
                l.name.clone(),
                l.name.clone(),
                vec!["draw", "--level", &l.name],
            ));
        }
        below = Some(here);
    }
    for side in Look::ALL {
        let name = side.name();
        all.push((
            name.into(),
            name.into(),
            vec!["draw", "--elevation", name, "--garden"],
        ));
    }
    if let Some(n) = names.iter().find(|n| !all.iter().any(|x| x.0 == **n)) {
        let known: Vec<&str> = all.iter().map(|x| x.0.as_str()).collect();
        println!(
            "bimowl shots: nothing is called \"{n}\"\n  hint: one of {}",
            known.join(", ")
        );
        return ExitCode::from(1);
    }
    if let Err(e) = std::fs::create_dir_all(dir) {
        println!("bimowl shots: cannot make {dir}: {e}");
        return ExitCode::from(1);
    }
    let mut code = ExitCode::SUCCESS;
    for (_, file, how) in all
        .iter()
        .filter(|x| names.is_empty() || names.contains(&x.0.as_str()))
    {
        let to = std::path::Path::new(dir).join(format!("{file}.png"));
        let mut args: Vec<String> = vec![how[0].into(), path.into()];
        args.extend(how[1..].iter().map(ToString::to_string));
        args.extend(["-o".to_string(), to.to_string_lossy().into_owned()]);
        if run(&args) != ExitCode::SUCCESS {
            code = ExitCode::from(1);
        }
    }
    code
}

/// One line per camera and per path.
fn shots(path: &str) -> ExitCode {
    use bimowl_core::model::Stand;
    let Some((mut p, g)) = load_ok(path, false) else {
        return ExitCode::from(1);
    };
    if own_shots(&mut p, &g) {
        if p.shots.is_empty() {
            println!("bimowl shots: there is nothing to look at yet");
            return ExitCode::from(1);
        }
        println!("no `shot` line in the model; these are taken (--write puts them in, to change):");
        p.shots.iter().for_each(|s| println!("  {s}"));
    }
    let points = |azimuth: f64| {
        let i = (azimuth / 45.0).round() as usize % 8;
        bimowl_core::model::Compass::NAMES[i]
    };
    for s in &p.shots {
        let Some(c) = bimowl_geom::shots::camera(&p, &g, s) else {
            println!("  {:<12} nothing to look at", s.name);
            continue;
        };
        let stand = match &s.stand {
            Stand::Around { from, .. } => format!("from {from}"),
            Stand::Room { space, look } => format!("in {space} look {look}"),
            Stand::Door { space, door } => format!("in {space} from {door}"),
            Stand::Grid { at, level, look } => format!("at {} level {level} look {look}", at.grid),
        };
        let [x, y, z] = c.eye.map(|v| v / 1000.0);
        let (w, h) = c.size;
        let sun = match c.sun {
            None => String::new(),
            Some(s) if s.altitude <= 0.0 => ", sun below the horizon".into(),
            Some(s) => format!(
                ", sun {:.0} deg high in the {} ({:.0} deg from plan north)",
                s.altitude,
                points(s.azimuth),
                s.azimuth
            ),
        };
        println!(
            "  {:<12} {stand}: eye {x:.1} {y:.1} {z:.1} m, lens {} mm, {w}x{h}{sun}{}",
            s.name,
            c.focal,
            match c.mood {
                bimowl_core::model::Mood::Day => String::new(),
                m => format!(", {m}"),
            }
        );
        println!("               {}", told::picture(&p, &g, s, &c));
    }
    for t in &p.tours {
        println!(
            "  {:<12} path through {}, {} s",
            t.name,
            t.shots.join(", "),
            t.seconds
        );
    }
    ExitCode::SUCCESS
}

/// Another look of the GLB.
enum View3 {
    /// With `services` the pipes that were found, in a faint building.
    Works {
        services: bool,
    },
    Services,
    /// How bright lamps make the rooms, in colours on their floors.
    Lux,
    /// How much daylight, the same way.
    Day,
}

fn build(
    path: &str,
    out: Option<&str>,
    glb: Option<&str>,
    frame: Option<&str>,
    detail: &str,
    no_ifc: bool,
    view: Option<View3>,
) -> ExitCode {
    use bimowl_core::resolve;
    if no_ifc && (glb.is_none() || out.is_some()) {
        println!(
            "bimowl build: --no-ifc writes the GLB alone\n  hint: bimowl build tower --glb tower.glb --no-ifc"
        );
        return ExitCode::from(2);
    }
    if !["low", "high"].contains(&detail) {
        println!("bimowl build: unknown --detail \"{detail}\"\n  hint: --detail low or high");
        return ExitCode::from(2);
    }
    if let (Some(v), None) = (&view, glb) {
        let v = match v {
            View3::Works { .. } => "works",
            View3::Services => "services",
            View3::Lux => "lux",
            View3::Day => "day",
        };
        println!(
            "bimowl build: --{v} is a view of the GLB\n  hint: bimowl build tower --glb {v}.glb --{v}"
        );
        return ExitCode::from(2);
    }
    if load::refuse_ifc("build", path) {
        return ExitCode::from(1);
    }
    let Some((p, geometry)) = load_ok(path, false) else {
        return ExitCode::from(1);
    };
    if !no_ifc {
        let out = out.map_or_else(|| default_out(path, "ifc"), str::to_string);
        let file_name = std::path::Path::new(&out)
            .file_name()
            .map_or(out.clone(), |f| f.to_string_lossy().into_owned());
        let (text, entities) = bimowl_ifc::write_detailed(&p, &file_name, detail == "high");
        if !write_out(&out, text.as_bytes()) {
            return ExitCode::from(1);
        }
        println!(
            "wrote {out}: {} entities, {} elements, {} bytes",
            resolve::thousands(entities),
            resolve::thousands(p.elements.len()),
            resolve::thousands(text.len())
        );
    }
    if let Some(g) = glb {
        let bytes = match view {
            None => bimowl_glb::glb::write_built(&p, &geometry, None),
            Some(View3::Services) => bimowl_glb::services::write(&p, &geometry),
            Some(View3::Lux) => bimowl_glb::lux::write(&p, &geometry, bimowl_glb::lux::Of::Lamps),
            Some(View3::Day) => bimowl_glb::lux::write(&p, &geometry, bimowl_glb::lux::Of::Day),
            Some(View3::Works { services }) => {
                match bimowl_glb::works::write(&p, &geometry, services) {
                    Some(b) => b,
                    None => return no_works("build"),
                }
            }
        };
        if !write_out(g, &bytes) {
            return ExitCode::from(1);
        }
        println!("wrote {g}: {} bytes", resolve::thousands(bytes.len()));
    }
    if let Some(f) = frame {
        return analytical(&p, &geometry, f);
    }
    ExitCode::SUCCESS
}

/// The analytical model as IFC, with its tables as CSV files beside it.
fn analytical(p: &bimowl_core::model::Project, g: &bimowl_geom::Geometry, out: &str) -> ExitCode {
    use bimowl_core::resolve::count;
    let way = bimowl_structure::path(p, g);
    let down = bimowl_structure::take_down(p, g);
    let a = bimowl_structure::analytical(p, g, &way, &down);
    let at = std::path::Path::new(out);
    let name = at.file_name().unwrap_or_default().to_string_lossy();
    let (text, _) = bimowl_ifc::write_analytical(p, &a, &name);
    if !write_out(out, text.as_bytes()) {
        return ExitCode::from(1);
    }
    let stem = out.strip_suffix(".ifc").unwrap_or(out);
    let mut names = Vec::new();
    for (table, text) in a.csv(p) {
        let file = format!("{stem}-{table}.csv");
        if !write_out(&file, text.as_bytes()) {
            return ExitCode::from(1);
        }
        names.push(file);
    }
    println!(
        "wrote {out}: {}, {}, {}, {} fixed, {:.0} kN; no analysis done",
        count(a.nodes.len(), "node"),
        count(a.members.len(), "member"),
        count(a.surfaces.len(), "surface"),
        a.nodes.iter().filter(|n| n.fixed).count(),
        a.total().sum()
    );
    println!("wrote {}", names.join(", "));
    let loose = a.loose();
    if let Some(n) = loose.first() {
        let [x, y, z] = a.nodes[*n].at;
        println!(
            "  {} without a way to the ground, first N{} at {x:.0},{y:.0},{z:.0}",
            count(loose.len(), "node"),
            n + 1
        );
    }
    let lost = down.total.sum() - a.total().sum();
    if lost > 0.5 {
        println!("  {lost:.0} kN with nothing below are left out: see `bimowl structure`");
    }
    ExitCode::SUCCESS
}

/// Area, glass and cladding of the outer walls, by side and by wall type.
fn facade(path: &str, json: bool) -> ExitCode {
    use bimowl_core::model::Look;
    use bimowl_qto::facade::Skin;
    use bimowl_qto::fmt3;
    let Some((p, g)) = load_ok(path, json) else {
        return ExitCode::from(1);
    };
    let t = bimowl_qto::takeoff(&p, &g);
    let all = bimowl_qto::facade::facade(&p, &g, &t.rows);
    if json {
        let row = |(side, ty, s): &(Look, String, Skin)| {
            let solid = s.solid.iter().map(|(w, a)| format!("\"{w}\":{}", fmt3(*a)));
            format!(
                "{{\"side\":\"{}\",\"type\":\"{ty}\",\"area\":{},\"glass\":{},\"solid\":{{{}}}}}",
                side.name(),
                fmt3(s.area),
                fmt3(s.glass),
                solid.collect::<Vec<_>>().join(",")
            )
        };
        let rows: Vec<String> = all.rows.iter().map(row).collect();
        println!("{{\"rows\":[{}]}}", rows.join(","));
        return ExitCode::SUCCESS;
    }
    let line = |name: &str, s: &Skin| {
        let mut solid: Vec<_> = s.solid.iter().collect();
        solid.sort_by(|a, b| b.1.total_cmp(a.1));
        let solid = solid.iter().map(|(w, a)| format!(", {w} {a:.1}"));
        let (area, glass, share) = (s.area, s.glass, s.share() * 100.0);
        let solid: String = solid.collect();
        println!("{name}: {area:.1} m2, glass {glass:.1} ({share:.0} %){solid}");
    };
    if all.rows.is_empty() {
        println!("no outer walls: walls with a floor on one side only");
        return ExitCode::SUCCESS;
    }
    line("facade", &all.total());
    for side in Look::ALL {
        let s = all.side(side);
        if s.area > 0.0 {
            line(side.name(), &s);
        }
    }
    for (ty, s) in all.types() {
        line(&format!("type {ty}"), &s);
    }
    ExitCode::SUCCESS
}

fn qto(path: &str, by: &str, json: bool) -> ExitCode {
    use bimowl_core::json::Json;
    use bimowl_core::model::Kind;
    use bimowl_core::resolve::count;
    use bimowl_qto::{Measure, Sort, describe, fmt3};
    if ![
        "type", "level", "element", "use", "layer", "product", "point", "between",
    ]
    .contains(&by)
    {
        println!(
            "bimowl qto: unknown --by \"{by}\"\n  hint: --by type, level, element, use, layer, product, point or between"
        );
        return ExitCode::from(2);
    }
    let Some((p, g)) = load_ok(path, json) else {
        return ExitCode::from(1);
    };
    let t = bimowl_qto::takeoff(&p, &g);
    let q_json = |q: &mut dyn Iterator<Item = (&bimowl_qto::Measure, &f64)>| {
        q.map(|(m, v)| {
            let v = if m.unit() == "pcs" {
                format!("{}", v.round())
            } else {
                fmt3(*v)
            };
            format!("\"{}\":{v}", m.name())
        })
        .collect::<Vec<_>>()
        .join(",")
    };
    let mut lines: Vec<String> = Vec::new();
    match by {
        "use" => {
            for (usage, levels) in t.by_use(&p) {
                let sum: f64 = levels.iter().map(|l| l.1).sum();
                lines.push(if json {
                    let l: Vec<String> = levels
                        .iter()
                        .map(|(l, a)| format!("\"{l}\":{}", fmt3(*a)))
                        .collect();
                    let a = fmt3(sum);
                    format!(
                        "{{\"use\":\"{usage}\",\"area\":{a},\"levels\":{{{}}}}}",
                        l.join(",")
                    )
                } else {
                    // levels of one size in one group
                    let mut groups: Vec<(String, Vec<&str>)> = Vec::new();
                    for (l, a) in &levels {
                        match groups.iter_mut().find(|g| g.0 == fmt3(*a)) {
                            Some(g) => g.1.push(l),
                            None => groups.push((fmt3(*a), vec![l])),
                        }
                    }
                    let each: Vec<String> = groups
                        .iter()
                        .map(|(a, l)| format!("{} {a}", p.level_ranges(l)))
                        .collect();
                    format!("{usage}: area {} m2 ({})", fmt3(sum), each.join("; "))
                });
            }
        }
        "between" => lines = between::lines(&p, &g, &t, json),
        "layer" => {
            for ((material, face), tot, types) in t.by_layer() {
                let on = face.name();
                lines.push(if json {
                    let q = q_json(&mut tot.q.iter());
                    let types = types.join("\",\"");
                    format!(
                        "{{\"material\":\"{material}\",\"on\":\"{on}\",\"elements\":{},\"types\":[\"{types}\"],\"q\":{{{q}}}}}",
                        tot.elements
                    )
                } else {
                    let (n, types) = (tot.elements, types.join(", "));
                    format!("{material} on {on} x{n}: {} ({types})", describe(&tot.q))
                });
            }
        }
        "point" => {
            let all = bimowl_points::points(&p, &g).points;
            for (sort, n, rooms) in bimowl_points::sums(&p, &all) {
                let each = |f: &dyn Fn(&(String, u32)) -> String| -> String {
                    rooms
                        .iter()
                        .map(f)
                        .collect::<Vec<_>>()
                        .join(if json { "," } else { ", " })
                };
                lines.push(if json {
                    let each = each(&|r| format!("\"{}\":{}", r.0, r.1));
                    format!("{{\"point\":\"{sort}\",\"count\":{n},\"rooms\":{{{each}}}}}")
                } else {
                    format!("{sort} x{n}: {}", each(&|r| format!("{} {}", r.0, r.1)))
                });
                // which lamps the lights have, where the model says
                let mut lamps: Vec<(&str, u32)> = Vec::new();
                for x in all.iter().filter(|x| x.sort == sort && !json) {
                    let Some((w, _)) = bimowl_points::lamp(&p, x) else {
                        continue;
                    };
                    match lamps.iter_mut().find(|l| l.0 == w) {
                        Some(l) => l.1 += x.count,
                        None => lamps.push((w, x.count)),
                    }
                }
                let lamps: Vec<String> = lamps.iter().map(|l| format!("{} {}", l.0, l.1)).collect();
                if !lamps.is_empty() {
                    lines.push(format!("  lamps: {}", lamps.join(", ")));
                }
            }
        }
        "product" => {
            let pieces = t.rows.iter().filter(|r| r.kind == Kind::Piece);
            let pieces: Vec<&str> = pieces.map(|r| r.type_name.as_str()).collect();
            for (name, x) in &p.types.products {
                let n = pieces.iter().filter(|w| *w == name).count();
                let size = p.types.piece(name);
                let size = size.map_or([0.0; 3], |t| [t.width, t.depth, t.height]);
                let [w, d, h] = size;
                let price = x.price.map(|v| format!("{v}"));
                let said = [
                    ("maker", &x.maker),
                    ("code", &x.code),
                    ("price", &price),
                    ("model", &x.model),
                    ("licence", &x.licence),
                ];
                let said = said
                    .into_iter()
                    .filter_map(|(k, v)| Some((k, v.as_deref()?)));
                lines.push(if json {
                    let said: String = said
                        .map(|(k, v)| match k {
                            "price" => format!(",\"{k}\":{v}"),
                            _ => format!(",\"{k}\":{}", Json::str(v)),
                        })
                        .collect();
                    format!("{{\"type\":\"{name}\",\"elements\":{n},\"size\":[{w},{d},{h}]{said}}}")
                } else {
                    let said: String = said.map(|(k, v)| format!(", {k} {v}")).collect();
                    format!("{name} x{n}: {w}x{d}x{h}{said}")
                });
            }
        }
        "type" => {
            for ((k, ty), tot) in t.by_type() {
                lines.push(if json {
                    format!(
                        "{{\"kind\":\"{}\",\"type\":\"{ty}\",\"elements\":{},\"q\":{{{}}}}}",
                        k.as_str(),
                        tot.elements,
                        q_json(&mut tot.q.iter())
                    )
                } else {
                    let key = (k, ty.clone());
                    let sound = p.types.sound.get(&key);
                    let sound = sound.map_or(String::new(), |x| format!(", sound {x} dB"));
                    let fire = p.types.fire.get(&key);
                    let fire = fire.map_or(String::new(), |f| format!(", holds {f}"));
                    format!(
                        "{} {ty} x{}: {}{fire}{sound}",
                        k.as_str(),
                        tot.elements,
                        describe(&tot.q)
                    )
                });
            }
        }
        "level" => {
            for ((l, k), tot) in t.by_level(&p) {
                lines.push(if json {
                    format!(
                        "{{\"level\":\"{l}\",\"kind\":\"{}\",\"elements\":{},\"q\":{{{}}}}}",
                        k.as_str(),
                        tot.elements,
                        q_json(&mut tot.q.iter())
                    )
                } else {
                    format!("{l} {} x{}: {}", k.as_str(), tot.elements, describe(&tot.q))
                });
            }
        }
        _ => {
            for r in &t.rows {
                let q: Vec<_> = r.q.iter().map(|(m, v)| (m, v)).collect();
                lines.push(if json {
                    format!(
                        "{{\"id\":\"{}\",\"type\":\"{}\",\"q\":{{{}}}}}",
                        r.id.as_str(),
                        r.type_name,
                        q_json(&mut q.into_iter())
                    )
                } else {
                    format!("{} {}: {}", r.id.as_str(), r.type_name, describe(q))
                });
            }
        }
    }
    // of the plot, not of the building: in JSON apart from its rows
    let terraces = bimowl_geom::terraces::terraces(&p);
    let own = t.site.iter().filter(|x| !x.sort.garden());
    let mut numbers: Vec<&str> = own.map(|x| x.number()).collect();
    numbers.dedup();
    let mut site: Vec<String> = Vec::new();
    for n in numbers.iter().filter(|_| by == "type") {
        let of = terraces.iter().find(|x| x.number.to_string() == *n);
        if let (Some(x), false) = (of, json) {
            lines.push(terrace(x));
            continue;
        }
        // of an IFC only the parts are known
        let sum = |sort: Sort, m: Measure| {
            let own = |x: &&bimowl_qto::Ground| x.number() == *n && x.sort == sort;
            let parts = t.site.iter().filter(own);
            fmt3(parts.filter_map(|x| x.get(m)).sum())
        };
        let (length, volume) = (
            sum(Sort::Wall, Measure::Length),
            sum(Sort::Wall, Measure::Volume),
        );
        let guard = sum(Sort::Guard, Measure::Length);
        let cut = sum(Sort::Cut, Measure::Volume);
        let fill = sum(Sort::Fill, Measure::Volume);
        match json {
            true => site.push(format!(
                "{{\"kind\":\"terrace\",\"type\":\"{n}\",\"q\":{{\"length\":{length},\"volume\":{volume},\"guard\":{guard},\"cut\":{cut},\"fill\":{fill}}}{}}}",
                of.map_or(String::new(), ways_json)
            )),
            false => lines.push(format!(
                "terrace {n}: walls {length} m, {volume} m3; guard {guard} m; earth {cut} m3 dug, {fill} m3 filled"
            )),
        }
    }
    for sort in Sort::ALL.iter().filter(|s| by == "type" && s.garden()) {
        let parts = || t.site.iter().filter(|x| x.sort == *sort);
        let sum = |m: Measure| parts().filter_map(|x| x.get(m)).sum::<f64>();
        let q: Vec<_> = (bimowl_qto::Ground::measures(*sort).iter())
            .map(|m| (*m, sum(*m)))
            .filter(|x| x.0 != Measure::Plants || x.1 > 0.0)
            .collect();
        let n = parts().count();
        let q = q.iter().map(|(m, v)| (m, v));
        match json {
            _ if n == 0 => {}
            true => site.push(format!(
                "{{\"kind\":\"{}\",\"type\":\"\",\"count\":{n},\"q\":{{{}}}}}",
                sort.name(),
                q_json(&mut q.into_iter())
            )),
            false => lines.push(format!("{} x{n}: {}", sort.name(), describe(q))),
        }
    }
    if by == "element" && !t.site.is_empty() {
        match json {
            true => site.push(site_json(&t.site)),
            false => lines.extend(t.site.iter().map(|x| {
                let q = describe(x.q.iter().map(|(m, v)| (m, v)));
                format!("{}: {q}", x.name)
            })),
        }
    }
    let site = match site.is_empty() {
        true => String::new(),
        false => format!(",\"site\":[\n{}\n]", site.join(",\n")),
    };
    if json {
        println!(
            "{{\"building\":\"{}\",\"by\":\"{by}\",\"rows\":[\n{}\n]{site}}}",
            p.name.replace('"', "'"),
            lines.join(",\n")
        );
    } else {
        println!(
            "{}: quantities by {by}, {} ({})",
            p.name,
            count(p.elements.len(), "element"),
            count(lines.len(), "line")
        );
        for l in lines {
            println!("{l}");
        }
    }
    ExitCode::SUCCESS
}

/// The price book, with the prices of products, and the schedule it makes; `None` if there is
/// none, and the reason is printed.
fn planned(
    p: &bimowl_core::model::Project,
    g: &bimowl_geom::Geometry,
    prices: &str,
) -> Option<(
    bimowl_cost::Book,
    bimowl_schedule::Schedule,
    Vec<bimowl_core::diag::Diagnostic>,
)> {
    use bimowl_core::diag::{Severity, summary};
    let (book, mut diags) = bimowl_cost::parse(prices, &bimowl_core::resolve::FsLoader);
    if !diags.iter().any(|d| d.severity == Severity::Error) {
        let t = bimowl_changes::works::done(p, g);
        let book = bimowl_cost::with_products(&book, p, &t);
        match bimowl_schedule::schedule(p, &book, &t) {
            Ok((s, more)) => {
                diags.extend(more);
                return Some((book, s, diags));
            }
            Err(more) => diags.extend(more),
        }
    }
    for d in &diags {
        println!("{d}");
    }
    println!("{}", summary(&diags));
    None
}

/// Parts of terraces, one object each.
fn site_json(parts: &[bimowl_qto::Ground]) -> String {
    let one = |x: &bimowl_qto::Ground| {
        let q = x.q.iter().map(|(m, v)| match m.unit() {
            "pcs" => format!("\"{}\":{}", m.name(), v.round()),
            _ => format!("\"{}\":{}", m.name(), bimowl_qto::fmt3(*v)),
        });
        format!(
            "{{\"id\":\"{}\",\"kind\":\"{}\",\"q\":{{{}}}}}",
            x.name,
            x.sort.name(),
            q.collect::<Vec<_>>().join(",")
        )
    };
    parts.iter().map(one).collect::<Vec<_>>().join(",\n")
}

/// `"homes":{"count":20,"sum":1.00},` or nothing.
fn homes_json(
    x: &Option<(
        usize,
        bimowl_cost::sale::Sale,
        Vec<bimowl_core::diag::Diagnostic>,
    )>,
) -> String {
    x.as_ref().map_or(String::new(), |(n, s, _)| {
        let sum = bimowl_cost::decimal(s.total);
        format!("\"homes\":{{\"count\":{n},\"sum\":{sum}}},")
    })
}

/// What stands when: a bar for each work, and money by month.
fn schedule(path: &str, prices: &str, json: bool, out: Option<&str>) -> ExitCode {
    use bimowl_cost::{decimal, money};
    let Some((p, g)) = load_ok(path, json) else {
        return ExitCode::from(1);
    };
    let Some((book, s, diags)) = planned(&p, &g, prices) else {
        return ExitCode::from(1);
    };
    if let Some(out) = out {
        let svg = bimowl_schedule::svg::write(&p, &s, &book.currency);
        if !write_out(out, svg.as_bytes()) {
            return ExitCode::from(1);
        }
        eprintln!("wrote {out}");
    }
    let total: i64 = s.tasks.iter().map(|t| t.amount).sum();
    let homes = homes::offered(&p, &g, &book);
    if json {
        let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
        let tasks = s.tasks.iter().map(|t| {
            let (work, level) = (esc(&s.works[t.work]), esc(&t.level));
            format!(
                "{{\"work\":\"{work}\",\"level\":\"{level}\",\"start_day\":{},\"end_day\":{},\"amount\":{}}}",
                t.start + 1,
                t.end,
                decimal(t.amount)
            )
        });
        let tasks: Vec<String> = tasks.collect();
        let paid: Vec<String> = s.money().iter().map(|m| decimal(*m)).collect();
        let homes = homes_json(&homes);
        println!(
            "{{{homes}\"weeks\":{},\"days\":{},\"days_a_week\":{},\"currency\":\"{}\",\"total\":{},\"unplanned\":{},\"money_every_4_weeks\":[{}],\"tasks\":[{}]}}",
            s.weeks(),
            s.days(),
            s.week,
            book.currency,
            decimal(total),
            decimal(s.left),
            paid.join(","),
            tasks.join(",")
        );
        return ExitCode::SUCCESS;
    }
    println!(
        "{}: {} weeks of {} working days, {} {}",
        p.name,
        s.weeks(),
        s.week,
        book.currency,
        money(total)
    );
    // a letter is so many weeks
    let each = s.weeks().div_ceil(60).max(1);
    let wide = s.works.iter().map(|w| w.chars().count()).max().unwrap_or(0);
    let mut idle = Vec::new();
    for (k, w) in s.works.iter().enumerate() {
        let Some((from, to)) = s.span(k) else {
            idle.push(w.as_str());
            continue;
        };
        let (a, b) = (s.week_of(from), s.week_of(to - 1));
        let bar = " ".repeat((a - 1) / each) + &"#".repeat((b - 1) / each - (a - 1) / each + 1);
        let levels = s.tasks.iter().filter(|t| t.work == k);
        let levels: Vec<&str> = levels.map(|t| t.level.as_str()).collect();
        let ends = match levels.as_slice() {
            [one] => one.to_string(),
            v => format!("{}..{}", v[0], v[v.len() - 1]),
        };
        let bars = s.weeks().div_ceil(each);
        println!("{w:wide$}  weeks {a:>3} to {b:<3} |{bar:bars$}| {ends}");
    }
    if !idle.is_empty() {
        println!("nothing to do: {}", idle.join(", "));
    }
    println!("money of every {} weeks", bimowl_schedule::MONTH);
    for (i, row) in s.money().chunks(4).enumerate() {
        let first = i * 4 * bimowl_schedule::MONTH + 1;
        let row: Vec<String> = row.iter().map(|m| format!("{:>16}", money(*m))).collect();
        println!("  from week {first:>3} {}", row.join(" "));
    }
    if s.left > 0 {
        println!("not in it: {} {}", book.currency, money(s.left));
    }
    if let Some((n, sale, more)) = &homes {
        println!(
            "{}",
            homes::beside(*n, sale, total + s.left, &book.currency)
        );
        more.iter().for_each(|d| println!("{d}"));
    }
    for d in &diags {
        println!("{d}");
    }
    ExitCode::SUCCESS
}

fn cost(path: &str, prices: &str, json: bool, files: (Option<&str>, Option<&str>)) -> ExitCode {
    use bimowl_core::diag::{Severity, summary};
    use bimowl_cost::{decimal, milli, money};
    let (book, mut diags) = bimowl_cost::parse(prices, &bimowl_core::resolve::FsLoader);
    if diags.iter().any(|d| d.severity == Severity::Error) {
        for d in &diags {
            println!("{d}");
        }
        println!("{}", summary(&diags));
        return ExitCode::from(1);
    }
    let Some((p, g)) = load_ok(path, json) else {
        return ExitCode::from(1);
    };
    let t = bimowl_changes::works::done(&p, &g);
    let book = bimowl_cost::with_products(&book, &p, &t);
    let (c, more) = bimowl_cost::cost(&book, &t);
    diags.extend(more);
    let homes = homes::offered(&p, &g, &book);
    if let Some(out) = files.0 {
        if !write_out(out, bimowl_cost::export::csv(&c).as_bytes()) {
            return ExitCode::from(1);
        }
        eprintln!("wrote {out}");
    }
    if let Some(out) = files.1 {
        if !write_out(out, &bimowl_cost::export::xlsx(&c, &t)) {
            return ExitCode::from(1);
        }
        eprintln!("wrote {out}");
    }
    if json {
        let lines: Vec<String> = c
            .lines
            .iter()
            .map(|l| {
                format!(
                    "{{\"code\":\"{}\",\"description\":\"{}\",\"unit\":\"{}\",\"quantity\":{},\"price\":{},\"amount\":{},\"elements\":{}{}}}",
                    l.code,
                    l.description.replace('"', "'"),
                    l.unit,
                    milli(l.quantity),
                    decimal(l.price),
                    decimal(l.amount),
                    l.elements,
                    if l.site { ",\"site\":true" } else { "" }
                )
            })
            .collect();
        let unpriced: Vec<String> = c
            .unpriced
            .iter()
            .map(|(k, ty, n)| {
                format!(
                    "{{\"kind\":\"{}\",\"type\":\"{ty}\",\"elements\":{n}}}",
                    k.as_str()
                )
            })
            .chain(c.unpriced_layers.iter().map(|(m, f, n)| {
                let on = f.name();
                format!("{{\"layer\":\"{m}\",\"on\":\"{on}\",\"elements\":{n}}}")
            }))
            .chain(c.unpriced_site.iter().map(|(x, n)| {
                let x = x.name();
                format!("{{\"terrace\":\"{x}\",\"elements\":{n}}}")
            }))
            .collect();
        println!(
            "{{{}\"building\":\"{}\",\"currency\":\"{}\",\"total\":{},{}\"lines\":[\n{}\n],\"unpriced\":[{}]}}",
            homes_json(&homes),
            p.name.replace('"', "'"),
            c.currency,
            decimal(c.total),
            match c.site() {
                0 => String::new(),
                v => format!("\"site\":{},", decimal(v)),
            },
            lines.join(",\n"),
            unpriced.join(",")
        );
        return ExitCode::SUCCESS;
    }
    let book_name = std::path::Path::new(prices)
        .file_name()
        .map_or(prices.into(), |f| f.to_string_lossy());
    println!(
        "{}: cost{} from {book_name}, {} items, total {} {}",
        p.name,
        if p.works.is_some() {
            " of the works"
        } else {
            ""
        },
        c.lines.len(),
        c.currency,
        money(c.total)
    );
    let w = c.lines.iter().map(|l| l.code.len()).max().unwrap_or(0);
    for l in &c.lines {
        println!(
            "{:w$}  {:>14} {:<3} x {:>12} = {:>16}  {}",
            l.code,
            milli(l.quantity),
            l.unit,
            money(l.price),
            money(l.amount),
            l.description
        );
    }
    if c.site() != 0 {
        println!(
            "of it {} {} on the plot, {} the building",
            c.currency,
            money(c.site()),
            money(c.total - c.site())
        );
    }
    if let Some((n, sale, more)) = &homes {
        println!("{}", homes::beside(*n, sale, c.total, &c.currency));
        more.iter().for_each(|d| println!("{d}"));
    }
    for d in &diags {
        println!("{d}");
    }
    println!("{}", summary(&diags));
    ExitCode::SUCCESS
}

/// The cost a brief is judged by: the total from the price book it names, and the walls and floors it leaves out.
fn brief_total(
    b: &bimowl_brief::Brief,
    brief_path: &str,
    p: &bimowl_core::model::Project,
    t: &bimowl_qto::Takeoff,
) -> (Option<(f64, String)>, Vec<Diagnostic>) {
    use bimowl_core::diag::Severity;
    use bimowl_core::resolve::{FsLoader, join};
    let Some((rel, line)) = &b.prices else {
        return (None, Vec::new());
    };
    let (book, mut d) = bimowl_cost::parse(&join(brief_path, rel), &FsLoader);
    if d.iter().any(|x| x.severity == Severity::Error) {
        let why = format!("price book {rel} has errors");
        d.push(Diagnostic::error(brief_path, *line, 1, "E0309", why));
        return (None, d);
    }
    let works = p.works.as_ref();
    let done = works.map(|_| bimowl_changes::works::done(p, &bimowl_geom::build(p)));
    let t = done.as_ref().unwrap_or(t);
    let book = bimowl_cost::with_products(&book, p, t);
    let of = bimowl_cost::cost(&book, t).0;
    (
        Some((of.total as f64 / 100.0, carbon::unpaid(&of))),
        Vec::new(),
    )
}

/// kg of CO2 by the price book of a brief, what weighs most, and what the sum leaves out. `None` without a book
/// that has values.
pub(crate) fn brief_carbon(
    b: &bimowl_brief::Brief,
    brief_path: &str,
    p: &bimowl_core::model::Project,
    g: &bimowl_geom::Geometry,
) -> Option<(f64, String, (String, bool))> {
    use bimowl_core::resolve::{FsLoader, join};
    let asked = |r: &bimowl_brief::Req| matches!(r.subject, bimowl_brief::Subject::Carbon(_));
    let (rel, _) = b.prices.as_ref().filter(|_| b.reqs.iter().any(asked))?;
    let (book, _) = bimowl_cost::parse(&join(brief_path, rel), &FsLoader);
    book.items.iter().find(|i| i.carbon.is_some())?;
    let t = bimowl_changes::works::done(p, g);
    let c = bimowl_cost::carbon::carbon(&book, &t);
    let left = (carbon::left_out(&c), carbon::lacks(&c.of));
    let of = c.of;
    let mut lines: Vec<_> = of.lines.iter().collect();
    lines.sort_by(|a, b| b.amount.cmp(&a.amount).then_with(|| a.code.cmp(&b.code)));
    let part = |l: &&bimowl_cost::Line| {
        let share = 100.0 * l.amount as f64 / (of.total as f64).abs().max(1.0);
        format!("{} {share:.0} %", l.code)
    };
    let most: Vec<String> = lines.iter().take(3).map(part).collect();
    let hint = format!(
        "most of it: {}; `bimowl compare <model> --swap <type>=<type>` shows what another type changes",
        most.join(", ")
    );
    Some((of.total as f64 / 100.0, hint, left))
}

/// What `test --final` finds besides the brief: `check` and `clash` on the same model.
struct Finish {
    errors: usize,
    warnings: usize,
    clashes: usize,
    /// What is wrong, as `check` and `clash` write it.
    lines: Vec<String>,
}

impl Finish {
    fn of(
        path: &str,
        p: &bimowl_core::model::Project,
        g: &bimowl_geom::Geometry,
        m: &load::Model,
    ) -> Finish {
        use bimowl_core::diag::Severity;
        let mut new = lints(p, g, &m.origins);
        // clashes are counted on their own below
        new.retain(|d| d.code != "C0001");
        let mut lines: Vec<String> = new.iter().map(|d| d.to_string()).collect();
        let options = options_ok(path, &m.options, &m.diags);
        let count = |s: Severity| {
            m.diags
                .iter()
                .chain(&new)
                .filter(|d| d.severity == s)
                .count()
        };
        let mut errors = count(Severity::Error);
        if let Some((false, l)) = options {
            errors += 1;
            lines.extend(l);
        }
        let found = bimowl_lint::clashes(p, g);
        lines.extend(clash_lines(p, g, &m.origins, &found));
        lines.extend(over::seen(p, &bimowl_ceilings::over(p, g)));
        lines.extend(bimowl_fire::note(p));
        lines.extend(bimowl_sound::note(p));
        lines.extend(bimowl_areas::sums::note(p, g));
        lines.extend(bimowl_sound::nowhere(p, g));
        lines.extend(bimowl_lint::bare_stacks(p));
        lines.extend(too_warm(p, g));
        lines.extend(unheated(p, g));
        lines.extend(circuits::told(p, g));
        lines.extend(air::told(p, g));
        Finish {
            errors,
            warnings: count(Severity::Warning),
            clashes: found.len(),
            lines,
        }
    }

    /// The last line of `test --final`, and whether the design is finished. Warnings are named
    /// but do not hold it up, as in `check`.
    fn verdict(&self, met: usize, failed: usize, later: usize) -> (bool, String) {
        let some = |n: usize, one: &str, more: &str| match n {
            0 => None,
            1 => Some(format!("1 {one}")),
            n => Some(format!("{n} {more}")),
        };
        let warn = some(self.warnings, "check warning", "check warnings");
        let left: Vec<String> = [
            some(self.errors, "check error", "check errors"),
            some(failed + later, "requirement", "requirements"),
            some(self.clashes, "clash", "clashes"),
        ]
        .into_iter()
        .flatten()
        .collect();
        if left.is_empty() {
            let line = match warn {
                None => format!("done: check clean, all {met} requirements met, no clashes"),
                Some(w) => {
                    format!(
                        "done: all {met} requirements met, no clashes; {w} left (above), to mend or to know of"
                    )
                }
            };
            (true, line)
        } else {
            let left: Vec<String> = left.into_iter().chain(warn).collect();
            (false, format!("not done, left: {}", left.join(", ")))
        }
    }
}

/// What the brief beside a model allows on the plot; nothing without one, or with one that has errors.
fn allowed(path: &str) -> bimowl_draw::Allowed {
    let file = bimowl_core::resolve::join(&entry(path), "brief.req");
    let Ok(src) = std::fs::read_to_string(&file) else {
        return Default::default();
    };
    let l = bimowl_brief::parse(&file, &src).0.limits();
    bimowl_draw::Allowed {
        back: l.back,
        coverage: l.coverage,
        ratio: l.ratio,
    }
}

/// How many requirements of the brief beside a model are met, and of how many.
pub(crate) fn brief_met(
    p: &bimowl_core::model::Project,
    g: &bimowl_geom::Geometry,
    path: &str,
    t: &bimowl_qto::Takeoff,
    origins: &[(String, u32, u32)],
    homes: Vec<(bimowl_homes::Home, bimowl_homes::Size)>,
) -> Option<(usize, usize)> {
    let file = bimowl_core::resolve::join(&entry(path), "brief.req");
    let src = std::fs::read_to_string(&file).ok()?;
    let (b, wrong) = bimowl_brief::parse(&file, &src);
    let (total, more) = brief_total(&b, &file, p, t);
    let total = total.map(|c| c.0);
    let bad = |d: &bimowl_core::diag::Diagnostic| d.severity == bimowl_core::diag::Severity::Error;
    if wrong.iter().chain(&more).any(bad) {
        return None;
    }
    let structure = || bimowl_structure::warnings(p, g, origins).len();
    let gross = || bimowl_qto::summary::summary(p, g, t).gross;
    let flats = || homes.clone();
    let out = bimowl_brief::eval::evaluate(
        &b,
        p,
        t,
        total,
        &bimowl_brief::eval::Ask {
            structure: &structure,
            gross: &gross,
            homes: &flats,
            plot: &|| bimowl_areas::ratio::plot(p, g),
            carbon: &|| brief_carbon(&b, &file, p, g).map(|c| c.0),
        },
    );
    let now = out.iter().filter(|o| !o.later);
    Some((now.clone().filter(|o| o.pass).count(), now.count()))
}

fn test(path: &str, brief: Option<&str>, json: bool, last: bool) -> ExitCode {
    use bimowl_core::diag::{Severity, summary};
    use bimowl_core::resolve::join;
    let brief_path = brief.map_or_else(|| join(&entry(path), "brief.req"), str::to_string);
    let src = match std::fs::read_to_string(&brief_path) {
        Ok(s) => s,
        Err(e) => {
            println!(
                "bimowl test: cannot read {brief_path}: {e}\n  hint: write a brief (docs/BRIEF.md) or pass --brief <file>"
            );
            return ExitCode::from(1);
        }
    };
    let (b, mut diags) = bimowl_brief::parse(&brief_path, &src);
    let Some((p, g, loaded)) = load::load_all(path, json) else {
        return ExitCode::from(1);
    };
    let t = bimowl_qto::takeoff(&p, &g);
    let (total, d) = brief_total(&b, &brief_path, &p, &t);
    let (total, unpaid) = total.unzip();
    diags.extend(d);
    if diags.iter().any(|d| d.severity == Severity::Error) {
        for d in &diags {
            println!("{d}");
        }
        println!("{}", summary(&diags));
        return ExitCode::from(1);
    }
    let structure = || bimowl_structure::warnings(&p, &g, &loaded.origins).len();
    let gross = || bimowl_qto::summary::summary(&p, &g, &t).gross;
    let flats = || crate::homes::sized(&p, &g);
    let size = || bimowl_brief::eval::size(&b, &t, gross());
    let out = bimowl_brief::eval::evaluate(
        &b,
        &p,
        &t,
        total,
        &bimowl_brief::eval::Ask {
            structure: &structure,
            gross: &gross,
            homes: &flats,
            plot: &|| bimowl_areas::ratio::plot(&p, &g),
            carbon: &|| brief_carbon(&b, &brief_path, &p, &g).map(|c| c.0),
        },
    );
    let later = out.iter().filter(|o| o.later).count();
    let failed = out.iter().filter(|o| !o.pass).count() - later;
    let met = out.len() - failed - later;
    let finish = last.then(|| Finish::of(path, &p, &g, &loaded));
    let verdict = finish.as_ref().map(|f| f.verdict(met, failed, later));
    if json {
        let items: Vec<String> = b
            .reqs
            .iter()
            .zip(&out)
            .map(|(r, o)| {
                format!(
                    "{{\"line\":{},\"requirement\":\"{}\",\"pass\":{},\"got\":\"{}\"}}",
                    r.line,
                    r.to_string().replace('"', "'"),
                    if o.later {
                        "null".to_string()
                    } else {
                        o.pass.to_string()
                    },
                    o.got.replace('"', "'")
                )
            })
            .collect();
        println!(
            "{{\"brief\":\"{}\",\"passed\":{met},\"failed\":{failed},{}{}\"results\":[\n{}\n]}}",
            b.name.replace('"', "'"),
            match (&finish, &verdict) {
                (Some(f), Some((done, _))) => format!(
                    "\"done\":{done},\"check_errors\":{},\"check_warnings\":{},\"clashes\":{},\"left\":[{}],",
                    f.errors,
                    f.warnings,
                    f.clashes,
                    f.lines
                        .iter()
                        .map(|l| format!(
                            "\"{}\"",
                            l.replace('\\', "/").replace('"', "'").replace('\n', " ")
                        ))
                        .collect::<Vec<_>>()
                        .join(",")
                ),
                _ => String::new(),
            },
            if later > 0 {
                format!("\"later\":{later},")
            } else {
                String::new()
            },
            items.join(",\n")
        );
    } else {
        for l in finish.iter().flat_map(|f| &f.lines) {
            println!("{l}");
        }
        for d in diags.iter().chain(&bimowl_brief::eval::diagnostics(
            &brief_path,
            &b,
            &out,
            (&size, &|| {
                brief_carbon(&b, &brief_path, &p, &g).map(|c| c.1)
            }),
        )) {
            println!("{d}");
            if d.message.starts_with("parking count is ") {
                print!("{}", short_rows(&p, &g));
            }
        }
        for (r, o) in b.reqs.iter().zip(&out).filter(|(_, o)| o.later) {
            println!("later: {brief_path}:{} {r} (now {})", r.line, o.got);
        }
        let rest = match later {
            0 => String::new(),
            n => format!(", {n} not judged yet (stage: {})", p.stage().name()),
        };
        // how much of the budget is left, so that nobody has to ask `cost` for it
        let spent = b.reqs.iter().zip(&out).filter_map(|(r, o)| {
            use bimowl_brief::Subject::{Carbon, Cost};
            let cost = matches!(r.subject, Cost | Carbon(_)) && !o.later;
            cost.then(|| {
                let r = r.to_string();
                format!("; {} (now {})", r.trim_start_matches("require "), o.got)
            })
        });
        let spent: String = spent.collect();
        println!(
            "{}: {met} passed, {failed} failed{rest}{spent}",
            if b.name.is_empty() { &p.name } else { &b.name },
        );
        // a limit is kept easily by what nobody counted
        let asks_cost = (b.reqs.iter()).any(|r| r.subject == bimowl_brief::Subject::Cost);
        let unpaid = unpaid.filter(|w| asks_cost && !w.is_empty());
        let mut short: Vec<&str> = Vec::new();
        if let Some(left) = &unpaid {
            println!("not in the cost, no price in the book: {left}");
            short.push("cost");
        }
        if let Some((.., (left, lacks))) = brief_carbon(&b, &brief_path, &p, &g)
            && !left.is_empty()
        {
            println!("not in the carbon, no value in the book: {left}");
            short.extend(lacks.then_some("carbon"));
        }
        // what one would ask the reports for, before the last line
        if last {
            let met = numbers::met(&b, &out, &p, &g, &t);
            for l in met.into_iter().chain(numbers::of(&p, &g)) {
                println!("{l}");
            }
        }
        if let Some((_, line)) = &verdict {
            println!("{line}");
            if !short.is_empty() {
                let of = short.join(" and the ");
                let is = if short.len() > 1 { "are" } else { "is" };
                println!(
                    "  the {of} {is} of a part of the building only: walls, floors or the like are not in it (above)"
                );
            }
        }
        // so that nobody has to draw the set to see which rooms it shows from inside
        if finish.is_some() && !p.sheets.is_empty() {
            let rooms = p.sheets.iter().flat_map(|w| p.rooms_called(w));
            let mut names: Vec<String> = Vec::new();
            for i in rooms {
                let e = &p.elements[i];
                let name = format!("{}/{}", e.level, e.name);
                if !names.contains(&name) {
                    names.push(name);
                }
            }
            println!(
                "sheets of walls from inside: {}",
                bimowl_draw::tell::some(&names)
            );
        }
    }
    if failed > 0 || verdict.is_some_and(|(done, _)| !done) {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

/// How many clashes `bimowl clash` lists after the summary.
const CLASH_LIST: usize = 20;

/// The first clashes, located on the model, and how many more there are.
/// How two runs that meet get out of each other's way: the smaller `gap` that does it.
fn apart(p: &bimowl_core::model::Project, g: &bimowl_geom::Geometry, a: usize, b: usize) -> String {
    use bimowl_core::model::{ElementData, Hang};
    // `gap` of one that lets it pass 20 mm beside the other
    let of = |one: usize, other: usize| {
        let ElementData::Run(r) = &p.elements[one].data else {
            return (0.0, String::new());
        };
        let mut more: f64 = 0.0;
        for s in &g.items[one].solids {
            for t in &g.items[other].solids {
                if s.z0 < t.z1 && t.z0 < s.z1 {
                    more = more.max(match r.hang {
                        Hang::AboveCeiling => t.z1 - s.z0,
                        _ => s.z1 - t.z0,
                    });
                }
            }
        }
        let gap = ((r.gap + more + 20.0) / 10.0).ceil() * 10.0;
        (more, format!("`gap {gap:.0}` on {}", p.elements[one].name))
    };
    let (x, y) = (of(a, b), of(b, a));
    let (first, second) = if y.0 < x.0 { (y, x) } else { (x, y) };
    format!("{} or {} clears the other", first.1, second.1)
}

/// A clash as a warning, on the run if one is in it, else on the first element.
fn clash_warning(
    p: &bimowl_core::model::Project,
    g: &bimowl_geom::Geometry,
    origins: &[(String, u32, u32)],
    c: &bimowl_lint::Clash,
) -> Diagnostic {
    let run = |i: usize| p.elements[i].kind().is_run();
    let (a, b) = match run(c.b) && !run(c.a) {
        true => (c.b, c.a),
        false => (c.a, c.b),
    };
    let (f, l, col) = &origins[a];
    let msg = format!(
        "{} clashes with {} ({} m3)",
        p.elements[a].id(),
        p.elements[b].id(),
        bimowl_qto::fmt3(c.volume)
    );
    let d = Diagnostic::warning(f, *l, *col, "C0001", msg);
    match c.under {
        Some(h) => d.with_hint(format!(
            "height {h} on the wall ends it under the beam; where only a short part lies under it, a piece of its own for that part"
        )),
        None if run(a) && run(b) => d.with_hint(apart(p, g, a, b)),
        None if [a, b].iter().all(|i| p.elements[*i].kind() == bimowl_core::model::Kind::Slab)
            && p.elements[a].name.starts_with("balcony.") =>
        {
            d.with_hint("the floor reaches out there by its `margin`: leave the margin out of this slab")
        }
        None if run(a) => d.with_hint("hang it `under beams`, give it a `gap`, or lead it round"),
        None => d,
    }
}

/// The same two elements of a template clash on every level that uses it: one line `(×N)`.
fn clash_warnings(
    p: &bimowl_core::model::Project,
    g: &bimowl_geom::Geometry,
    origins: &[(String, u32, u32)],
    found: &[bimowl_lint::Clash],
) -> Vec<Diagnostic> {
    let same = |c: &bimowl_lint::Clash| {
        let one = |i: usize| (&origins[i], p.elements[i].kind(), &p.elements[i].name);
        (one(c.a), one(c.b))
    };
    let mut rows: Vec<(&bimowl_lint::Clash, usize)> = Vec::new();
    let mut at: std::collections::HashMap<_, usize> = std::collections::HashMap::new();
    for c in found {
        match at.entry(same(c)) {
            std::collections::hash_map::Entry::Occupied(k) => rows[*k.get()].1 += 1,
            std::collections::hash_map::Entry::Vacant(k) => {
                k.insert(rows.len());
                rows.push((c, 1));
            }
        }
    }
    let of = |(c, n): &(&bimowl_lint::Clash, usize)| {
        let mut d = clash_warning(p, g, origins, c);
        if *n > 1 {
            d.message = format!("{} (×{n})", d.message);
        }
        d
    };
    rows.iter().map(of).collect()
}

fn clash_lines(
    p: &bimowl_core::model::Project,
    g: &bimowl_geom::Geometry,
    origins: &[(String, u32, u32)],
    found: &[bimowl_lint::Clash],
) -> Vec<String> {
    let all = clash_warnings(p, g, origins, found);
    let first = all.iter().take(CLASH_LIST);
    let mut v: Vec<String> = first.map(|d| d.to_string()).collect();
    if all.len() > CLASH_LIST {
        let more = all.len() - CLASH_LIST;
        v.push(format!("... {more} more (clash --json lists all)"));
    }
    v
}

fn clash(path: &str, json: bool) -> ExitCode {
    let start = std::time::Instant::now();
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    let g = loaded.geometry(p);
    let found = bimowl_lint::clashes(p, &g);
    let ms = start.elapsed().as_secs_f64() * 1000.0;
    let id = |i: usize| p.elements[i].id().to_string();
    let mut pairs: std::collections::BTreeMap<(String, String), (usize, f64)> =
        std::collections::BTreeMap::new();
    for c in &found {
        let mut k = [
            p.elements[c.a].kind().as_str(),
            p.elements[c.b].kind().as_str(),
        ];
        k.sort();
        let e = pairs
            .entry((k[0].to_string(), k[1].to_string()))
            .or_default();
        e.0 += 1;
        e.1 += c.volume;
    }
    let total: f64 = found.iter().map(|c| c.volume).sum();
    if json {
        let list: Vec<String> = found
            .iter()
            .map(|c| {
                let (f, l, col) = &loaded.origins[c.a];
                format!(
                    "{{\"a\":\"{}\",\"b\":\"{}\",\"volume_m3\":{},\"at\":\"{f}:{l}:{col}\"}}",
                    id(c.a),
                    id(c.b),
                    bimowl_qto::fmt3(c.volume)
                )
            })
            .collect();
        println!(
            "{{\"elements\":{},\"clashes\":{},\"volume_m3\":{},\"list\":[{}]}}",
            p.elements.len(),
            found.len(),
            bimowl_qto::fmt3(total),
            list.join(",")
        );
    } else {
        for ((a, b), (n, v)) in &pairs {
            println!("{a}-{b}: {n} clashes, {} m3", bimowl_qto::fmt3(*v));
        }
        for l in clash_lines(p, &g, &loaded.origins, &found) {
            println!("{l}");
        }
        println!(
            "clash: {} elements, {} clashes, {} m3 overlap ({ms:.0} ms)",
            p.elements.len(),
            found.len(),
            bimowl_qto::fmt3(total)
        );
    }
    if found.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

/// Rows of `structure --loads` without `--json`.
const FEET: usize = 12;

/// Load take-down: the heaviest feet on the ground; `--json` has every column and bearing wall.
fn loads(path: &str, json: bool) -> ExitCode {
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    let g = loaded.geometry(p);
    let t = bimowl_structure::take_down(p, &g);
    let id = |f: &bimowl_structure::Foot| p.elements[f.element].id().to_string();
    if json {
        let w = |w: &bimowl_structure::Weight| {
            format!(
                "\"own\":{:.1},\"dead\":{:.1},\"live\":{:.1}",
                w.own, w.dead, w.live
            )
        };
        let feet: Vec<String> = t
            .feet
            .iter()
            .map(|f| {
                format!(
                    "{{\"id\":\"{}\",\"area_m2\":{:.2},\"area_above_m2\":{:.2},{},\"on_ground\":{}}}",
                    id(f),
                    f.area,
                    f.area_above,
                    w(&f.load),
                    f.on_ground
                )
            })
            .collect();
        println!(
            "{{\"unit\":\"kN\",\"total\":{{{}}},\"lost\":{{{}}},\"feet\":[{}]}}",
            w(&t.total),
            w(&t.lost),
            feet.join(",")
        );
        return ExitCode::SUCCESS;
    }
    println!("loads in kN, unfactored, for pre-sizing only (not a structural check)");
    let mut feet: Vec<&bimowl_structure::Foot> = t.feet.iter().filter(|f| f.on_ground).collect();
    if feet.is_empty() {
        println!("structure: no columns or bearing walls yet");
        return ExitCode::SUCCESS;
    }
    feet.sort_by(|a, b| b.load.sum().total_cmp(&a.load.sum()));
    println!(
        "  {:<28} {:>9} {:>9} {:>9} {:>9} {:>9}",
        "foot on the ground", "floor m2", "own", "dead", "live", "sum"
    );
    let row = |name: &str, area: f64, w: &bimowl_structure::Weight| {
        println!(
            "  {name:<28} {area:>9.1} {:>9.0} {:>9.0} {:>9.0} {:>9.0}",
            w.own,
            w.dead,
            w.live,
            w.sum()
        );
    };
    for f in feet.iter().take(FEET) {
        row(&id(f), f.area_above, &f.load);
    }
    if feet.len() > FEET {
        println!("  ... {} more (--json lists all)", feet.len() - FEET);
    }
    let area = feet.iter().map(|f| f.area_above).sum();
    row("all", area, &t.total);
    if t.lost.sum() > 0.5 {
        println!("note: {:.0} kN have nothing below them", t.lost.sum());
    }
    if !t.bare.is_empty() {
        let list: Vec<String> = t
            .bare
            .iter()
            .map(|(u, a)| format!("{} {a:.0} m2", if u.is_empty() { "no space" } else { u }))
            .collect();
        println!(
            "note: no `load` line for {}\n  hint: load {} live <kN/m2> dead <kN/m2>",
            list.join(", "),
            t.bare.keys().find(|u| !u.is_empty()).map_or("*", |u| u)
        );
    }
    if !t.unknown.is_empty() {
        let list: Vec<String> = t.unknown.iter().map(|w| format!("\"{w}\"")).collect();
        println!(
            "note: no density for material {}\n  hint: type … density <kg/m3>",
            list.join(", ")
        );
    }
    ExitCode::SUCCESS
}

/// What everything rests on: counts, then the gaps; `--json` has every element.
fn structure(path: &str, json: bool) -> ExitCode {
    use bimowl_core::model::Kind;
    use bimowl_structure::{On, type_name};
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    let g = loaded.geometry(p);
    let way = bimowl_structure::path(p, &g);
    let checked =
        bimowl_structure::check(p, &g, &way, &bimowl_structure::take_down_on(p, &g, &way));
    let gaps = bimowl_structure::warnings_on(p, &way, &checked, &loaded.origins);
    if json {
        let on = |on: &[On]| {
            let names: Vec<String> = on
                .iter()
                .map(|x| match x {
                    On::Ground => "\"ground\"".to_string(),
                    On::Element(i) => format!("\"{}\"", p.elements[*i].id()),
                })
                .collect();
            format!("[{}]", names.join(","))
        };
        let one = |(i, x): &(usize, Vec<On>)| {
            format!("{{\"id\":\"{}\",\"on\":{}}}", p.elements[*i].id(), on(x))
        };
        let columns: Vec<String> = way.columns.iter().map(one).collect();
        let walls: Vec<String> = way.walls.iter().map(one).collect();
        let slabs: Vec<String> = way
            .slabs
            .iter()
            .map(|s| one(&(s.slab, s.on.clone())))
            .collect();
        let beams: Vec<String> = way
            .beams
            .iter()
            .map(|(i, [a, b])| {
                format!(
                    "{{\"id\":\"{}\",\"start\":{},\"end\":{}}}",
                    p.elements[*i].id(),
                    on(a),
                    on(b)
                )
            })
            .collect();
        let sized: Vec<String> = checked
            .iter()
            .map(|c| {
                format!(
                    "{{\"id\":\"{}\",\"measure\":\"{}\",\"value\":{:.2},\"min\":{},\"max\":{}}}",
                    p.elements[c.element].id(),
                    c.measure,
                    c.value,
                    c.min,
                    // no `rule footing pressure` in the model
                    if c.max.is_finite() {
                        c.max.to_string()
                    } else {
                        "null".into()
                    }
                )
            })
            .collect();
        println!(
            "{{\"columns\":[{}],\"walls\":[{}],\"beams\":[{}],\"slabs\":[{}],\"presizing\":[{}],\"warnings\":{}}}",
            columns.join(","),
            walls.join(","),
            beams.join(","),
            slabs.join(","),
            sized.join(","),
            gaps.len()
        );
    } else {
        // counted by the first thing something rests on
        let count = |name: &str, all: &mut dyn Iterator<Item = &Vec<On>>| {
            let (mut n, mut by) = (0, std::collections::BTreeMap::<&str, usize>::new());
            for on in all {
                n += 1;
                let what = match on.first() {
                    None => "nothing",
                    Some(On::Ground) => "the ground",
                    Some(On::Element(i)) => match p.elements[*i].kind() {
                        Kind::Column => "columns",
                        Kind::Wall => "walls",
                        _ => "beams",
                    },
                };
                *by.entry(what).or_default() += 1;
            }
            if n > 0 {
                let by: Vec<String> = by.iter().map(|(k, v)| format!("{v} on {k}")).collect();
                println!("  {name:<14} {n:>5}: {}", by.join(", "));
            }
        };
        println!("load path (geometry only, not a structural check)");
        count("columns", &mut way.columns.iter().map(|x| &x.1));
        count("bearing walls", &mut way.walls.iter().map(|x| &x.1));
        count("beam ends", &mut way.beams.iter().flat_map(|x| &x.1));
        let on_ground = |s: &&bimowl_structure::SlabPath| s.on.first() == Some(&On::Ground);
        let grounded = way.slabs.iter().filter(on_ground).count();
        let held = |s: &&bimowl_structure::SlabPath| !on_ground(s) && !s.on.is_empty();
        println!(
            "  {:<14} {:>5}: {grounded} on the ground, {} carried, {} on nothing",
            "slabs",
            way.slabs.len(),
            way.slabs.iter().filter(held).count(),
            way.slabs.iter().filter(|s| s.on.is_empty()).count()
        );
        let worst = bimowl_structure::worst(p, &checked);
        if !worst.is_empty() {
            println!("pre-sizing, the hardest-worked member of each type (rules of thumb)");
        }
        for ((kind, name, measure), c) in &worst {
            println!(
                "  {:<14} {:>5}: {} {}{}",
                format!("{kind} {name}"),
                checked
                    .iter()
                    .filter(|x| x.measure == *measure && type_name(p, x.element) == (*kind, *name))
                    .count(),
                measure,
                bimowl_structure::shown(c),
                match (*kind, c.max.is_finite()) {
                    _ if *measure == "slope" => format!(" %, rule {}..{}", c.min, c.max),
                    _ if *measure == "punching" => format!(" N/mm2, rule {}..{}", c.min, c.max),
                    (Kind::Footing, true) => format!(" kN/m2, rule {}..{}", c.min, c.max),
                    (_, true) => format!(", rule {}..{}", c.min, c.max),
                    _ => " kN/m2; say what the soil takes: rule footing pressure max 200".into(),
                }
            );
        }
        for d in &gaps {
            println!("{d}");
        }
        match (way.columns.is_empty() && way.walls.is_empty(), gaps.len()) {
            (true, _) => println!("structure: no columns or bearing walls yet"),
            (_, 0) => println!("structure: no warnings"),
            (_, n) => println!("structure: {n} warnings"),
        }
    }
    if gaps.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

/// The sections of docs/FORMS.md: a topic and its text.
fn topics() -> Vec<(&'static str, &'static str)> {
    let all = include_str!("../../../docs/FORMS.md")
        .split("\n## ")
        .skip(1);
    all.filter_map(|s| s.split_once('\n')).collect()
}

/// The longest way out of each level, alike storeys in one line; or of every room.
/// `bimowl people`: persons, lifts on a busy morning, stairs (docs/LANGUAGE.md, People).
fn people(path: &str, json: bool) -> ExitCode {
    use bimowl_lint::people as crowd;
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    let g = loaded.geometry(p);
    let t = crowd::traffic(p, &g);
    let peak = t.peak(p);
    if json {
        let list = |v: Vec<String>| v.join(",");
        let levels = t.crowds.iter().filter(|c| c.persons > 0.0);
        let levels = levels.map(|c| format!("\"{}\":{:.0}", c.level, c.persons));
        let lifts = t.groups.iter().map(|x| {
            format!(
                "{{\"shaft\":\"{}\",\"type\":\"{}\",\"cars\":{},\"stops\":{},\"rise\":{:.0},\"interval\":{:.1},\"carries\":{:.1}}}",
                x.name, x.lift_type, x.cars, x.stops, x.rise, x.interval(),
                if x.trip > 0.0 { x.carries(p) } else { 0.0 }
            )
        });
        let stairs = t.walks.iter().map(|w| {
            format!(
                "{{\"stair\":\"{}\",\"storeys\":{},\"rise\":{:.0},\"steps\":{}}}",
                w.name, w.storeys, w.rise, w.steps
            )
        });
        println!(
            "{{\"ground\":\"{}\",\"levels\":{{{}}},\"above\":{:.0},\"lifts\":[{}],\"peak\":{},\"stairs\":[{}],\"press\":{}}}",
            t.ground,
            list(levels.collect()),
            t.above(),
            list(lifts.collect()),
            peak.map_or("null".into(), |v| format!("{v:.1}")),
            list(stairs.collect()),
            t.press.as_ref().map_or("null".into(), |x| format!(
                "{{\"level\":\"{}\",\"persons\":{:.0},\"width\":{:.0},\"per_m\":{:.0}}}",
                x.level,
                x.persons,
                x.width,
                x.by_metre()
            ))
        );
        return ExitCode::SUCCESS;
    }
    let m = |mm: f64| format!("{:.1}", mm / 1000.0);
    if p.people.is_empty() {
        println!("people: not said; write e.g. people 10 m2 for office");
    } else {
        let mut lines: Vec<(&str, &str, String)> = Vec::new();
        for c in &t.crowds {
            let text = format!("{:.0}", c.persons);
            match lines.last_mut() {
                Some((_, last, n)) if *n == text => *last = &c.level,
                _ => lines.push((&c.level, &c.level, text)),
            }
        }
        let lines = lines.iter().filter(|l| l.2 != "0");
        let each: Vec<String> = lines
            .map(|(a, b, n)| match a == b {
                true => format!("{a} {n}"),
                false => format!("{a}..{b} {n} each"),
            })
            .collect();
        println!(
            "people: {:.0} over {}; {}",
            t.above(),
            t.ground,
            each.join(", ")
        );
        let mut none: Vec<&str> = (t.crowds.iter())
            .flat_map(|c| c.uncounted.iter().map(String::as_str))
            .collect();
        none.sort_unstable();
        none.dedup();
        if !none.is_empty() {
            println!("not counted: {}", none.join(", "));
        }
    }
    for x in &t.groups {
        let ty = p.types.lift.get(&x.lift_type);
        let (persons, speed) = ty.map_or((0, 0.0), |t| (t.persons, t.speed));
        println!(
            "lift {}: {} x {} ({persons} persons, {speed} m/s), {} stops, {} m",
            x.name,
            x.cars,
            x.lift_type,
            x.stops,
            m(x.rise)
        );
        if x.trip > 0.0 {
            println!(
                "  morning: a round of {:.0} s, a car every {:.0} s, {:.0} persons up in 5 minutes",
                x.trip,
                x.interval(),
                x.carries(p)
            );
        }
    }
    if let Some(v) = peak {
        println!(
            "all lifts: {v:.1} % of the people over {} in 5 minutes, shared as well as the stops allow",
            t.ground
        );
    }
    for w in &t.walks {
        println!(
            "stair {}: up {} storeys, {} m, {} steps",
            w.name,
            w.storeys,
            m(w.rise),
            w.steps
        );
    }
    if let Some(x) = &t.press {
        println!(
            "stairs: {:.0} persons on {} for {} m of stair down from it, {:.0} a metre: the fullest floor, one floor at a time",
            x.persons,
            x.level,
            m(x.width),
            x.by_metre()
        );
    }
    if !t.groups.is_empty() {
        println!(
            "assumed: all start at {}, cars {:.0} % full, {} s for a door and {} s a person; no simulation",
            t.ground,
            crowd::FULL * 100.0,
            crowd::DOORS,
            crowd::STEP
        );
    } else if let Some(w) = t.walks.iter().map(|w| w.storeys).max() {
        println!("no lift: everybody walks, storeys: {w}");
    }
    ExitCode::SUCCESS
}

fn ways(path: &str, rooms: bool, json: bool) -> ExitCode {
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    let g = loaded.geometry(p);
    let all = bimowl_lint::ways(p, &g);
    let m = |mm: f64| format!("{:.1}", mm / 1000.0);
    if json {
        let rows = all.iter().map(|w| {
            let id = p.elements[w.room].id();
            let far = w.far.as_ref().map_or("null".into(), |(far, at, to)| {
                let (x, y) = (at.x.round(), at.y.round());
                format!("{{\"mm\":{far:.0},\"from\":[{x},{y}],\"to\":\"{to}\"}}")
            });
            format!("{{\"room\":\"{id}\",\"way\":{far},\"exits\":{}}}", w.exits)
        });
        println!("[{}]", rows.collect::<Vec<_>>().join(","));
        return ExitCode::SUCCESS;
    }
    if rooms {
        for w in &all {
            let id = p.elements[w.room].id();
            match &w.far {
                Some((far, _, to)) => println!("{id}  {} m to {to}, exits: {}", m(*far), w.exits),
                None => println!("{id}  no way out found"),
            }
        }
        return ExitCode::SUCCESS;
    }
    let mut lines: Vec<(&str, &str, String)> = Vec::new();
    for l in &p.levels {
        let here = || all.iter().filter(|w| p.elements[w.room].level == l.name);
        let n = here().count();
        if n == 0 {
            continue;
        }
        let far = |w: &bimowl_lint::Way| w.far.as_ref().map_or(0.0, |f| f.0);
        let most = here().max_by(|a, b| far(a).total_cmp(&far(b)).then(b.room.cmp(&a.room)));
        let mut text = match most.and_then(|w| Some((w, w.far.as_ref()?))) {
            Some((w, (d, _, to))) => {
                let name = &p.elements[w.room].name;
                format!(
                    "{n} rooms, longest {} m: {name} to {to}, exits: {}",
                    m(*d),
                    w.exits
                )
            }
            None => format!("{n} rooms"),
        };
        let lost = here().filter(|w| w.far.is_none()).count();
        if lost > 0 {
            text += &format!("; no way out found from {lost}");
        }
        match lines.last_mut() {
            Some((_, last, t)) if *t == text => *last = &l.name,
            _ => lines.push((&l.name, &l.name, text)),
        }
    }
    for (a, b, text) in &lines {
        match a == b {
            true => println!("{a}: {text}"),
            false => println!("{a}..{b}: {text}"),
        }
    }
    println!("walked lengths, round walls and holes; no check of escape routes (docs/RULES.md)");
    ExitCode::SUCCESS
}

/// The packs of limits, or one as it is written.
fn rules(name: Option<&String>) -> ExitCode {
    let packs = bimowl_core::model::PACKS;
    let known: Vec<&str> = packs.iter().map(|p| p.name).collect();
    let known = known.join(", ");
    let Some(name) = name else {
        println!("packs: {known}\n  hint: bimowl rules tr");
        return ExitCode::SUCCESS;
    };
    match packs.iter().find(|p| p.name == name) {
        Some(p) => {
            println!("{}", p.text.trim_end());
            ExitCode::SUCCESS
        }
        None => {
            println!("bimowl rules: no pack \"{name}\"\n  hint: packs: {known}");
            ExitCode::from(1)
        }
    }
}

/// The styles, what each sets and where; the looks that are known by name; the usual size of every piece.
fn styles() {
    use bimowl_core::model::{PIECES, style};
    println!(
        "`style <name>` once per model; `look`, `finish` and `style <name>: sofa moss` go before it. What each sets:"
    );
    for s in style::styles() {
        let sets: Vec<String> = s.sets.iter().map(|(a, b)| format!("{a} {b}")).collect();
        println!("  {}: {}", s.name, sets.join(", "));
    }
    println!(
        "Floors and walls: in {}; tiles in {}.\nBare stay all others, such as corridor, lobby, stair, utility, store: `finish corridor floor stone walls plaster`.",
        style::DRY.join(", "),
        style::WET.join(", ")
    );
    let sizes = PIECES.map(|(n, [w, d, h])| format!("{n} {w}x{d}x{h}"));
    println!(
        "Furniture without a `type piece`, width x depth x height: {}.",
        sizes.join(", ")
    );
}

/// Statement forms of one topic.
fn forms(asked: &[&str]) -> ExitCode {
    let all = topics();
    let known: Vec<&str> = all.iter().map(|t| t.0).collect();
    let known = known.join(", ");
    if asked.is_empty() {
        println!(
            "topics: {known}\nlists: styles (all styles, their looks, sizes of furniture)\n  hint: bimowl forms services interiors, as many as you need"
        );
        return ExitCode::SUCCESS;
    }
    let mut code = ExitCode::SUCCESS;
    let words = asked.iter().flat_map(|a| a.split([' ', ',']));
    let mut said: Vec<&str> = Vec::new();
    for word in words.filter(|w| !w.is_empty()) {
        // what else one may call them
        let topic = match word {
            "home" | "board" | "sales" | "catalogue" => "homes",
            "energy" | "insulation" | "warmth" | "thermal" | "conducts" | "lambda" => "heat",
            "stair" | "flight" | "landing" | "guard" | "railing" | "treads" | "strings" => "stairs",
            "door" | "doors" | "slide" | "sliding" | "facades" | "look" | "looks" | "facade"
            | "cladding" | "boards" | "panels" | "joints" | "walls" | "wall" | "slab" | "slabs"
            | "floors" | "layer" | "stud" | "studs" | "partition" | "partitions" | "material"
            | "materials" => "layers",
            "radiator" | "radiators" | "heating" | "boiler" | "water" | "plumbing" | "pipes"
            | "pipe" | "waste" | "meter" | "manifold" | "damp" | "mould" | "cooling" | "warm"
            | "year" | "bridges" => "heat",
            "ceiling" | "border" | "cove" | "strip" | "drop" => "ceilings",
            "points" | "finish" | "finishes" | "circuits" | "electricity" | "fuseboard"
            | "socket" | "sockets" | "power" | "circuit" | "cable" | "rooms" | "room"
            | "electric" => "interiors",
            "co2" | "epd" | "price" | "prices" | "cost" | "book" => "carbon",
            "bearing" | "carry" | "carries" | "load" | "loads" | "beam" | "beams" | "column"
            | "columns" | "span" | "timber" | "wood" | "frame" => "structure",
            "lights" | "lamp" | "lamps" | "lux" => "light",
            "ventilation" | "extract" | "supply" | "fan" | "fans" | "ahu" | "air-unit" => "air",
            "shaft" | "shafts" | "duct" | "ducts" => "services",
            "parking" | "car" | "bays" | "bay" | "ramp" | "ramps" | "garage" => "cars",
            "wheelchair" | "wheelchairs" | "wheels" | "accessible" | "accessibility" | "chairs"
            | "chair" | "barrier" => "access",
            "lift" | "core" | "elevator" | "elevators" => "lifts",
            "ratio" | "area" | "trees" | "pit" | "earth" | "units" | "shares" => "areas",
            "roof" | "dormer" | "dormers" | "attic" | "gutter" | "drain" => "roofs",
            "furnish" | "piece" | "pieces" => "furniture",
            "style" | "colours" | "colors" => "styles",
            "paving" | "plot" | "garden" | "sun" | "shot" | "shots" => "site",
            "terrace" | "pool" | "hedge" | "hedges" | "fence" | "bed" | "beds" | "parasol"
            | "lounger" | "gate" | "plant" | "plants" | "planting" => "site",
            "drawings" | "draw" | "section" | "sections" | "title" | "language" => "sheets",
            t => t,
        };
        // a page is said once, whatever words lead to it
        if said.contains(&topic) {
            continue;
        }
        if !said.is_empty() {
            println!();
        }
        said.push(topic);
        match all.iter().find(|t| t.0 == topic) {
            Some(t) => println!("{}", t.1.trim_end()),
            None if topic == "styles" => styles(),
            None => {
                println!("bimowl forms: no topic \"{topic}\"\n  hint: topics: {known}");
                code = ExitCode::from(1);
            }
        }
    }
    code
}

/// What the help says of one command; `None`: there is no such command.
fn help_of(command: &str) -> Option<String> {
    let mut out: Vec<&str> = Vec::new();
    let mut own = false;
    for l in USAGE.lines() {
        let head = l.starts_with("  ") && !l.starts_with("   ");
        if head || !l.starts_with(' ') {
            own = head && l.split_whitespace().next() == Some(command);
        }
        if own {
            out.push(l);
        }
    }
    (!out.is_empty()).then(|| out.join("\n"))
}

/// Which shaft each room is on, per medium, then the warnings; `--json` has every room.
/// The lowest room of each level: level, height, and what is over it.
type Lowest = (String, bimowl_services::Clear, String);

fn lowest(p: &bimowl_core::model::Project, all: &[bimowl_services::Clear]) -> Vec<Lowest> {
    use bimowl_services::Top;
    let mut out = Vec::new();
    for l in &p.levels {
        let on = all.iter().filter(|c| p.elements[c.room].level == l.name);
        let Some(c) = on.min_by(|a, b| a.height.total_cmp(&b.height)) else {
            continue;
        };
        let e = |i: usize| format!("{} {}", p.elements[i].kind(), p.elements[i].name);
        let what = match c.top {
            Top::Ceiling => format!("the ceiling of {}", e(c.room)),
            Top::Run(i) => format!("{} in {}", e(i), e(c.room)),
            Top::Slab => format!("the slab over {}", e(c.room)),
        };
        out.push((l.name.clone(), *c, what));
    }
    out
}

/// Levels that say the same share a line.
/// What the rooms take, by shaft and by run type, if `demand` lines say it.
fn print_loads(
    p: &bimowl_core::model::Project,
    g: &bimowl_geom::Geometry,
    rooms: &[bimowl_services::Room],
) {
    use bimowl_services::{carried, flows, say, takes};
    let takes = takes(p, g);
    if takes.is_empty() {
        return;
    }
    let with = |v: f64, medium: &str| match bimowl_core::model::unit(medium) {
        Some(u) => format!("{} {u}", say(v)),
        None => say(v),
    };
    println!("what the rooms take (all at once, by the `demand` lines)");
    for (shaft, medium, levels) in carried(p, rooms, &takes) {
        let sum: f64 = levels.iter().map(|l| l.1).sum();
        let mut rows: Vec<(String, Vec<&str>)> = Vec::new();
        for (level, v) in &levels {
            let v = say(*v);
            match rows.iter_mut().find(|r| r.0 == v) {
                Some(r) => r.1.push(level),
                None => rows.push((v, vec![level])),
            }
        }
        let each = |(v, on): &(String, Vec<&str>)| format!("{v} on {}", p.level_ranges(on));
        let rows: Vec<String> = rows.iter().map(each).collect();
        let (name, sum) = (&p.shafts[shaft].name, with(sum, &medium));
        println!("  {name}: {medium} {sum} ({})", rows.join(", "));
    }
    let mut counted: Vec<(&str, f64)> = Vec::new();
    for t in &takes {
        if bimowl_core::model::unit(&t.of).is_some() {
            continue;
        }
        match counted.iter_mut().find(|c| c.0 == t.of) {
            Some(c) => c.1 += t.amount,
            None => counted.push((&t.of, t.amount)),
        }
    }
    for (what, n) in counted {
        println!("  {what}: {}", say(n));
    }
    // of each type the run with the most in it
    let mut most: Vec<(&bimowl_core::model::Run, bimowl_services::Flow, usize)> = Vec::new();
    for f in flows(p, g, &takes) {
        let bimowl_core::model::ElementData::Run(r) = &p.elements[f.run].data else {
            continue;
        };
        let same = |m: &&mut (&bimowl_core::model::Run, bimowl_services::Flow, usize)| {
            m.0.kind == r.kind && m.0.run_type == r.run_type
        };
        match most.iter_mut().find(same) {
            Some(m) => {
                m.2 += 1;
                if f.amount > m.1.amount {
                    m.1 = f;
                }
            }
            None => most.push((r, f, 1)),
        }
    }
    for (r, f, n) in &most {
        let t = p.types.run.get(&(r.kind, r.run_type.clone()));
        let medium = t.map_or("", |t| t.medium.as_str());
        let speed = match (f.speed, f.max) {
            (Some(v), Some(m)) => format!(", {v:.1} m/s of {m}"),
            (Some(v), None) => format!(", {v:.1} m/s"),
            _ => String::new(),
        };
        println!(
            "  {} {} ({n}): most {} in {}{speed}",
            r.kind,
            r.run_type,
            with(f.amount, medium),
            p.elements[f.run].id()
        );
    }
}

fn print_clear(p: &bimowl_core::model::Project, all: &[Lowest]) {
    let mut rows: Vec<(String, Vec<&str>)> = Vec::new();
    for (level, c, what) in all {
        let text = format!("{:.0} mm under {what}", c.height);
        match rows.iter_mut().find(|r| r.0 == text) {
            Some(r) => r.1.push(level),
            None => rows.push((text, vec![level])),
        }
    }
    if !rows.is_empty() {
        println!("lowest clear height (beams not counted)");
    }
    for (text, levels) in rows {
        println!("  {}: {text}", p.level_ranges(&levels));
    }
}

fn print_holes(all: &[bimowl_services::Holes]) {
    if !all.is_empty() {
        println!("holes for ducts, pipes and trays (cut and taken off by themselves)");
    }
    for h in all {
        let what = if h.bearing { "bearing wall" } else { "wall" };
        println!(
            "  {what} {}: {}, {} m2",
            h.wall_type,
            h.count,
            bimowl_qto::fmt3(h.area)
        );
    }
}

fn services(path: &str, json: bool) -> ExitCode {
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    let g = loaded.geometry(p);
    let rooms = bimowl_services::rooms(p, &g);
    let mut found = bimowl_services::warnings_on(p, &rooms, &loaded.origins);
    found.extend(bimowl_services::run_warnings(p, &g, &loaded.origins));
    let clear = lowest(p, &bimowl_services::clear(p, &g));
    let holes = bimowl_services::holes(p, &g);
    let id = |i: usize| p.elements[i].id().to_string();
    let done = match found.is_empty() {
        true => ExitCode::SUCCESS,
        false => ExitCode::from(1),
    };
    if json {
        let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
        let quoted = |v: &[String]| {
            let v: Vec<String> = v.iter().map(|m| format!("\"{}\"", esc(m))).collect();
            v.join(",")
        };
        let shafts = p.shafts.iter().map(|s| {
            let (name, media, levels) = (esc(&s.name), quoted(&s.media), quoted(&s.levels));
            format!("{{\"name\":\"{name}\",\"media\":[{media}],\"levels\":[{levels}]}}")
        });
        let shafts: Vec<String> = shafts.collect();
        let link = |l: &bimowl_services::Link| {
            let (shaft, d) = match l.shaft {
                Some((s, d)) => (format!("\"{}\"", esc(&p.shafts[s].name)), format!("{d:.0}")),
                None => ("null".into(), "null".into()),
            };
            let max = l.max.map_or("null".into(), |m| format!("{m:.0}"));
            let medium = esc(&l.medium);
            format!(
                "{{\"medium\":\"{medium}\",\"shaft\":{shaft},\"distance_mm\":{d},\"max_mm\":{max}}}"
            )
        };
        let rooms = rooms.iter().map(|r| {
            let links: Vec<String> = r.links.iter().map(link).collect();
            let over = r
                .over
                .map_or("null".into(), |i| format!("\"{}\"", esc(&id(i))));
            format!(
                "{{\"id\":\"{}\",\"needs\":[{}],\"wet\":{},\"wet_below\":{},\"over\":{over}}}",
                esc(&id(r.element)),
                links.join(","),
                r.wet,
                !r.unstacked
            )
        });
        let rooms: Vec<String> = rooms.collect();
        let clear: Vec<String> = clear
            .iter()
            .map(|(level, c, what)| {
                format!(
                    "{{\"level\":\"{}\",\"clear_mm\":{:.0},\"under\":\"{}\",\"room\":\"{}\"}}",
                    esc(level),
                    c.height,
                    esc(what),
                    esc(&id(c.room))
                )
            })
            .collect();
        let holes: Vec<String> = holes
            .iter()
            .map(|h| {
                format!(
                    "{{\"wall_type\":\"{}\",\"bearing\":{},\"count\":{},\"area_m2\":{}}}",
                    esc(&h.wall_type),
                    h.bearing,
                    h.count,
                    bimowl_qto::fmt3(h.area)
                )
            })
            .collect();
        let takes = bimowl_services::takes(p, &g);
        let list = bimowl_services::rooms(p, &g);
        let mut loads = Vec::new();
        for (shaft, medium, levels) in bimowl_services::carried(p, &list, &takes) {
            for (level, v) in levels {
                let (name, medium, level) = (esc(&p.shafts[shaft].name), esc(&medium), esc(&level));
                loads.push(format!(
                    "{{\"shaft\":\"{name}\",\"medium\":\"{medium}\",\"level\":\"{level}\",\"amount\":{v:.3}}}"
                ));
            }
        }
        let runs = bimowl_services::flows(p, &g, &takes).into_iter().map(|f| {
            let n = |v: Option<f64>| v.map_or("null".into(), |v| format!("{v:.3}"));
            let (run, speed, max) = (esc(&id(f.run)), n(f.speed), n(f.max));
            format!(
                "{{\"run\":\"{run}\",\"amount\":{:.3},\"speed_m_s\":{speed},\"max_m_s\":{max}}}",
                f.amount
            )
        });
        let runs: Vec<String> = runs.collect();
        println!(
            "{{\"shafts\":[{}],\"rooms\":[{}],\"loads\":[{}],\"runs\":[{}],\"clear\":[{}],\"holes\":[{}],\"warnings\":{}}}",
            shafts.join(","),
            rooms.join(","),
            loads.join(","),
            runs.join(","),
            clear.join(","),
            holes.join(","),
            found.len()
        );
        return done;
    }
    if p.services.needs.is_empty() {
        let nets = bimowl_pipes::water(p, &g);
        let waste = nets.iter().any(|n| n.medium == bimowl_pipes::Medium::Waste);
        match waste {
            // pipes are found from the taps, `needs` is for what has none
            true => println!(
                "services: every tap has its pipes, the drains to their shafts too: bimowl heat <file|dir> --pipes"
            ),
            false => println!("services: no `needs` line yet, e.g. needs bath, wc water, drain"),
        }
        print_clear(p, &clear);
        print_holes(&holes);
        for d in bimowl_core::resolve::finish_diags(found.clone()) {
            println!("{d}");
        }
        return done;
    }
    // `12 rooms on L01..L06`
    let some = |v: &[usize]| {
        let mut levels: Vec<&str> = v.iter().map(|i| p.elements[*i].level.as_str()).collect();
        levels.dedup();
        let n = v.len();
        let word = if n == 1 { "room" } else { "rooms" };
        format!("{n} {word} on {}", p.level_ranges(&levels))
    };
    let mut media: Vec<&str> = Vec::new();
    let needed = rooms.iter().flat_map(|r| &r.links).map(|l| &l.medium);
    for m in needed.chain(p.shafts.iter().flat_map(|s| &s.media)) {
        if !media.contains(&m.as_str()) {
            media.push(m);
        }
    }
    println!("shafts and the rooms on them (straight distance in plan, edge to edge; no sizing)");
    // media that share shafts and rooms share their rows
    let mut rows: Vec<(Vec<&str>, Vec<String>)> = Vec::new();
    for m in media {
        let links: Vec<(usize, Option<(usize, f64)>)> = rooms
            .iter()
            .filter_map(|r| {
                let l = r.links.iter().find(|l| l.medium == m)?;
                Some((r.element, l.shaft))
            })
            .collect();
        let mut lines = Vec::new();
        for (k, s) in p.shafts.iter().enumerate() {
            if !s.media.iter().any(|x| x == m) {
                continue;
            }
            let on: Vec<(usize, f64)> = links
                .iter()
                .filter_map(|(e, l)| l.filter(|l| l.0 == k).map(|l| (*e, l.1)))
                .collect();
            let far = on.iter().fold(None, |a: Option<&(usize, f64)>, b| {
                a.filter(|a| a.1 >= b.1).or(Some(b))
            });
            let what = match far {
                None => "no room".to_string(),
                Some((e, d)) => {
                    let all: Vec<usize> = on.iter().map(|x| x.0).collect();
                    format!("{}, farthest {d:.0} mm ({})", some(&all), id(*e))
                }
            };
            lines.push(format!("{}: {what}", s.name));
        }
        let none = links.iter().filter(|l| l.1.is_none());
        let none: Vec<usize> = none.map(|l| l.0).collect();
        if let Some(first) = none.first() {
            lines.push(format!("no shaft: {}, first {}", some(&none), id(*first)));
        }
        match rows.iter_mut().find(|r| r.1 == lines) {
            Some(r) => r.0.push(m),
            None => rows.push((vec![m], lines)),
        }
    }
    for (media, lines) in &rows {
        println!("  {}", media.join(", "));
        for l in lines {
            println!("    {l}");
        }
    }
    let wet = rooms.iter().filter(|r| r.wet).count();
    let loose: Vec<usize> = rooms
        .iter()
        .filter(|r| r.unstacked)
        .map(|r| r.element)
        .collect();
    if wet > 0 {
        match loose.first() {
            None => println!("wet rooms: {wet}, each over another down to the lowest"),
            Some(i) => println!(
                "wet rooms: {wet}; nothing wet under {}, first {}",
                some(&loose),
                id(*i)
            ),
        }
    }
    print_loads(p, &g, &rooms);
    print_clear(p, &clear);
    print_holes(&holes);
    for d in bimowl_core::resolve::finish_diags(found.clone()) {
        println!("{d}");
    }
    match found.len() {
        0 => println!("services: no warnings"),
        1 => println!("services: 1 warning"),
        n => println!("services: {n} warnings"),
    }
    done
}

fn mcp(root: &str) -> ExitCode {
    let Ok(exe) = std::env::current_exe() else {
        eprintln!("bimowl mcp: cannot find the bimowl executable");
        return ExitCode::from(2);
    };
    if !std::path::Path::new(root).is_dir() {
        eprintln!("bimowl mcp: root \"{root}\" is not a directory");
        return ExitCode::from(2);
    }
    let run = |args: &[String]| -> (String, bool) {
        match std::process::Command::new(&exe)
            .args(args)
            .current_dir(root)
            .output()
        {
            Ok(o) => {
                let mut text = String::from_utf8_lossy(&o.stdout).into_owned();
                text.push_str(&String::from_utf8_lossy(&o.stderr));
                (text.trim_end().to_string(), o.status.success())
            }
            Err(e) => (format!("bimowl {}: {e}", args[0]), false),
        }
    };
    let host = bimowl_mcp::Host {
        run: &run,
        read: &|file| std::fs::read(std::path::Path::new(root).join(file)).ok(),
    };
    let stdin = std::io::stdin();
    match bimowl_mcp::serve(stdin.lock(), std::io::stdout().lock(), &host) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("bimowl mcp: {e}");
            ExitCode::from(1)
        }
    }
}

/// How many elements `show` lists, and `where` (whose ids follow one pattern).
/// Parking rows a failed requirement speaks about.
const LIST_ROWS: usize = 4;
const LIST: usize = 20;
const WHERE_LIST: usize = 5;

/// The block (`template …` / `override …`) a source line sits in, if it is indented.
fn block_of(file: &str, line: u32) -> Option<String> {
    let src = std::fs::read_to_string(file).ok()?;
    let lines: Vec<&str> = src.lines().collect();
    let i = (line as usize).checked_sub(1)?;
    if !lines.get(i)?.starts_with(' ') {
        return None;
    }
    lines[..i]
        .iter()
        .rev()
        .find(|l| !l.starts_with(' ') && !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| l.split('#').next().unwrap_or("").trim().to_string())
}

/// Why the rows hold fewer bays than they are long, for whoever is short of bays.
fn short_rows(p: &bimowl_core::model::Project, g: &bimowl_geom::Geometry) -> String {
    let short = bimowl_geom::parking::short(p, g);
    if short.is_empty() {
        return "  hint: no row loses a bay; add rows: along other axes, or back to back\n".into();
    }
    let mut out = String::new();
    for s in short.iter().take(LIST_ROWS) {
        let names: Vec<String> = s.taken_by.iter().take(3).map(|&j| name_on(g, j)).collect();
        let by = match (names.is_empty(), s.taken_by.len().saturating_sub(3)) {
            (true, _) => "the end of the floor".to_string(),
            (_, 0) => names.join(", "),
            (_, n) => format!("{} and {n} more", names.join(", ")),
        };
        out += &format!(
            "  hint: {} has {} of {} bays, the rest taken by {by}\n",
            g.items[s.row].id, s.bays, s.room
        );
    }
    // where a little more room would hold one bay more
    let lack = |s: &&bimowl_geom::parking::Short| s.width - (s.gap + 1.0) % s.width;
    let near = short.iter().min_by(|a, b| lack(a).total_cmp(&lack(b)));
    if let Some(s) = near.filter(|s| lack(s) <= s.width / 3.0) {
        let n = ((s.gap + 1.0) / s.width).floor() + 1.0;
        out += &format!(
            "  hint: the widest gap of {} is {:.0} mm, {n} bays need {:.0}; or `offset` the row to stand clear of the columns\n",
            g.items[s.row].id,
            s.gap,
            n * s.width
        );
    }
    out
}

/// `column A-2`: an item for a reader who knows its level.
fn name_on(g: &bimowl_geom::Geometry, i: usize) -> String {
    let id = g.items[i].id.to_string();
    id.splitn(3, '/').skip(1).collect::<Vec<_>>().join(" ")
}

/// What makes an element no plain box: a curve, a lean, a fall.
fn shape_of(p: &bimowl_core::model::Project, i: usize) -> Option<String> {
    use bimowl_core::model::{ElementData, Mm};
    let way = |x: Mm, y: Mm| {
        // a side when it is within 22.5 degrees of it, else the corner between two
        let (ns, ew) = (
            if y < 0.0 { "south" } else { "north" },
            if x < 0.0 { "west" } else { "east" },
        );
        match (x.abs() > 0.4142 * y.abs(), y.abs() > 0.4142 * x.abs()) {
            (true, true) => format!("{ns}-{ew}"),
            (true, false) => ew.to_string(),
            _ => ns.to_string(),
        }
    };
    let track = match &p.elements[i].data {
        ElementData::Wall(w) => p.wall_track(&w.path),
        ElementData::Railing(r) => p.wall_track(&r.path),
        ElementData::Beam(b) => p.beam_track(b),
        ElementData::Ramp(r) => p.ramp_track(r),
        ElementData::Column(c) => {
            let l = c.lean.x.hypotenuse(c.lean.y);
            return (l > 0.0).then(|| format!("leans {l:.0} mm {}", way(c.lean.x, c.lean.y)));
        }
        ElementData::Slab(s) => {
            let x = s.pitch.as_ref()?;
            if let Some(c) = x.curve {
                return Some(format!("roof: {c}"));
            }
            let to: Vec<&str> = x.to.iter().map(|t| t.name()).collect();
            return Some(format!("falls {} % {}", x.percent, to.join(" ")));
        }
        _ => None,
    }?;
    let arc = track.arc?;
    let m = track.at(track.length() / 2.0, 0.0).0;
    let (x, y) = (
        m.x - (track.a.x + track.b.x) / 2.0,
        m.y - (track.a.y + track.b.y) / 2.0,
    );
    Some(format!(
        "curved, bows {:.0} mm {}, radius {:.0} mm",
        x.hypotenuse(y),
        way(x, y),
        arc.radius()
    ))
}

/// A pipe nobody wrote, for `show`.
struct Found {
    id: String,
    kind: &'static str,
    ty: String,
    carries: &'static str,
    from: String,
    /// The boiler, the meter or the pipe it comes from.
    at: Option<usize>,
    /// Rooms it goes through or under, by name.
    rooms: Vec<String>,
}

/// The room of a level a place is in.
fn room_at(
    p: &bimowl_core::model::Project,
    g: &bimowl_geom::Geometry,
    level: &str,
    q: bimowl_core::model::Point2,
) -> Option<String> {
    let mut all = p.numbered_on(level).filter(|(i, e)| {
        let ring = g.items[*i].solids.first().map(|s| &s.profile);
        e.kind() == bimowl_core::model::Kind::Space
            && ring.is_some_and(|r| match r {
                bimowl_geom::Profile::Polygon { outer, .. } => bimowl_geom::poly::inside(q, outer),
                _ => false,
            })
    });
    all.next().map(|(_, e)| e.name.clone())
}

fn found_pipes(p: &bimowl_core::model::Project, g: &bimowl_geom::Geometry) -> Vec<Found> {
    use bimowl_pipes::{Medium, Source};
    let room = |level: &str, q| room_at(p, g, level, q);
    let all = bimowl_pipes::parts(p, g).into_iter().map(|x| {
        let mut rooms: Vec<String> = Vec::new();
        for [(a, _), (b, _)] in &x.lines {
            let mid = bimowl_core::model::Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
            for q in [*a, mid, *b] {
                let r = room(&x.level, q).filter(|r| !rooms.contains(r));
                rooms.extend(r);
            }
        }
        Found {
            id: x.id.to_string(),
            kind: "pipe",
            carries: match (x.medium, x.back) {
                _ if x.id.as_str().ends_with(".floor") => "warm water in loops under the floor",
                (Medium::Heating, false) => "warm water to the radiators",
                (Medium::Heating, true) => "water back to the boiler",
                (Medium::Cold, _) => "cold water",
                (Medium::Hot, _) => "hot water",
                (Medium::Waste | Medium::Stack, _) => "waste water",
            },
            from: x.source.label(p),
            at: match x.source {
                Source::Piece(i) | Source::Run(i, _) => Some(i),
                Source::Shaft(..) => None,
            },
            ty: x.type_name,
            rooms,
        }
    });
    all.collect()
}

fn found_ducts(p: &bimowl_core::model::Project, g: &bimowl_geom::Geometry) -> Vec<Found> {
    let all = bimowl_air::parts(p, g).into_iter().map(|x| {
        let mut rooms: Vec<String> = Vec::new();
        for [(a, _), (b, _)] in &x.lines {
            let mid = bimowl_core::model::Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
            for q in [*a, mid, *b] {
                let r = room_at(p, g, &x.level, q).filter(|r| !rooms.contains(r));
                rooms.extend(r);
            }
        }
        Found {
            id: x.id.to_string(),
            kind: "duct",
            carries: "extract",
            from: format!("the rooms to shaft {}", p.shafts[x.shaft].name),
            at: None,
            ty: x.type_name,
            rooms,
        }
    });
    all.collect()
}

fn show(path: &str, pat: &str, json: bool) -> ExitCode {
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    let g = loaded.geometry(p);
    let t = bimowl_qto::takeoff(p, &g);
    let rows: std::collections::HashMap<String, &bimowl_qto::Row> =
        t.rows.iter().map(|r| (r.id.to_string(), r)).collect();
    let hits: Vec<usize> = (0..p.elements.len())
        .filter(|&i| bimowl_cost::book::glob(pat, &p.elements[i].id().to_string()))
        .collect();
    let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    let mut items = Vec::new();
    let rooms = (hits.iter()).any(|i| p.elements[*i].kind() == bimowl_core::model::Kind::Space);
    let over = match rooms {
        true => bimowl_ceilings::over(p, &g),
        false => Vec::new(),
    };
    let parts = |i: &usize| {
        use bimowl_core::model::Kind;
        let kind = p.elements[*i].kind();
        [Kind::Wall, Kind::Slab, Kind::Door, Kind::Window].contains(&kind)
    };
    let pieces = match hits.iter().any(parts) {
        true => bimowl_sides::pieces(p, &g, &t),
        false => Vec::new(),
    };
    for &i in hits.iter().take(if json { usize::MAX } else { LIST }) {
        let id = p.elements[i].id().to_string();
        let (f, l, c) = &loaded.origins[i];
        let block = match loaded.labels.get(i) {
            Some(label) => Some(label.clone()),
            None => block_of(f, *l),
        };
        let row = rows.get(&id);
        let ty = row.map_or("-", |r| r.type_name.as_str());
        let q = row.map_or(String::new(), |r| {
            bimowl_qto::describe(r.q.iter().map(|(m, v)| (m, v)))
        });
        let hangs = over.iter().find(|o| o.room == i).map(over::line);
        let shape = hangs.or_else(|| shape_of(p, i)).unwrap_or_default();
        let sides = between::of(p, &pieces, i, json).unwrap_or_default();
        if json {
            items.push(format!(
                "{{\"id\":\"{}\",\"kind\":\"{}\",\"type\":\"{}\",\"at\":\"{}:{l}:{c}\",\"block\":\"{}\",\"quantities\":\"{}\",\"shape\":\"{shape}\",\"between\":\"{}\"}}",
                esc(&id),
                p.elements[i].kind().as_str(),
                esc(ty),
                esc(f),
                esc(block.as_deref().unwrap_or("")),
                esc(&q),
                esc(&sides)
            ));
        } else {
            let b = block.map_or(String::new(), |b| format!(" ({b})"));
            println!(
                "{id} {} {ty} at {f}:{l}:{c}{b}",
                p.elements[i].kind().as_str()
            );
            if !q.is_empty() {
                println!("  {q}");
            }
            if !shape.is_empty() {
                println!("  {shape}");
            }
            if !sides.is_empty() {
                println!("  between: {sides}");
            }
        }
    }
    // pipes nobody wrote are found only when asked for: `show . 'L00/pipe/*'`
    let mut laid = match pat.contains("pipe") {
        true => found_pipes(p, &g),
        false => Vec::new(),
    };
    if pat.contains("duct") {
        laid.extend(found_ducts(p, &g));
    }
    let laid: Vec<&Found> = (laid.iter())
        .filter(|x| bimowl_cost::book::glob(pat, &x.id))
        .collect();
    for x in laid.iter().take(if json { usize::MAX } else { LIST }) {
        let q = rows.get(&x.id).map_or(String::new(), |r| {
            bimowl_qto::describe(r.q.iter().map(|(m, v)| (m, v)))
        });
        let at = x.at.map(|i| &loaded.origins[i]);
        let at = at.map_or(String::new(), |(f, l, c)| format!("{f}:{l}:{c}"));
        let (from, rooms) = (&x.from, x.rooms.join(", "));
        if json {
            items.push(format!(
                "{{\"id\":\"{}\",\"kind\":\"{}\",\"type\":\"{}\",\"at\":\"{}\",\"block\":\"\",\"quantities\":\"{}\",\"shape\":\"\",\"carries\":\"{}\",\"from\":\"{}\",\"rooms\":\"{}\"}}",
                esc(&x.id),
                x.kind,
                esc(&x.ty),
                esc(&at),
                esc(&q),
                x.carries,
                esc(from),
                esc(&rooms)
            ));
        } else {
            println!("{} {} {}, found by bimowl", x.id, x.kind, x.ty);
            println!("  {}, {q}", x.carries);
            println!("  from {from}; rooms: {rooms}");
        }
    }
    if json {
        println!(
            "{{\"matches\":{},\"elements\":[{}]}}",
            hits.len() + laid.len(),
            items.join(",")
        );
    } else {
        let more = |n: usize| n.saturating_sub(LIST);
        if more(hits.len()) + more(laid.len()) > 0 {
            let n = more(hits.len()) + more(laid.len());
            println!("... {n} more (--json lists all)");
        }
        let ducts = laid.iter().all(|x| x.kind == "duct");
        let pipes = match laid.len() {
            0 => String::new(),
            n => format!(
                ", and {} that bimowl found",
                bimowl_core::resolve::count(n, if ducts { "duct" } else { "pipe" })
            ),
        };
        println!(
            "show: {} of {} elements match {pat}{pipes}",
            hits.len(),
            p.elements.len()
        );
    }
    if hits.is_empty() && laid.is_empty() {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn where_line(path: &str, at: &str) -> ExitCode {
    use bimowl_core::resolve::thousands;
    let Some((file, line)) = at
        .rsplit_once(':')
        .and_then(|(f, l)| Some((f, l.parse::<u32>().ok()?)))
    else {
        eprintln!(
            "bimowl where: \"{at}\" is not <file:line>\n  hint: bimowl where examples/tower-30 main.bimowl:29"
        );
        return ExitCode::from(2);
    };
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    let same = |f: &str| f == file || f.ends_with(&format!("/{file}"));
    let hits: Vec<usize> = (0..p.elements.len())
        .filter(|&i| same(&loaded.origins[i].0) && loaded.origins[i].1 == line)
        .collect();
    let src = hits.first().map(|&i| loaded.origins[i].0.clone());
    if let Some(f) = &src
        && let Some(text) = std::fs::read_to_string(f)
            .ok()
            .and_then(|s| s.lines().nth(line as usize - 1).map(str::to_string))
    {
        let b = block_of(f, line).map_or(String::new(), |b| format!(" (in {b})"));
        println!("{f}:{line}: {}{b}", text.trim());
    }
    // count per level, consecutive levels with the same count merged
    let per: Vec<(String, usize)> = p
        .levels
        .iter()
        .map(|l| {
            let n = hits
                .iter()
                .filter(|&&i| p.elements[i].level == l.name)
                .count();
            (l.name.clone(), n)
        })
        .filter(|(_, n)| *n > 0)
        .collect();
    let mut i = 0;
    while i < per.len() {
        let mut j = i;
        while j + 1 < per.len() && per[j + 1].1 == per[i].1 {
            j += 1;
        }
        if j > i {
            println!(
                "  {}..{} {:>7} each",
                per[i].0,
                per[j].0,
                thousands(per[i].1)
            );
        } else {
            println!("  {:<12} {:>7}", per[i].0, thousands(per[i].1));
        }
        i = j + 1;
    }
    for &k in hits.iter().take(WHERE_LIST) {
        println!("  {}", p.elements[k].id());
    }
    if hits.len() > WHERE_LIST {
        println!("  ... {} more", hits.len() - WHERE_LIST);
    }
    println!(
        "where: {}:{line} makes {} of {} elements on {} level{}",
        file,
        thousands(hits.len()),
        thousands(p.elements.len()),
        per.len(),
        if per.len() == 1 { "" } else { "s" }
    );
    if hits.is_empty() {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

/// One replacement of `edit`: the text as it stands, by the text to come. The line is where the
/// caller saw it.
struct Swap<'a> {
    line: Option<usize>,
    old: &'a str,
    new: &'a str,
}

/// `--line N --old A --new B`, as often as wanted; `None` when one of a pair is missing.
fn swaps(args: &[String]) -> Option<Vec<Swap<'_>>> {
    let (mut out, mut line, mut old) = (vec![], None, None);
    let mut i = 2;
    while i < args.len() {
        if args[i] == "--final" {
            i += 1;
            continue;
        }
        let value = args.get(i + 1)?;
        match args[i].as_str() {
            "--line" if line.is_none() => line = Some(value.parse::<usize>().ok()?),
            "--old" if old.is_none() => old = Some(value.as_str()),
            "--new" => out.push(Swap {
                line: line.take(),
                old: old.take()?,
                new: value,
            }),
            "--check" | "--also" => {}
            _ => return None,
        }
        i += 2;
    }
    (line.is_none() && old.is_none() && !out.is_empty()).then_some(out)
}

/// The lines without their ends; one line end after the last line is not one more line.
fn lines_of(text: &str) -> Vec<&str> {
    text.strip_suffix('\n').unwrap_or(text).lines().collect()
}

/// How far a line may have moved from where `edit` looks for it.
const MOVED: usize = 15;

/// Where `old` stands in `lines` (from 0): at the line given, else at the only place that reads so.
fn place(lines: &[&str], s: &Swap) -> Result<usize, String> {
    let old = match lines_of(s.old) {
        v if v.is_empty() => vec![""],
        v => v,
    };
    let reads = |at: usize| {
        lines.get(at..at + old.len()).is_some_and(|l| {
            l.iter()
                .zip(&old)
                .all(|(a, b)| a.trim_end() == b.trim_end())
        })
    };
    if let Some(n) = s.line
        && n > 0
        && reads(n - 1)
    {
        return Ok(n - 1);
    }
    let all: Vec<usize> = (0..lines.len()).filter(|&i| reads(i)).collect();
    match (all.as_slice(), s.line) {
        ([one], None) => Ok(*one),
        // moved by edits before this one; farther off it is more likely a line of another floor
        ([one], Some(n)) if one.abs_diff(n) <= MOVED && !s.old.trim().is_empty() => Ok(*one),
        (all, Some(n)) if n == 0 || n > lines.len() => {
            let there = match all {
                [one] => format!("\n  hint: line {} reads so: --line {}", one + 1, one + 1),
                _ => String::new(),
            };
            Err(format!(
                "{n}:1 error E0902 no line {n} (file has {} lines){there}",
                lines.len()
            ))
        }
        ([], Some(n)) => Err(format!(
            "{n}:1 error E0903 line {n} reads \"{}\", not the --old text, which stands nowhere in the file\n  hint: copy the line as it is, indentation included",
            lines[n - 1]
        )),
        ([one], Some(n)) => Err(format!(
            "{n}:1 error E0903 line {n} reads \"{}\", not the --old text\n  hint: line {} reads so: --line {}, if you mean that one",
            lines[n - 1],
            one + 1,
            one + 1
        )),
        ([], None) => {
            let near = lines.iter().position(|l| l.trim() == old[0].trim());
            let hint = match near {
                Some(i) => format!("line {} reads \"{}\"", i + 1, lines[i]),
                None => "copy the line as it is, indentation included".to_string(),
            };
            Err(format!(
                "1:1 error E0903 the --old text \"{}\" stands nowhere in the file\n  hint: {hint}",
                old[0]
            ))
        }
        (many, _) => Err(format!(
            "{}:1 error E0903 the --old text \"{}\" stands on lines {}\n  hint: say which: --line {}",
            many[0] + 1,
            old[0],
            many.iter()
                .map(|i| (i + 1).to_string())
                .collect::<Vec<_>>()
                .join(", "),
            many[0] + 1
        )),
    }
}

/// Replaces lines of a file, all or none, then runs `check` or `test --final`.
fn edit(file: &str, swaps: &[Swap], model: Option<&str>, last: bool) -> ExitCode {
    if load::refuse_ifc("edit", file) {
        return ExitCode::from(1);
    }
    let src = match std::fs::read_to_string(file) {
        Ok(s) => s,
        Err(e) => {
            println!("{file}:1:1 error E0115 cannot read file: {e}");
            return ExitCode::from(1);
        }
    };
    let lines: Vec<&str> = src.lines().collect();
    let mut places: Vec<(usize, usize, &Swap)> = vec![];
    let mut bad = 0;
    for s in swaps {
        match place(&lines, s) {
            Ok(at) => places.push((at, lines_of(s.old).len().max(1), s)),
            Err(e) => {
                println!("{file}:{e}");
                bad += 1;
            }
        }
    }
    places.sort_by_key(|p| p.0);
    for w in places.windows(2) {
        if w[0].0 + w[0].1 > w[1].0 {
            println!("{file}:{}:1 error E0903 two edits of one line", w[1].0 + 1);
            bad += 1;
        }
    }
    if bad > 0 {
        if swaps.len() > 1 {
            println!(
                "edit: nothing replaced, {bad} of {} do not fit",
                swaps.len()
            );
        }
        return ExitCode::from(1);
    }
    let (mut out, mut from) = (String::new(), 0);
    let mut raw = src.split_inclusive('\n');
    for (at, n, s) in &places {
        out.extend(raw.by_ref().take(at - from));
        let gone: Vec<&str> = raw.by_ref().take(*n).collect();
        let end = |l: &str| l[l.trim_end_matches(['\r', '\n']).len()..].to_string();
        let (first, close) = (end(gone[0]), end(gone[gone.len() - 1]));
        let between = if first.is_empty() { "\n" } else { &first };
        out += &lines_of(s.new).join(between);
        out += &close;
        from = at + n;
    }
    out.extend(raw);
    if !write_out(file, out.as_bytes()) {
        return ExitCode::from(1);
    }
    for (at, n, s) in &places {
        let moved = match s.line {
            Some(l) if l != at + 1 => format!(" (not at {l}, where it was looked for)"),
            _ => String::new(),
        };
        match (*n, lines_of(s.new).len().max(1)) {
            (a, b) if a == b => println!("edit: {file}:{} replaced{moved}", at + 1),
            (_, b) => println!(
                "edit: {file}:{} replaced{moved} by {b} lines; later lines moved {} by {}",
                at + 1,
                if b > *n { "down" } else { "up" },
                b.abs_diff(*n)
            ),
        }
    }
    match model {
        Some(m) if last => test(m, None, false, true),
        Some(m) => check(m, true),
        None => ExitCode::SUCCESS,
    }
}

/// Reads a foreign IFC4 file and says what of it bimowl understands.
fn import(path: &str, stats: bool) -> ExitCode {
    use bimowl_core::resolve::{summary, thousands};
    let mut m = load::ifc(path);
    let Some(p) = m.project.take() else {
        return m.fail();
    };
    for d in &m.diags {
        println!("{d}");
    }
    if stats {
        let (schema, entities) = m.ifc.clone().unwrap_or_default();
        println!("{}: {schema}, {} entities", p.name, thousands(entities));
        for l in p.levels.iter().take(LIST) {
            println!(
                "  {:<12} {:>+9.3} m {:>7}",
                l.name,
                l.elevation / 1000.0,
                thousands(p.elements_on(&l.name).count())
            );
        }
        if p.levels.len() > LIST {
            println!("  ... {} more levels", p.levels.len() - LIST);
        }
        let g = m.geometry(&p);
        for (k, n) in p.count_by_kind() {
            let items = g.items.iter().filter(|i| i.kind == k);
            let v: f64 = items.map(bimowl_geom::Item::net_volume).sum();
            println!(
                "  {:<12} {:>7} {:>12.3} m3",
                k.as_str(),
                thousands(n),
                v / 1e9
            );
        }
    }
    println!("{}", summary(Some(&p), &m.diags));
    ExitCode::SUCCESS
}

/// What `bimowl draw` writes.
#[derive(Clone)]
enum View {
    Plan(String),
    Services(String),
    /// Lights and sockets of a level with their circuits.
    Power(String),
    Ceilings(String),
    Lux(String),
    /// Daylight.
    Day(String),
    /// Minutes of walls and doors.
    Fire(String),
    /// dB of walls and doors.
    Sound(String),
    /// Ways out.
    Ways(String),
    /// The way of a car.
    Cars(String),
    /// The ways on wheels.
    Access(String),
    /// The boards as diagrams.
    Boards,
    Foundations(String),
    /// What comes down and what is new.
    Works(String),
    WorksPipes(String),
    WorksSection(String),
    WorksElevation(String),
    Section(String),
    Elevation(String),
    Garden(String),
    Site,
    /// Heating, water and waste from their source to the last piece.
    Risers,
    /// Doors, windows and rooms.
    Lists,
    Areas,
    /// Trees, hedges and beds with their list.
    Planting,
    /// kg of CO2 by item, with bars.
    Carbon,
    /// A strip through an outer wall of that type, or one for each.
    Detail(String),
    /// A room by its walls.
    Room(String),
    /// Every level plan, the site plan, every declared section, the four elevations, the lists and the rooms
    /// of `sheets` lines.
    All,
}

/// What `draw` writes.
#[derive(Clone, Copy, PartialEq)]
enum Format {
    Svg,
    /// A picture of the sheet, its longer side so many points.
    Png(u32),
    Dxf,
    Dwg,
    Lisp,
    /// The rows of the lists.
    Csv,
}

impl Format {
    /// `--png`, or a name that ends so; `--width` for another size.
    fn png(args: &[String]) -> Result<Option<Format>, String> {
        let asked = args.iter().any(|a| a == "--png")
            || flag(args, "-o").is_some_and(|o| o.ends_with(".png"));
        let wide = flag(args, "--width").map(str::parse::<u32>);
        match (asked, wide) {
            (false, None) => Ok(None),
            (false, _) => Err("--width is for pictures\n  hint: with --png, or -o plan.png".into()),
            (true, None) => Ok(Some(Format::Png(bimowl_png::LONG))),
            (true, Some(Ok(n))) if (200..=8000).contains(&n) => Ok(Some(Format::Png(n))),
            (true, _) => {
                Err("--width takes 200 to 8000 points, the longer side of the sheet".into())
            }
        }
    }

    fn of(flag: &str) -> Option<Format> {
        match flag {
            "--dxf" => Some(Format::Dxf),
            "--dwg" => Some(Format::Dwg),
            "--lisp" => Some(Format::Lisp),
            "--csv" => Some(Format::Csv),
            _ => None,
        }
    }

    /// By the name of the file; pictures and PDFs are looked at elsewhere.
    fn named(file: &str) -> Option<Format> {
        [Format::Dxf, Format::Dwg, Format::Lisp]
            .into_iter()
            .find(|f| file.ends_with(&format!(".{}", f.ending())))
    }

    fn ending(self) -> &'static str {
        match self {
            Format::Svg => "svg",
            Format::Png(_) => "png",
            Format::Dxf => "dxf",
            Format::Dwg => "dwg",
            Format::Lisp => "lsp",
            Format::Csv => "csv",
        }
    }
}

/// Writes a sheet, as a picture if the name ends in `.png`; how many bytes it has.
pub(crate) fn write_sheet(file: &str, svg: &str, long: u32) -> Option<usize> {
    if !file.ends_with(".png") {
        return write_out(file, svg.as_bytes()).then_some(svg.len());
    }
    let made = match bimowl_png::png(svg, long) {
        Ok(p) => p,
        Err(e) => {
            println!("bimowl: {file}: {e}");
            return None;
        }
    };
    if !made.skipped.is_empty() {
        println!("note: not in the picture: {}", made.skipped.join(", "));
    }
    if !made.missing.is_empty() {
        let letters: String = made.missing.iter().collect();
        println!("note: letters a picture lacks, shown as ?: {letters}");
    }
    write_out(file, &made.bytes).then_some(made.bytes.len())
}

/// The sheets of one PDF, if that is what `draw` shall write (`--pdf`, or a name that ends so).
/// Else the size of a picture, if single files are to be such.
pub(crate) struct Pages(pub(crate) Option<Vec<String>>, pub(crate) Option<u32>);

impl Pages {
    fn of(args: &[String]) -> Pages {
        let asked = args.iter().any(|a| a == "--pdf")
            || flag(args, "-o").is_some_and(|o| o.ends_with(".pdf"));
        let picture = match Format::png(args) {
            Ok(Some(Format::Png(n))) => Some(n),
            _ => None,
        };
        Pages(asked.then(Vec::new), picture)
    }

    /// What single files end in, and their size as pictures.
    pub(crate) fn single(&self) -> (&'static str, u32) {
        let ext = if self.1.is_some() { "png" } else { "svg" };
        (ext, self.1.unwrap_or(bimowl_png::LONG))
    }

    /// Keeps a sheet; gives it back when single files are written.
    pub(crate) fn keep(&mut self, svg: String) -> Option<String> {
        match &mut self.0 {
            Some(all) => {
                all.push(svg);
                None
            }
            None => Some(svg),
        }
    }

    /// Writes the file, `name` being its usual one without the ending.
    pub(crate) fn write(self, out: Option<&str>, name: &str, title: &str) -> Result<(), String> {
        let Some(all) = self.0.filter(|a| !a.is_empty()) else {
            return Ok(());
        };
        let file = match out {
            Some(o) if o.ends_with(".pdf") => o.to_string(),
            Some(dir) => {
                let name = std::path::Path::new(name).file_name();
                let name = name.map_or("plan".into(), |s| s.to_string_lossy());
                format!("{}/{name}.pdf", dir.trim_end_matches('/'))
            }
            None => format!("{name}.pdf"),
        };
        let pdf = bimowl_pdf::pdf(&all, title)?;
        if !write_out(&file, &pdf.bytes) {
            return Err(format!("{file} not written"));
        }
        println!(
            "wrote {file}: {} page{}, {} bytes",
            all.len(),
            if all.len() == 1 { "" } else { "s" },
            bimowl_core::resolve::thousands(pdf.bytes.len())
        );
        if !pdf.missing.is_empty() {
            let letters: String = pdf.missing.iter().collect();
            println!("note: letters the font of a PDF lacks, left out as ?: {letters}");
        }
        if !pdf.skipped.is_empty() {
            println!("note: left out of the PDF: {}", pdf.skipped.join(", "));
        }
        Ok(())
    }
}

/// The palette asked for, or the usual one.
pub(crate) fn palette(asked: Option<&str>) -> Result<bimowl_draw::colour::Palette, String> {
    let all = bimowl_draw::colour::palettes();
    let names: Vec<&str> = all.iter().map(|p| p.name).collect();
    let names = names.join(", ");
    let asked = asked.filter(|w| !w.starts_with('-'));
    let mut all = all.into_iter();
    let found = match asked {
        None => all.next(),
        Some(w) => all.find(|p| p.name == w),
    };
    let asked = asked.unwrap_or_default();
    found.ok_or_else(|| format!("no palette \"{asked}\"\n  hint: palettes: {names}"))
}

/// What colours the floors of a plan.
pub(crate) fn colours_by(asked: Option<&str>) -> Result<bimowl_draw::colour::By, String> {
    use bimowl_draw::colour::By;
    match asked {
        None | Some("use") => Ok(By::Use),
        Some("finish") => Ok(By::Finish),
        Some("home") => Ok(By::Home),
        Some(w) => Err(format!(
            "colours by \"{w}\"?\n  hint: --by use, --by finish or --by home"
        )),
    }
}

/// `draw --colour`: plans for a brochure, of one level or of all.
fn coloured(
    path: &str,
    level: Option<&str>,
    palette: Option<&str>,
    by: Option<&str>,
    out: Option<&str>,
    mut pages: Pages,
) -> ExitCode {
    use bimowl_draw::colour::plan_svg;
    let (pal, by) = match (self::palette(palette), colours_by(by)) {
        (Ok(pal), Ok(by)) => (pal, by),
        (Err(e), _) | (_, Err(e)) => {
            println!("bimowl draw: {e}");
            return ExitCode::from(1);
        }
    };
    let Some((p, g)) = load_ok(path, false) else {
        return ExitCode::from(1);
    };
    let names: Vec<&str> = p.levels.iter().map(|l| l.name.as_str()).collect();
    if let Some(l) = level.filter(|l| !names.contains(l)) {
        println!(
            "bimowl draw: no level \"{l}\"\n  hint: levels: {}",
            names.join(", ")
        );
        return ExitCode::from(1);
    }
    let (ext, long) = pages.single();
    let stem = default_out(path, "svg");
    let stem = stem.trim_end_matches(".svg");
    for name in names.iter().filter(|n| level.is_none_or(|l| l == **n)) {
        let Some(svg) = plan_svg(&p, &g, name, &pal, by) else {
            println!("note: {name} left out, it has nothing to colour");
            continue;
        };
        let Some(svg) = pages.keep(svg) else {
            continue;
        };
        let file = match (out, level) {
            (Some(o), Some(_)) => o.to_string(),
            (Some(dir), None) => {
                let stem = std::path::Path::new(stem).file_name();
                let stem = stem.map_or("plan".into(), |s| s.to_string_lossy());
                format!("{}/{stem}-{name}-colour.{ext}", dir.trim_end_matches('/'))
            }
            (None, _) => format!("{stem}-{name}-colour.{ext}"),
        };
        let Some(size) = write_sheet(&file, &svg, long) else {
            return ExitCode::from(1);
        };
        println!("wrote {file}: palette {}, {size} bytes", pal.name);
    }
    let name = match level {
        Some(l) => format!("{stem}-{l}-colour"),
        None => format!("{stem}-colour"),
    };
    paged(pages.write(out, &name, &p.name))
}

fn paged(done: Result<(), String>) -> ExitCode {
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            println!("bimowl draw: {e}");
            ExitCode::from(1)
        }
    }
}

/// The file of one of several sheets: in the folder `dir`, else beside the model.
fn beside(dir: Option<&str>, stem: &str, name: &str, ext: &str) -> String {
    let Some(dir) = dir else {
        return format!("{stem}-{name}.{ext}");
    };
    let stem = std::path::Path::new(stem).file_name();
    let stem = stem.map_or("plan".into(), |s| s.to_string_lossy());
    format!("{}/{stem}-{name}.{ext}", dir.trim_end_matches('/'))
}

/// What `draw` was asked beside the view.
struct Wishes<'a> {
    converter: Option<&'a str>,
    paper: Option<&'a str>,
    cover: Option<&'a str>,
    /// Of `--carbon`.
    prices: Option<&'a str>,
    /// The issue before, to put clouds round what changed.
    since: Option<&'a str>,
}

/// The model as a set names it: a path from the root of the disk is nobody's business but the drawer's.
fn source(path: &str) -> String {
    let full = entry(path);
    if !std::path::Path::new(&full).is_absolute() {
        return full;
    }
    let parts: Vec<&str> = full.split(['/', '\\']).collect();
    parts[parts.len().saturating_sub(2)..].join("/")
}

/// The cover of a set: the picture asked for, or the building drawn.
fn cover(
    p: &bimowl_core::model::Project,
    g: &bimowl_geom::Geometry,
    path: &str,
    picture: Option<&str>,
    list: &[bimowl_draw::set::Entry],
    stamp: &bimowl_draw::svg::Stamp,
) -> Result<Vec<String>, String> {
    let (kind, bytes) = match picture {
        Some(file) => homes::read_picture(file).map_err(|e| format!("cover {e}"))?,
        None => ("image/svg+xml", homes::standing(p, g)),
    };
    let from = source(path);
    Ok(bimowl_draw::set::cover(
        p,
        (kind, &bytes),
        list,
        &from,
        stamp,
    ))
}

/// Writes drawings.
/// A sheet in words.
fn told(path: Option<&str>, view: Option<&View>) -> ExitCode {
    // sheets that have a report of their own: what it says is what is on them
    let report = match view {
        Some(View::Services(_) | View::Risers) => "services",
        Some(View::Lux(_) | View::Day(_)) => "light",
        Some(View::Fire(_)) => "fire",
        Some(View::Sound(_)) => "sound",
        Some(View::Ways(_)) => "ways",
        Some(View::Cars(_)) => "cars",
        Some(View::Access(_)) => "access",
        Some(View::Areas) => "areas",
        Some(View::Carbon) => "carbon",
        Some(View::Boards) => "circuits",
        Some(View::Works(_)) => "works",
        _ => "",
    };
    if let (Some(path), false) = (path, report.is_empty()) {
        println!("in words this sheet is `bimowl {report}`:");
        return run(&[report.to_string(), path.to_string()]);
    }
    let (
        Some(path),
        Some(
            View::Plan(_)
            | View::Power(_)
            | View::Ceilings(_)
            | View::Room(_)
            | View::Site
            | View::All,
        ),
    ) = (path, view)
    else {
        println!(
            "bimowl draw: --tell is for the plan of a level (--power and --ceilings too), a room, the plot (--site), --all, and sheets with a report (--services, --fire, --sound, --areas, …)\n  hint: bimowl draw examples/house --level L00 --tell; sections and elevations: --png"
        );
        return ExitCode::from(2);
    };
    let Some((p, g)) = load_ok(path, false) else {
        return ExitCode::from(1);
    };
    let (lines, what, name, known) = match view {
        Some(View::Room(w)) => {
            let known = p.room_words().join(", ");
            (bimowl_draw::tell::room(&p, &g, w), "room", w, known)
        }
        Some(View::Ceilings(l)) => {
            let lines = bimowl_draw::ceilings::told(&p, &g, l);
            if lines.is_empty() {
                println!(
                    "bimowl draw: no ceilings on \"{l}\"\n  hint: finish living ceiling board drop 150"
                );
                return ExitCode::from(1);
            }
            println!("{}", lines.join("\n"));
            return ExitCode::SUCCESS;
        }
        Some(View::Power(l)) => {
            let lines = bimowl_draw::power::told(&p, &g, l);
            if lines.is_empty() {
                println!(
                    "bimowl draw: no lights or sockets on \"{l}\"\n  hint: bimowl circuits {path}"
                );
                return ExitCode::from(1);
            }
            println!("{}", lines.join("\n"));
            return ExitCode::SUCCESS;
        }
        Some(View::Plan(l)) => {
            let known: Vec<&str> = p.levels.iter().map(|l| l.name.as_str()).collect();
            let known = known.join(", ");
            (bimowl_draw::tell::plan(&p, &g, l), "level", l, known)
        }
        Some(View::Site) => {
            let lines = bimowl_draw::tell::site(&p, &g);
            if lines.is_empty() {
                println!("bimowl draw: the model has no plot\n  hint: site ground 5000");
                return ExitCode::from(1);
            }
            println!("{}", lines.join("\n"));
            return ExitCode::SUCCESS;
        }
        Some(View::All) => {
            println!("{}", bimowl_draw::tell::all(&p, &g).join("\n"));
            return ExitCode::SUCCESS;
        }
        _ => return ExitCode::from(2),
    };
    if lines.is_empty() {
        println!("bimowl draw: no {what} \"{name}\"\n  hint: {what}s: {known}");
        return ExitCode::from(1);
    }
    println!("{}", lines.join("\n"));
    ExitCode::SUCCESS
}

fn draw(
    path: &str,
    view: View,
    out: Option<&str>,
    format: Format,
    mut pages: Pages,
    wishes: Wishes,
) -> ExitCode {
    use bimowl_draw::{Paper, set};
    let papers = Paper::ALL.map(|x| x.name).join(", ");
    let largest = match wishes.paper {
        None => Paper::default(),
        Some(w) => match Paper::ALL.into_iter().find(|x| x.name == w) {
            Some(x) => x,
            None => {
                println!("bimowl draw: no paper \"{w}\"\n  hint: papers: {papers}");
                return ExitCode::from(2);
            }
        },
    };
    // before any drawing: is there a converter?
    let converter = if format == Format::Dwg {
        let dirs = std::env::var_os("PATH").unwrap_or_default();
        match bimowl_dwg::Converter::find(wishes.converter, &dirs) {
            Ok(c) => Some(c),
            Err(why) => {
                println!("bimowl draw: {why}\n  hint: {}", bimowl_dwg::HINT);
                return ExitCode::from(1);
            }
        }
    } else {
        None
    };
    let Some((p, g)) = load_ok(path, false) else {
        return ExitCode::from(1);
    };
    if wishes.since.is_some() && matches!(format, Format::Csv | Format::Lisp) {
        println!(
            "bimowl draw: --since is for SVG, --pdf, --dxf and --dwg\n  hint: bimowl changes <old> {path} says what changed in words"
        );
        return ExitCode::from(2);
    }
    let mut since = match wishes.since.map(|old| since::Since::load(old, path)) {
        Some(None) => return ExitCode::from(1),
        s => s.flatten(),
    };
    let words = match &since {
        Some(s) => s.words(&p),
        None => set::words(&p),
    };
    let all = matches!(
        view,
        View::All | View::Lists | View::Risers | View::Areas | View::Carbon | View::Planting
    );
    let mut lists = match view {
        View::Lists | View::All => bimowl_draw::lists::lists(&p, &g),
        _ => Vec::new(),
    };
    if matches!(view, View::Lists) && lists.is_empty() {
        println!("bimowl draw: the model has no doors, windows or rooms to list");
        return ExitCode::from(1);
    }
    if matches!(view, View::Areas) || matches!(view, View::All) && bimowl_draw::areas::asked(&p) {
        lists.extend(bimowl_draw::areas::list(&p, &g));
    }
    let planting = match view {
        View::Planting => true,
        View::All => bimowl_geom::plants::named(&p),
        _ => false,
    };
    if planting {
        lists.extend(bimowl_draw::planting(&p, &g));
        if lists.is_empty() {
            println!("bimowl draw: nothing is planted\n  hint: bimowl forms hedge");
            return ExitCode::from(1);
        }
    }
    if matches!(view, View::Carbon) {
        match wishes.prices.map(|book| carbon::sheet(&p, &g, book)) {
            Some(Ok(l)) => lists.push(l),
            Some(Err(why)) => {
                println!("{why}");
                return ExitCode::from(1);
            }
            None => {
                eprintln!(
                    "bimowl draw: --carbon needs a book\n  hint: bimowl draw {path} --carbon --prices my.prices"
                );
                return ExitCode::from(2);
            }
        }
    }
    if let View::Detail(w) = &view {
        let only = (w != "all").then_some(w.as_str());
        lists = bimowl_draw::detail::lists(&p, &g, only);
        if lists.is_empty() {
            let known = bimowl_draw::detail::types(&p, &bimowl_heat::envelope(&p, &g));
            let panes = bimowl_draw::detail::windows(&p, &g);
            let panes = match panes.is_empty() {
                true => String::new(),
                false => format!("; windows: {}", panes.join(", ")),
            };
            println!(
                "bimowl draw: no outer wall and no window in one of type \"{w}\"\n  hint: {}",
                match known.is_empty() {
                    true => "a wall is outer where a room is on one side only".to_string(),
                    false => format!("outer walls: {}{panes}, or all", known.join(", ")),
                }
            );
            return ExitCode::from(1);
        }
    }
    if matches!(view, View::Areas) && lists.is_empty() {
        println!("bimowl draw: nothing is built");
        return ExitCode::from(1);
    }
    if format == Format::Csv {
        if matches!(view, View::Areas) {
            println!(
                "bimowl draw: --csv is for --lists\n  hint: bimowl areas {path} --csv areas.csv"
            );
            return ExitCode::from(2);
        }
        if !matches!(view, View::Lists) {
            println!("bimowl draw: --csv is for --lists\n  hint: bimowl draw {path} --lists --csv");
            return ExitCode::from(2);
        }
        let stem = default_out(path, "csv");
        let stem = stem.trim_end_matches(".csv");
        for l in &lists {
            let file = beside(out, stem, &l.name, "csv");
            if !write_out(&file, l.csv.as_bytes()) {
                return ExitCode::from(1);
            }
            let rows = l.csv.lines().count().saturating_sub(1);
            println!("wrote {file}: {rows} rows");
        }
        return ExitCode::SUCCESS;
    }
    let asked = match &view {
        View::Room(w) => {
            let found = p.rooms_called(w);
            if found.is_empty() {
                let known = p.room_words().join(", ");
                println!(
                    "bimowl draw: no room \"{w}\"\n  hint: a name, L00/name or a use: {known}"
                );
                return ExitCode::from(1);
            }
            if out.is_some_and(|o| !folder(o)) && found.len() > 1 {
                let some = found.iter().take(6).map(|i| {
                    let e = &p.elements[*i];
                    format!("{}/{}", e.level, e.name)
                });
                let some = some.collect::<Vec<_>>().join(", ");
                println!(
                    "bimowl draw: {} rooms are \"{w}\"\n  hint: name one, or a folder for all: {some}",
                    found.len()
                );
                return ExitCode::from(1);
            }
            vec![w.clone()]
        }
        View::All => p.sheets.clone(),
        _ => Vec::new(),
    };
    if let Some(s) = &mut since {
        s.rooms(&asked, &largest);
    }
    let powered = match view {
        View::All => bimowl_draw::power::levels(&p, &g),
        _ => Vec::new(),
    };
    let hung = match view {
        View::All => bimowl_draw::ceilings::levels(&p),
        _ => Vec::new(),
    };
    // (name, kind): 0 plan, 1 section, 2 elevation, 3 services, 4 foundations, 5 site, 6 list, 7 works, 8 room,
    // 9 and 10 works in a section and in an elevation, 11 riser diagrams, 13 electricity, 14 its boards,
    // 15 ceilings, 16 light in curves
    let risers = match view {
        View::Risers | View::All => bimowl_draw::risers::sheets(&p, &g, &largest),
        _ => Vec::new(),
    };
    let boards = match view {
        View::Boards => bimowl_draw::power::boards(&p, &g, &largest),
        // a set has them where a board is written
        View::All if !powered.is_empty() => bimowl_draw::power::boards(&p, &g, &largest),
        _ => Vec::new(),
    };
    if matches!(view, View::Boards) && boards.is_empty() {
        println!("bimowl draw: no circuits\n  hint: bimowl circuits {path} says why");
        return ExitCode::from(1);
    }
    if matches!(view, View::Risers) && risers.is_empty() {
        println!(
            "bimowl draw: nothing feeds radiators or taps\n  hint: bimowl heat {path} --pipes says what is missing"
        );
        return ExitCode::from(1);
    }
    let rooms = bimowl_draw::room::sheets(&p, &g, &asked, &largest);
    let sheets: Vec<(String, bimowl_draw::Drawing)> = lists
        .into_iter()
        .flat_map(|l| {
            let name = move |i: usize| match i {
                0 => l.name.to_string(),
                _ => format!("{}-{}", l.name, i + 1),
            };
            (l.sheets.into_iter().enumerate()).map(move |(i, d)| (name(i), d))
        })
        .collect();
    let founded = |p: &bimowl_core::model::Project| -> Vec<String> {
        let all = p.levels.iter().map(|l| l.name.clone());
        all.filter(|l| bimowl_draw::has_footings(p, l)).collect()
    };
    let served = |p: &bimowl_core::model::Project| -> Vec<String> {
        let all = p.levels.iter().map(|l| l.name.clone());
        all.filter(|l| bimowl_draw::has_runs(p, &g, l)).collect()
    };
    let worked = match view {
        View::All
        | View::Works(_)
        | View::WorksPipes(_)
        | View::WorksSection(_)
        | View::WorksElevation(_) => bimowl_draw::works::Worked::of(&p, &g),
        _ => None,
    };
    let changed = worked.as_ref().map_or(Vec::new(), |w| w.levels(&p, &g));
    // levels on which a pipe goes or is new
    let replumbed: Vec<String> = match (all, &worked) {
        (true, Some(_)) => {
            let of = bimowl_changes::works::pipes(&p, &g).unwrap_or_default();
            let of = of
                .iter()
                .filter(|x| x.fate != bimowl_changes::works::Fate::Stands);
            let on: std::collections::BTreeSet<String> = of.map(|x| x.level.clone()).collect();
            on.into_iter().collect()
        }
        _ => Vec::new(),
    };
    let upright = (worked.as_ref())
        .filter(|_| all)
        .map(|w| w.upright(&p, &g))
        .unwrap_or_default();
    let jobs: Vec<(String, u8)> = match view.clone() {
        View::Plan(l) => vec![(l, 0)],
        View::Services(l) => vec![(l, 3)],
        View::Power(l) => vec![(l, 13)],
        View::Ceilings(l) => vec![(l, 15)],
        View::Lux(l) => vec![(l, 16)],
        View::Day(l) => vec![(l, 22)],
        View::Fire(l) => vec![(l, 17)],
        View::Sound(l) => vec![(l, 19)],
        View::Ways(l) => vec![(l, 18)],
        View::Cars(l) => vec![(l, 20)],
        View::Access(l) => vec![(l, 21)],
        View::Boards => boards.iter().map(|s| (s.0.clone(), 14)).collect(),
        View::Foundations(l) => vec![(l, 4)],
        View::Works(l) => vec![(l, 7)],
        View::WorksPipes(l) => vec![(l, 12)],
        View::WorksSection(s) => vec![(s, 9)],
        View::WorksElevation(e) => vec![(e, 10)],
        View::Section(s) => vec![(s, 1)],
        View::Elevation(e) => vec![(e, 2)],
        View::Garden(e) => vec![(e, 23)],
        View::Site => vec![("site".into(), 5)],
        View::Lists | View::Areas | View::Carbon | View::Planting | View::Detail(_) => {
            sheets.iter().map(|s| (s.0.clone(), 6)).collect()
        }
        View::Risers => risers.iter().map(|s| (s.0.clone(), 11)).collect(),
        View::Room(_) => rooms.iter().map(|s| (s.0.clone(), 8)).collect(),
        View::All => (p.site.ground.iter().map(|_| ("site".into(), 5)))
            .chain(p.levels.iter().map(|l| (l.name.clone(), 0)))
            .chain(changed.iter().map(|l| (l.clone(), 7)))
            .chain(replumbed.into_iter().map(|l| (l, 12)))
            .chain(upright.0.iter().map(|s| (s.clone(), 9)))
            .chain(upright.1.iter().map(|l| (l.name().to_string(), 10)))
            .chain(served(&p).into_iter().map(|l| (l, 3)))
            .chain(hung.into_iter().map(|l| (l, 15)))
            .chain(parked(&p, &g).into_iter().map(|l| (l, 20)))
            .chain(wheeled(&p).into_iter().map(|l| (l, 21)))
            .chain(powered.iter().map(|l| (l.clone(), 13)))
            .chain(risers.iter().map(|s| (s.0.clone(), 11)))
            .chain(boards.iter().map(|s| (s.0.clone(), 14)))
            .chain(founded(&p).into_iter().map(|l| (l, 4)))
            .chain(p.sections.iter().map(|s| (s.name.clone(), 1)))
            .chain(Look::ALL.iter().map(|l| (l.name().to_string(), 2)))
            .chain(rooms.iter().map(|s| (s.0.clone(), 8)))
            .chain(sheets.iter().map(|s| (s.0.clone(), 6)))
            .collect(),
    };
    let ext = format.ending();
    let long = match format {
        Format::Png(n) => n,
        _ => bimowl_png::LONG,
    };
    let stem = default_out(path, ext);
    let stem = stem.trim_end_matches(&format!(".{ext}"));
    // one paper and scale for the plans, one no larger than that of the plans for sections and facades
    let limits = allowed(path);
    let known = (&limits, worked.as_ref());
    let mut drawn: Vec<Option<bimowl_draw::Drawing>> = jobs.iter().map(|_| None).collect();
    let mut least = 0.0;
    for kinds in [
        &[5][..],
        &[0, 3, 4, 7, 12, 13, 15, 16, 17, 18, 19, 20, 21, 22],
        &[1, 2, 9, 10, 23],
    ] {
        let (at, views): (Vec<usize>, Vec<set::View>) = (jobs.iter().enumerate())
            .filter(|(_, (_, kind))| kinds.contains(kind))
            .filter_map(|(i, (name, kind))| Some((i, since::view(name, *kind, known)?)))
            .unzip();
        let some = set::together(&p, &g, &views, &largest, least);
        if kinds.contains(&0) {
            least = some
                .iter()
                .flatten()
                .next()
                .map_or(0.0, bimowl_draw::svg::scale);
        }
        for (i, d) in at.into_iter().zip(some) {
            drawn[i] = d;
        }
    }
    if jobs.is_empty() {
        println!("bimowl draw: the walls of that room cannot be drawn");
        return ExitCode::from(1);
    }
    let mut count = [0; 10];
    let mut list = Vec::new();
    for ((name, kind), slot) in jobs.iter().zip(&mut drawn) {
        let drawing = match kind {
            11 | 14 => {
                let mut ready = risers.iter().chain(&boards);
                ready.find(|s| s.0 == *name).map(|s| s.1.clone())
            }
            6 | 8 => {
                let mut ready = sheets.iter().chain(&rooms);
                ready.find(|s| s.0 == *name).map(|s| s.1.clone())
            }
            _ => slot.take(),
        };
        let Some(d) = drawing else {
            if matches!(kind, 5) {
                println!("bimowl draw: the model has no site\n  hint: site ground 8000");
                return ExitCode::from(1);
            }
            if matches!(kind, 3) && p.level(name).is_some() {
                let hint = match served(&p).join(", ") {
                    s if s.is_empty() => "add one: duct SUP from shaft … through …".to_string(),
                    s => format!("levels with some: {s}"),
                };
                println!("bimowl draw: no ducts, pipes or trays on \"{name}\"\n  hint: {hint}");
                return ExitCode::from(1);
            }
            if matches!(kind, 22) && p.level(name).is_some() {
                println!(
                    "bimowl draw: no room on \"{name}\" has a window to the open air\n  hint: bimowl light {path} --day lists those that have one"
                );
                return ExitCode::from(1);
            }
            if matches!(kind, 13) && p.level(name).is_some() {
                println!(
                    "bimowl draw: no lights or sockets on \"{name}\"\n  hint: bimowl circuits {path} lists them by board"
                );
                return ExitCode::from(1);
            }
            if matches!(kind, 15 | 18 | 21) && p.level(name).is_some() {
                println!(
                    "bimowl draw: no rooms on \"{name}\"\n  hint: space living within A/1 .. C/3 as living"
                );
                return ExitCode::from(1);
            }
            if matches!(kind, 20) && p.level(name).is_some() {
                println!(
                    "bimowl draw: no parking bays on \"{name}\"\n  hint: parking along 1 from A to F aisle north"
                );
                return ExitCode::from(1);
            }
            if matches!(kind, 16) && p.level(name).is_some() {
                println!(
                    "bimowl draw: no room with lamps on \"{name}\"\n  hint: bimowl light {path} lists those that have some"
                );
                return ExitCode::from(1);
            }
            if matches!(kind, 17) && p.level(name).is_some() {
                println!(
                    "bimowl draw: no type says how long it holds in a fire\n  hint: type wall W20 … fire EI 60 by \"its test\", or a `rule wall fire min EI 60`"
                );
                return ExitCode::from(1);
            }
            if matches!(kind, 19) && p.level(name).is_some() {
                println!(
                    "bimowl draw: no type says what it keeps out\n  hint: type wall W20 … sound Rw 54 C -1 by \"its test\""
                );
                return ExitCode::from(1);
            }
            if matches!(kind, 4) && p.level(name).is_some() {
                let hint = match founded(&p).join(", ") {
                    s if s.is_empty() => "add some: bimowl forms foundations".to_string(),
                    s => format!("levels with some: {s}"),
                };
                println!("bimowl draw: no footings under \"{name}\"\n  hint: {hint}");
                return ExitCode::from(1);
            }
            if matches!(kind, 7 | 9 | 10 | 12) && worked.is_none() {
                return no_works("draw");
            }
            if matches!(kind, 12) && p.level(name).is_some() {
                println!(
                    "bimowl draw: no pipes were found on \"{name}\"\n  hint: bimowl heat <file|dir> --pipes says why"
                );
                return ExitCode::from(1);
            }
            let (what, known): (&str, Vec<&str>) = match kind {
                1 | 9 => (
                    "section",
                    p.sections.iter().map(|s| s.name.as_str()).collect(),
                ),
                2 | 10 | 23 => ("elevation", Look::ALL.iter().map(|l| l.name()).collect()),
                _ => ("level", p.levels.iter().map(|l| l.name.as_str()).collect()),
            };
            let known = if known.is_empty() {
                "none (declare one: section S1 along B from 1 to 6)".to_string()
            } else {
                known.join(", ")
            };
            println!("bimowl draw: no {what} \"{name}\"\n  hint: {what}s: {known}");
            return ExitCode::from(1);
        };
        // 001 the plot, 101 … plans, 201 … services, 301 … foundations, 401 … sections, …
        // works in sections and elevations go on after those on plans
        let of = usize::from(match *kind {
            11 | 14 => 9,
            13 => 3,
            15..=19 => 0,
            k if k > 8 => 7,
            k => k,
        });
        count[of] += 1;
        let hundred = [1, 4, 5, 2, 3, 0, 6, 7, 8, 9][of];
        let number = match all {
            true => format!("{hundred}{:02}", count[of]),
            false => String::new(),
        };
        let fate = since
            .as_mut()
            .map(|s| s.sheet((&p, &g, known), name, *kind, &d));
        if matches!(view, View::All) {
            list.push(set::Entry {
                change: fate.as_ref().map(|f| f.said.clone()),
                ..set::Entry::of(&p, &d, &number)
            });
        }
        let stamp = bimowl_draw::svg::Stamp {
            number,
            words: words.clone(),
            clouds: fate.map(|f| f.revised.clouds).unwrap_or_default(),
        };
        let name = match kind {
            3 => &format!("{name}-services"),
            4 => &format!("{name}-foundations"),
            13 => &format!("{name}-power"),
            15 => &format!("{name}-ceilings"),
            16 => &format!("{name}-lux"),
            17 => &format!("{name}-fire"),
            18 => &format!("{name}-ways"),
            20 => &format!("{name}-cars"),
            21 => &format!("{name}-access"),
            22 => &format!("{name}-day"),
            19 => &format!("{name}-sound"),
            7 | 9 | 10 => &format!("{name}-works"),
            12 => &format!("{name}-works-services"),
            11 => &format!("risers-{name}"),
            _ => name,
        };
        let file = match (out, all) {
            // a room may take several sheets
            (Some(o), false) if jobs.len() == 1 && !folder(o) => o.to_string(),
            // one diagram for each kind of pipe: r-heating.png, r-water.png
            (Some(o), _) if matches!(view, View::Risers) && o.ends_with(&format!(".{ext}")) => {
                if risers.len() == 1 {
                    o.to_string()
                } else {
                    let which = name.trim_start_matches("risers");
                    o.replace(&format!(".{ext}"), &format!("{which}.{ext}"))
                }
            }
            (Some(o), false) if o.ends_with(&format!(".{ext}")) => {
                match name.rsplit_once('-').filter(|_| count[of] > 1) {
                    Some((_, k)) => o.replace(&format!(".{ext}"), &format!("-{k}.{ext}")),
                    None => o.to_string(),
                }
            }
            _ => beside(out, stem, name, ext),
        };
        let marks = bimowl_draw::svg::title_block(&d, &source(path), &stamp);
        if let Some(c) = &converter {
            let bytes = match c.convert(&bimowl_dxf::stamped(&d, &entry(path), &marks)) {
                Ok(b) => b,
                Err(why) => {
                    println!(
                        "bimowl draw: {why}\n  hint: the same drawing with --dxf opens in AutoCAD"
                    );
                    return ExitCode::from(1);
                }
            };
            if !write_out(&file, &bytes) {
                return ExitCode::from(1);
            }
            println!(
                "wrote {file}: DWG {} by {}, {} primitives, 1:{}, {} bytes",
                bimowl_dwg::version(&bytes).unwrap_or("?"),
                c.name(),
                bimowl_core::resolve::thousands(bimowl_draw::trimmed(&d).prims.len()),
                bimowl_draw::svg::scale(&d),
                bimowl_core::resolve::thousands(bytes.len())
            );
            continue;
        }
        let text = match format {
            Format::Png(_) => bimowl_draw::svg::stamped(&d, &source(path), &stamp),
            Format::Lisp => {
                // a name of its own that -o does not change: the next run finds the old by it
                let model = std::path::Path::new(stem).file_name().unwrap_or_default();
                let key = format!("{}-{name}", model.to_string_lossy());
                bimowl_dxf::lisp(&d, &entry(path), &key)
            }
            Format::Dxf => bimowl_dxf::stamped(&d, &entry(path), &marks),
            _ => match pages.keep(bimowl_draw::svg::stamped(&d, &source(path), &stamp)) {
                Some(text) => text,
                None => continue,
            },
        };
        let Some(size) = write_sheet(&file, &text, long) else {
            return ExitCode::from(1);
        };
        let count = match format {
            Format::Dxf | Format::Lisp => bimowl_draw::trimmed(&d).prims.len(),
            _ => d.prims.len(),
        };
        println!(
            "wrote {file}: {} primitives, 1:{}, {} bytes",
            bimowl_core::resolve::thousands(count),
            bimowl_draw::svg::scale(&d),
            bimowl_core::resolve::thousands(size)
        );
    }
    if let (Some(s), Some(old)) = (&since, wishes.since) {
        let gone = match list.is_empty() {
            true => Vec::new(),
            false => s.gone(&p),
        };
        println!("{}", s.summary(old, gone.len()));
        list.extend(gone);
        if s.unnamed(&p) {
            println!(
                "  hint: `title issue \"B\"` in the model names this issue in the title block"
            );
        }
    }
    let stamp = bimowl_draw::svg::Stamp {
        number: "000".into(),
        words,
        ..Default::default()
    };
    if matches!(format, Format::Svg | Format::Png(_)) && !list.is_empty() {
        let fronts = match cover(&p, &g, path, wishes.cover, &list, &stamp) {
            Ok(f) => f,
            Err(e) => return paged(Err(e)),
        };
        for (i, svg) in fronts.into_iter().enumerate() {
            let name = match i {
                0 => "cover".to_string(),
                _ => format!("cover-{}", i + 1),
            };
            if let Some(all) = &mut pages.0 {
                all.insert(i, svg);
                continue;
            }
            let file = beside(out, stem, &name, ext);
            let Some(size) = write_sheet(&file, &svg, long) else {
                return ExitCode::from(1);
            };
            let size = bimowl_core::resolve::thousands(size);
            println!("wrote {file}: {} drawings, {size} bytes", list.len());
        }
    }
    if matches!(format, Format::Dxf | Format::Dwg) && !list.is_empty() {
        let fronts = set::cover_marks(&p, &list, &source(path), &stamp);
        for (i, (d, marks)) in fronts.iter().enumerate() {
            let name = match i {
                0 => "cover".to_string(),
                _ => format!("cover-{}", i + 1),
            };
            let text = bimowl_dxf::stamped(d, &entry(path), marks);
            let bytes = match converter.as_ref().map(|c| c.convert(&text)) {
                None => text.into_bytes(),
                Some(Ok(b)) => b,
                Some(Err(why)) => {
                    println!("bimowl draw: {why}");
                    return ExitCode::from(1);
                }
            };
            let file = beside(out, stem, &name, ext);
            if !write_out(&file, &bytes) {
                return ExitCode::from(1);
            }
            let size = bimowl_core::resolve::thousands(bytes.len());
            println!("wrote {file}: {} drawings, {size} bytes", list.len());
        }
    }
    let name = match &jobs[..] {
        [(one, _)] if !all => format!("{stem}-{one}"),
        [(_, 6), ..] => format!("{stem}-lists"),
        _ => stem.to_string(),
    };
    paged(pages.write(out, &name, &p.name))
}
