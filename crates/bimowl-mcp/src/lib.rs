// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! bimowl-mcp: a Model Context Protocol server over stdio (newline-delimited JSON-RPC 2.0).
//! Each tool is one `bimowl` CLI command; the server turns the tool's arguments into the
//! command line, checks that every path stays inside the project root, runs the command
//! through a caller-supplied runner and returns its output as text, so an agent reads the
//! same short, located summary a person reads in a terminal (D-035).

pub use bimowl_core::json;

use json::Json;
use std::io::{BufRead, Write};
use std::path::{Component, Path};

/// Protocol versions this server speaks; the first is offered when the client asks for
/// another one.
pub const PROTOCOL_VERSIONS: [&str; 4] = ["2025-06-18", "2025-11-25", "2025-03-26", "2024-11-05"];

/// Runs `bimowl <args>` in the project root: (stdout and stderr text, success).
pub type Runner<'a> = dyn Fn(&[String]) -> (String, bool) + 'a;

/// What the server does its work with.
pub struct Host<'a> {
    pub run: &'a Runner<'a>,
    /// Reads a file of the project root.
    pub read: &'a dyn Fn(&str) -> Option<Vec<u8>>,
}

/// Pictures one answer shows: more would cost more than they tell.
const PICTURES: usize = 3;

/// One argument of a tool.
struct Arg {
    name: &'static str,
    kind: &'static str, // "string" | "boolean" | "array" (of edits)
    about: &'static str,
    required: bool,
    /// CLI flag; `None` for the positional model path.
    flag: Option<&'static str>,
    /// A path that must stay inside the root.
    path: bool,
}

const fn model() -> Arg {
    Arg {
        name: "model",
        kind: "string",
        about: "Model file or directory (with main.bimowl), relative to the project root",
        required: true,
        flag: None,
        path: true,
    }
}

const fn opt(name: &'static str, flag: &'static str, about: &'static str, path: bool) -> Arg {
    Arg {
        name,
        kind: "string",
        about,
        required: false,
        flag: Some(flag),
        path,
    }
}

const fn switch(name: &'static str, flag: &'static str, about: &'static str) -> Arg {
    Arg {
        name,
        kind: "boolean",
        about,
        required: false,
        flag: Some(flag),
        path: false,
    }
}

const JSON: Arg = switch(
    "json",
    "--json",
    "Machine-readable JSON instead of the text summary",
);

const SET: Arg = opt(
    "set",
    "--set",
    "Try other values of `let` parameters: name=number[,name=number]",
    false,
);

const OPTION: Arg = opt(
    "option",
    "--option",
    "Apply an `option` block of the model",
    false,
);

const BEFORE: Arg = switch(
    "before",
    "--before",
    "The state before the `works` line of a building that is worked on",
);

const ALSO: Arg = opt(
    "also",
    "--also",
    "More reports of the same model under the answer, e.g. \"areas; heat --rooms; draw --level L00; show L01/door/*\"",
    false,
);

struct Tool {
    name: &'static str,
    about: &'static str,
    args: &'static [Arg],
}

const TOOLS: &[Tool] = &[
    Tool {
        name: "check",
        about: "Parse and resolve a model and lint its geometry: located diagnostics \
                (file:line:col severity CODE message) and one summary line.",
        args: &[
            model(),
            SET,
            OPTION,
            switch("no_lint", "--no-lint", "Skip the geometric lint (W05xx)"),
            switch(
                "mend",
                "--mend",
                "Hints that are an exact change, each kept only if warnings go and none comes",
            ),
            switch("write", "--write", "With mend: write them into the model"),
            ALSO,
        ],
    },
    Tool {
        name: "test",
        about: "Check the model against its brief (default <dir>/brief.req): failures located \
                on the brief, a pass/fail summary.",
        args: &[
            model(),
            SET,
            OPTION,
            opt("brief", "--brief", "Brief file, relative to the root", true),
            switch(
                "final",
                "--final",
                "Is the design finished? Also runs check and clash; ends with `done: …`, or what is left",
            ),
            ALSO,
            JSON,
        ],
    },
    Tool {
        name: "clash",
        about: "Structural elements whose solids overlap beyond wall joins and bearing: count \
                per kind pair, then the first 20 clashes located on the model.",
        args: &[model(), SET, OPTION, JSON],
    },
    Tool {
        name: "structure",
        about: "Load path: what columns, bearing walls, beam ends and slabs rest on, and the \
                gaps; pre-sizing by rules of thumb. Located warnings, not a structural check.",
        args: &[
            model(),
            SET,
            OPTION,
            switch(
                "loads",
                "--loads",
                "Floor area and rough unfactored load per column",
            ),
            switch(
                "mend",
                "--mend",
                "The sizes that make no slab, beam, column or wall slim, for all types at once",
            ),
            switch(
                "write",
                "--write",
                "With mend: write them into the model and run check",
            ),
            JSON,
        ],
    },
    Tool {
        name: "services",
        about: "Shafts per medium and the rooms on each with their distance, rooms that reach none, \
                wet rooms not over each other, the lowest clear height per level and what makes \
                it (ceiling, slab or a duct). Reads `needs` and `shaft` lines; no sizing.",
        args: &[model(), SET, OPTION, JSON],
    },
    Tool {
        name: "forms",
        about: "Statement forms of topics, each as a model that resolves: services (shafts, ducts, pipes, \
                trays), interiors (furnishing, styles), furniture, split (half storeys), site (plot, trees, sun, cameras), \
                rules, structure (what carries), carbon, foundations, roofs, wing, homes (to sell, boards) or works (on a standing building). Read it before writing any of it.",
        args: &[Arg {
            name: "topic",
            kind: "string",
            about: "one or several, as in `site interiors`: services, air, interiors, furniture, split, site, rules, structure, carbon, foundations, roofs, shapes, wing, homes, works, styles",
            required: true,
            flag: None,
            path: false,
        }],
    },
    Tool {
        name: "qto",
        about: "Quantity takeoff (m, m2, m3, pcs), net of openings, after wall joins.",
        args: &[
            model(),
            SET,
            OPTION,
            BEFORE,
            opt(
                "by",
                "--by",
                "Grouping: type (default), level, element, use (space areas), layer (plaster, boards, tiles, …), product or point (water, sockets, lights)",
                false,
            ),
            JSON,
        ],
    },
    Tool {
        name: "facade",
        about: "Outer walls by side and wall type: area, share of glass, cladding by material.",
        args: &[model(), SET, OPTION, JSON],
    },
    Tool {
        name: "carbon",
        about: "Kilograms of CO2 of what is built, from the `carbon` of the items of a book like that of prices: \
                by item, for a m2, and what has no value.",
        args: &[
            model(),
            SET,
            OPTION,
            Arg {
                name: "prices",
                kind: "string",
                about: "Price book, relative to the root",
                required: true,
                flag: Some("--prices"),
                path: true,
            },
            JSON,
        ],
    },
    Tool {
        name: "cost",
        about: "Budget from a price book: quantity, unit price and amount per item, total, \
                unpriced elements; optional CSV/XLSX files.",
        args: &[
            model(),
            SET,
            OPTION,
            Arg {
                name: "prices",
                kind: "string",
                about: "Price book, relative to the root",
                required: true,
                flag: Some("--prices"),
                path: true,
            },
            opt("csv", "--csv", "Write the budget as CSV to this path", true),
            opt(
                "xlsx",
                "--xlsx",
                "Write the budget as XLSX to this path",
                true,
            ),
            JSON,
        ],
    },
    Tool {
        name: "schedule",
        about: "Order of building from the `work` lines of a price book: weeks per work and level, \
                money by month. A line of balance, no contract programme.",
        args: &[
            model(),
            SET,
            OPTION,
            Arg {
                name: "prices",
                kind: "string",
                about: "Price book with `work` lines, relative to the root",
                required: true,
                flag: Some("--prices"),
                path: true,
            },
            opt("out", "-o", "Write the bars as SVG to this path", true),
            JSON,
        ],
    },
    Tool {
        name: "people",
        about: "Persons per level, how long they wait for the lifts on a busy morning, how far they \
                walk and how full the stairs are. Reads `people` lines and `shaft lift`.",
        args: &[model(), SET, OPTION, JSON],
    },
    Tool {
        name: "heat",
        about: "U-values of outer walls, roofs, floors, windows and doors from layers and types, their areas, \
                the mean and what loses most; with rooms, the W each room needs on the coldest day (`site cold -12`). \
                A first estimate, no certificate.",
        args: &[
            model(),
            SET,
            OPTION,
            switch("rooms", "--rooms", "What each room needs, in W"),
            JSON,
        ],
    },
    Tool {
        name: "compare",
        about: "Variants of a model side by side (its `option` blocks, or another model or .ifc): \
                levels, gross/net/facade area, concrete, cost, brief, clashes, differences.",
        args: &[
            model(),
            Arg {
                name: "other",
                kind: "string",
                about: "Another model or .ifc to compare with instead of the options",
                required: false,
                flag: None,
                path: true,
            },
            opt("options", "--options", "Only these options: a,b", false),
            opt(
                "swap",
                "--swap",
                "The model itself with one type for another: W30=W30T[,S20=S22]",
                false,
            ),
            SET,
            opt(
                "prices",
                "--prices",
                "Price book (default: the one the brief names)",
                true,
            ),
            JSON,
        ],
    },
    Tool {
        name: "works",
        about: "A model with a `works` line: what of the standing building comes down, what is \
                built, quantities and cost of each.",
        args: &[
            model(),
            SET,
            OPTION,
            opt(
                "prices",
                "--prices",
                "Price book (default: the one the brief names); `map <code> down wall …` prices taking down",
                true,
            ),
            switch("all", "--all", "Every row, not 20 of each part"),
            JSON,
        ],
    },
    Tool {
        name: "changes",
        about: "What a new state of a model has that the old one had not: levels, axes, types, elements \
                new, gone, moved, resized or renamed, quantities, cost by item.",
        args: &[
            Arg {
                name: "old",
                kind: "string",
                about: "Model file or directory as it was issued before",
                required: true,
                flag: None,
                path: true,
            },
            Arg {
                name: "new",
                kind: "string",
                about: "Model file or directory as it is now",
                required: true,
                flag: None,
                path: true,
            },
            SET,
            opt(
                "prices",
                "--prices",
                "Price book (default: the one the brief names)",
                true,
            ),
            JSON,
        ],
    },
    Tool {
        name: "shots",
        about: "The cameras of the model's `shot` lines: place, direction, lens, size, sun, and what \
                is in each picture or not.",
        args: &[model(), SET, OPTION],
    },
    Tool {
        name: "stats",
        about: "Element counts per kind and level, source lines and resolve time.",
        args: &[model(), SET, OPTION, BEFORE, JSON],
    },
    Tool {
        name: "show",
        about: "Elements matching an id or glob (L05/column/*): kind, type, source \
                file:line:col and block, quantities; at most 20 plus a count.",
        args: &[
            model(),
            SET,
            OPTION,
            BEFORE,
            Arg {
                name: "pattern",
                kind: "string",
                about: "Element id <level>/<kind>/<name>, `*` matches any text",
                required: true,
                flag: None,
                path: false,
            },
            JSON,
        ],
    },
    Tool {
        name: "where",
        about: "Which elements one source line makes: count per level and the first ids.",
        args: &[
            model(),
            Arg {
                name: "at",
                kind: "string",
                about: "Source line as file:line, e.g. main.bimowl:29",
                required: true,
                flag: None,
                path: false,
            },
        ],
    },
    Tool {
        name: "edit",
        about: "Replace lines of a model file that still read `old`, then run check on `check` \
                (with `final`: test --final). Several places go into `edits`, in one call.",
        args: &[
            Arg {
                name: "file",
                kind: "string",
                about: "File to edit, relative to the project root",
                required: true,
                flag: None,
                path: true,
            },
            opt(
                "line",
                "--line",
                "Line number (1-based); not needed when the text stands there once",
                false,
            ),
            opt(
                "old",
                "--old",
                "The current text, indentation included; may be several lines",
                false,
            ),
            opt("new", "--new", "Its new text; may be several lines", false),
            Arg {
                name: "edits",
                kind: "array",
                about: "Several places: [{\"line\": 12, \"old\": \"…\", \"new\": \"…\"}, …], lines counted as \
                        before the call; all are replaced or none. One of another file names it first: \"file\", \
                        which then holds for those after it",
                required: false,
                flag: None,
                path: false,
            },
            opt("check", "--check", "Model to check after the edit", true),
            switch("final", "--final", "Run test --final instead of check"),
            ALSO,
        ],
    },
    Tool {
        name: "furnish",
        about: "A first layout for one room that passes the checks: `furnish` lines to change afterwards; \
                says what does not fit. With write they go into the model and check runs.",
        args: &[
            model(),
            Arg {
                name: "room",
                kind: "string",
                about: "Name or use of a room that has no furniture yet, e.g. living",
                required: true,
                flag: None,
                path: false,
            },
            opt("for", "--for", "People, or desks of an office", false),
            opt(
                "as",
                "--as",
                "Sets, e.g. living,dining (default: by the use of the room): living, dining, kitchen, \
                 bedroom, child, study, bath, wc, office, private, meeting, waiting, reception, cafe, hall, landing, utility, store, dressing",
                false,
            ),
            opt(
                "with",
                "--with",
                "Pieces besides, for one room, e.g. shower,washer (a shower in place of the bath)",
                false,
            ),
            switch(
                "dressed",
                "--dressed",
                "Also a panel, curtains, lamps, a plant and a picture",
            ),
            switch("write", "--write", "Write the lines into the model"),
            switch(
                "anew",
                "--anew",
                "With write: in place of what furnishes the rooms named",
            ),
            switch(
                "pipes",
                "--pipes",
                "A bath or wc, furnished or not: of all layouts the one whose waste pipes hang least low, \
                 and whether a ceiling can hide them in the rooms below; if not, also a place for a shaft",
            ),
        ],
    },
    Tool {
        name: "core",
        about: "A stair, a lift and a lobby on every storey of an empty core with walls (`wall W20 loop core`): the lines \
                of the best way to lay them out, by the rules of the model, with doors, hole and guards; or the size it needs.",
        args: &[
            model(),
            Arg {
                name: "region",
                kind: "string",
                about: "The region of the core",
                required: true,
                flag: None,
                path: false,
            },
            opt(
                "persons",
                "--persons",
                "Of the lift (default 8, up to 21)",
                false,
            ),
            switch(
                "no_roof",
                "--no-roof",
                "The stair ends on the topmost storey; without it it goes on to a flat roof, in a house of its own",
            ),
            switch(
                "write",
                "--write",
                "Write the lines into the model and run check",
            ),
        ],
    },
    Tool {
        name: "cars",
        about: "Rows of parking bays laid out between the columns and walls of a level, round its ramp, each bay reached by a car: \
                the lines of the way with most bays; with a ramp, its hole and a gate if none leads there.",
        args: &[
            model(),
            Arg {
                name: "lay",
                kind: "string",
                about: "The level, such as B1",
                required: false,
                flag: Some("--lay"),
                path: false,
            },
            opt(
                "grid",
                "--grid",
                "Before anything is drawn: the grids and the core of the smallest floors that hold so many bays and a ramp",
                false,
            ),
            opt(
                "within",
                "--within",
                "With grid: metres at most, such as 50x40",
                false,
            ),
            opt(
                "column",
                "--column",
                "With grid: side of the columns there (default 600)",
                false,
            ),
            switch(
                "write",
                "--write",
                "Write the lines into the model and run check",
            ),
        ],
    },
    Tool {
        name: "stairs",
        about: "Stairs that are too steep or have no floor before their first step: the lines that make two flights and a \
                landing of them in their core, or in one made longer where nothing stands, with hole, guards and doors.",
        args: &[
            model(),
            switch(
                "mend",
                "--mend",
                "The lines that put them right (also without it)",
            ),
            switch(
                "write",
                "--write",
                "Write the lines into the model and run check",
            ),
        ],
    },
    Tool {
        name: "draw",
        about: "Write floor plans as SVG on an A3 sheet, as a picture to look at, in words (tell), or as layered DXF (cut 1.2 m above \
                the level); returns paths, scale and sizes.",
        args: &[
            model(),
            SET,
            OPTION,
            BEFORE,
            opt(
                "level",
                "--level",
                "Level to draw, e.g. L01 (or all: true)",
                false,
            ),
            switch(
                "services",
                "--services",
                "With level: its ducts, pipes and trays over the plan in grey",
            ),
            switch(
                "works",
                "--works",
                "With `level`, `section` or `elevation`: what stands, comes down and is new on it, for a model with a `works` line",
            ),
            switch(
                "site",
                "--site",
                "The ground floor in its plot, with streets, neighbours and distances",
            ),
            switch(
                "lists",
                "--lists",
                "Doors and windows by type with a picture and their number, and the rooms",
            ),
            switch(
                "areas",
                "--areas",
                "Each storey with its parts numbered, tables of what is built, of the floor ratio and of what one can own",
            ),
            switch(
                "planting",
                "--planting",
                "The plot with a mark on every tree, hedge and bed, their list and what covers the ground",
            ),
            opt(
                "detail",
                "--detail",
                "A type of outer wall: a strip from footing to roof at 1:20 with its layers; of window: sill, head and jamb at 1:10; or all",
                false,
            ),
            opt(
                "room",
                "--room",
                "A room by name or use, e.g. L00/kitchen: its walls from inside, with sizes",
                false,
            ),
            opt(
                "section",
                "--section",
                "Declared section to draw, e.g. S1",
                false,
            ),
            opt(
                "elevation",
                "--elevation",
                "Facade to draw: north, south, east or west",
                false,
            ),
            switch(
                "garden",
                "--garden",
                "With elevation: trees, hedges and somebody for the scale",
            ),
            switch(
                "all",
                "--all",
                "The whole numbered set with a cover, one file each",
            ),
            opt(
                "since",
                "--since",
                "The model as it was at the last issue: clouds round what changed, and the cover says which sheets",
                true,
            ),
            opt(
                "paper",
                "--paper",
                "Largest paper, A3 (default), A2 or A1, where A3 is too small for 1:100",
                false,
            ),
            switch(
                "picture",
                "--png",
                "Answers with the sheet itself as a picture (PNG, also written): look at it instead of reading the SVG",
            ),
            switch(
                "tell",
                "--tell",
                "With level, room, site or all: the sheets in words, at most 15 lines each, no file: what is on each side of the rooms, or at each wall of a room with mm",
            ),
            switch("dxf", "--dxf", "Layered DXF (R2000) instead of SVG"),
            opt(
                "out",
                "-o",
                "SVG/PNG/DXF file (or directory with all)",
                true,
            ),
        ],
    },
    Tool {
        name: "build",
        about: "Write IFC4 (and glTF binary with glb); returns the paths and counts.",
        args: &[
            model(),
            SET,
            OPTION,
            BEFORE,
            opt(
                "out",
                "-o",
                "IFC output path (default <name>.ifc in the root)",
                true,
            ),
            opt("glb", "--glb", "Also write a GLB to this path", true),
            switch(
                "works",
                "--works",
                "The GLB shows what stands, comes down and is new, for a model with a `works` line",
            ),
            opt(
                "analytical",
                "--analytical",
                "Also write an analytical model (IFC, and CSV tables beside it) to this path",
                true,
            ),
            opt(
                "detail",
                "--detail",
                "low (default) or high: window and door frames in the IFC",
                false,
            ),
        ],
    },
    Tool {
        name: "preview",
        about: "Write an axonometric SVG picture of the model or one level; returns the path \
                and size.",
        args: &[
            model(),
            SET,
            OPTION,
            BEFORE,
            opt(
                "out",
                "-o",
                "SVG output path (default <name>.svg in the root)",
                true,
            ),
            opt("level", "--level", "Only this level, e.g. L03", false),
            switch("site", "--site", "With ground, streets and neighbours"),
            opt(
                "shot",
                "--shot",
                "What the camera of this `shot` line sees",
                false,
            ),
        ],
    },
];

/// Whether `p` is a relative path that cannot leave the root.
fn inside_root(p: &str) -> bool {
    let path = Path::new(p);
    !p.is_empty()
        && path
            .components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
}

fn schema(t: &Tool) -> Json {
    let props = t
        .args
        .iter()
        .map(|a| {
            let mut said = vec![
                ("type".to_string(), Json::str(a.kind)),
                ("description".to_string(), Json::str(a.about)),
            ];
            if a.kind == "array" {
                said.push((
                    "items".to_string(),
                    Json::obj([("type", Json::str("object"))]),
                ));
            }
            (a.name.to_string(), Json::Obj(said))
        })
        .collect();
    let required = t
        .args
        .iter()
        .filter(|a| a.required)
        .map(|a| Json::str(a.name))
        .collect();
    Json::obj([
        ("type", Json::str("object")),
        ("properties", Json::Obj(props)),
        ("required", Json::Arr(required)),
        ("additionalProperties", Json::Bool(false)),
    ])
}

/// The command line for a tool call, or a message for the agent.
fn command(t: &Tool, args: &Json) -> Result<Vec<String>, String> {
    let given = match args {
        Json::Obj(kv) => kv.as_slice(),
        Json::Null => &[],
        _ => return Err("arguments must be an object".into()),
    };
    if let Some((k, _)) = given
        .iter()
        .find(|(k, _)| !t.args.iter().any(|a| a.name == k))
    {
        let names: Vec<&str> = t.args.iter().map(|a| a.name).collect();
        return Err(format!(
            "unknown argument \"{k}\" (allowed: {})",
            names.join(", ")
        ));
    }
    let mut line = vec![t.name.to_string()];
    for a in t.args {
        let v = args.get(a.name);
        match (a.kind, v) {
            (_, None | Some(Json::Null)) if a.required => {
                return Err(format!("missing argument \"{}\"", a.name));
            }
            (_, None | Some(Json::Null)) => {}
            ("boolean", Some(Json::Bool(b))) => {
                if *b {
                    line.push(a.flag.unwrap_or_default().to_string());
                }
            }
            ("string", Some(Json::Num(n))) if n.fract() == 0.0 && *n >= 0.0 => {
                if let Some(f) = a.flag {
                    line.push(f.to_string());
                }
                line.push(format!("{}", *n as u64));
            }
            ("string", Some(Json::Str(s))) => {
                if a.path && !inside_root(s) {
                    return Err(format!(
                        "\"{}\": path \"{s}\" must be relative and stay inside the project root",
                        a.name
                    ));
                }
                if !a.path && s.starts_with('-') {
                    return Err(format!(
                        "\"{}\": value \"{s}\" may not start with -",
                        a.name
                    ));
                }
                // a price book outside the root
                let out =
                    |w: &&str| !w.is_empty() && !inside_root(w.trim_matches(['"', '\'', '`']));
                if a.name == ALSO.name
                    && let Some(w) = s.split([' ', '\t', '\n', ';']).find(out)
                {
                    return Err(format!(
                        "\"also\": \"{w}\" must be relative and stay inside the project root"
                    ));
                }
                if let Some(f) = a.flag {
                    line.push(f.to_string());
                }
                line.push(s.clone());
            }
            ("array", Some(Json::Arr(all))) => {
                for e in all {
                    match e.get("file") {
                        None | Some(Json::Null) => {}
                        Some(Json::Str(f)) if inside_root(f) => line.push(f.clone()),
                        _ => return Err("\"file\" must be a path inside the project root".into()),
                    }
                    let text = |k: &str| match e.get(k) {
                        Some(Json::Str(s)) => Ok(s.clone()),
                        _ => Err(format!("each of \"{}\" needs \"{k}\", a string", a.name)),
                    };
                    match e.get("line") {
                        None | Some(Json::Null) => {}
                        Some(Json::Num(n)) => {
                            line.extend(["--line".into(), format!("{}", *n as u64)])
                        }
                        Some(Json::Str(n)) => line.extend(["--line".into(), n.clone()]),
                        _ => return Err("\"line\" must be a number".into()),
                    }
                    line.extend(["--old".into(), text("old")?, "--new".into(), text("new")?]);
                }
            }
            _ => return Err(format!("argument \"{}\" must be a {}", a.name, a.kind)),
        }
    }
    Ok(line)
}

fn text_result(text: String, is_error: bool) -> Json {
    result(text, is_error, Vec::new())
}

fn result(text: String, is_error: bool, pictures: Vec<Json>) -> Json {
    let text = Json::obj([("type", Json::str("text")), ("text", Json::Str(text))]);
    let all = std::iter::once(text).chain(pictures);
    Json::obj([
        ("content", Json::Arr(all.collect())),
        ("isError", Json::Bool(is_error)),
    ])
}

/// The first pictures a command says it wrote, for the agent to look at.
fn pictures(said: &str, host: &Host) -> Vec<Json> {
    let files = said.lines().filter_map(|l| {
        let (file, _) = l.strip_prefix("wrote ")?.split_once(": ")?;
        (file.ends_with(".png") && inside_root(file)).then_some(file)
    });
    let all = files.take(PICTURES).filter_map(|f| {
        Some(Json::obj([
            ("type", Json::str("image")),
            ("data", Json::Str(base64(&(host.read)(f)?))),
            ("mimeType", Json::str("image/png")),
        ]))
    });
    all.collect()
}

fn base64(bytes: &[u8]) -> String {
    const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let part = |i: usize| u32::from(c.get(i).copied().unwrap_or(0));
        let v = part(0) << 16 | part(1) << 8 | part(2);
        for k in 0..4 {
            match k <= c.len() {
                true => out.push(char::from(SIGNS[(v >> (18 - 6 * k) & 63) as usize])),
                false => out.push('='),
            }
        }
    }
    out
}

/// A JSON-RPC error object.
fn error(code: i64, message: impl Into<String>) -> Json {
    Json::obj([
        ("code", Json::Num(code as f64)),
        ("message", Json::Str(message.into())),
    ])
}

/// Answers one request (`Ok` result or `Err` error object).
fn dispatch(method: &str, params: &Json, host: &Host) -> Result<Json, Json> {
    match method {
        "initialize" => {
            let asked = params.get("protocolVersion").and_then(Json::as_str);
            let v = asked
                .filter(|a| PROTOCOL_VERSIONS.contains(a))
                .unwrap_or(PROTOCOL_VERSIONS[0]);
            Ok(Json::obj([
                ("protocolVersion", Json::str(v)),
                (
                    "capabilities",
                    Json::obj([("tools", Json::obj([("listChanged", Json::Bool(false))]))]),
                ),
                (
                    "serverInfo",
                    Json::obj([
                        ("name", Json::str("bimowl")),
                        ("version", Json::str(env!("CARGO_PKG_VERSION"))),
                    ]),
                ),
                (
                    "instructions",
                    Json::str(
                        "bimowl compiles a short text model (.bimowl) of a building. Loop: \
                         edit the model, then check, test (brief), clash and cost. Paths are \
                         relative to the project root. Tools that only read also take an .ifc \
                         file as the model.",
                    ),
                ),
            ]))
        }
        "ping" => Ok(Json::obj([])),
        "tools/list" => Ok(Json::obj([(
            "tools",
            Json::Arr(
                TOOLS
                    .iter()
                    .map(|t| {
                        Json::obj([
                            ("name", Json::str(t.name)),
                            ("description", Json::str(t.about)),
                            ("inputSchema", schema(t)),
                        ])
                    })
                    .collect(),
            ),
        )])),
        "tools/call" => {
            let name = params.get("name").and_then(Json::as_str).unwrap_or("");
            let Some(t) = TOOLS.iter().find(|t| t.name == name) else {
                return Err(error(-32602, format!("unknown tool \"{name}\"")));
            };
            let args = params.get("arguments").unwrap_or(&Json::Null);
            Ok(match command(t, args) {
                Ok(line) => {
                    let (out, ok) = (host.run)(&line);
                    let shown = match line.iter().any(|w| w == "--png") {
                        true => pictures(&out, host),
                        false => Vec::new(),
                    };
                    result(out, !ok, shown)
                }
                Err(m) => text_result(format!("bimowl {name}: {m}"), true),
            })
        }
        _ => Err(error(-32601, format!("method \"{method}\" not found"))),
    }
}

fn response(id: Json, r: Result<Json, Json>) -> String {
    let (key, v) = match r {
        Ok(v) => ("result", v),
        Err(e) => ("error", e),
    };
    Json::obj([("jsonrpc", Json::str("2.0")), ("id", id), (key, v)]).to_string()
}

/// Handles one line of input; `None` for notifications and empty lines.
pub fn handle(line: &str, host: &Host) -> Option<String> {
    if line.trim().is_empty() {
        return None;
    }
    let msg = match json::parse(line) {
        Ok(m) => m,
        Err(e) => {
            return Some(response(
                Json::Null,
                Err(error(-32700, format!("parse error: {e}"))),
            ));
        }
    };
    let id = msg.get("id").cloned();
    let Some(method) = msg.get("method").and_then(Json::as_str) else {
        // a response from the client, or not a request at all
        return id.map(|id| response(id, Err(error(-32600, "invalid request: no method"))));
    };
    let id = id?; // notifications (e.g. notifications/initialized) get no answer
    let params = msg.get("params").cloned().unwrap_or(Json::Null);
    Some(response(id, dispatch(method, &params, host)))
}

/// Serves requests from `input` until it ends, one JSON message per line.
pub fn serve(input: impl BufRead, mut output: impl Write, host: &Host) -> std::io::Result<()> {
    for line in input.lines() {
        if let Some(out) = handle(&line?, host) {
            writeln!(output, "{out}")?;
            output.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ECHO: Host = Host {
        run: &|args| {
            let more = match args.iter().any(|a| a == "--png") {
                true => "\nwrote p.png: 3 bytes\nwrote ../q.png: 3 bytes",
                false => "",
            };
            (args.join(" ") + more, true)
        },
        read: &|_| Some(b"\x89PN".to_vec()),
    };

    fn call(name: &str, args: &str) -> String {
        handle(
            &format!(
                r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{{"name":"{name}","arguments":{args}}}}}"#
            ),
            &ECHO,
        )
        .unwrap()
    }

    #[test]
    fn arguments_become_the_command_line() {
        let r = call(
            "cost",
            r#"{"model":"examples/house","prices":"p.prices","json":true}"#,
        );
        assert!(
            r.contains(r#""text":"cost examples/house --prices p.prices --json""#),
            "{r}"
        );
        assert!(r.contains(r#""isError":false"#));
    }

    #[test]
    fn a_picture_comes_with_the_answer() {
        let r = call("draw", r#"{"model":"m","level":"L00","picture":true}"#);
        let image = r#"{"type":"image","data":"iVBO","mimeType":"image/png"}"#;
        assert_eq!(r.matches(image).count(), 1, "{r}");
        assert!(!call("draw", r#"{"model":"m","level":"L00"}"#).contains("image/png"));
        assert_eq!(base64(b"a"), "YQ==");
        assert_eq!(base64(b"ab"), "YWI=");
    }

    #[test]
    fn paths_stay_in_the_root() {
        for bad in ["/etc/passwd", "../x", "a/../../b"] {
            let r = call("check", &format!(r#"{{"model":"{bad}"}}"#));
            assert!(
                r.contains("inside the project root") && r.contains(r#""isError":true"#),
                "{r}"
            );
        }
        assert!(call("qto", r#"{"model":"m","by":"--json"}"#).contains("may not start with -"));
        let also = |w: &str| call("test", &format!(r#"{{"model":"m","also":"{w}"}}"#));
        for bad in ["cost --prices /etc/x", "areas;cost --prices ../x"] {
            assert!(also(bad).contains("inside the project root"), "{bad}");
        }
        assert!(!also("areas; show L00..L02/door/*").contains("inside"));
        assert!(call("check", r#"{"model":"m","x":1}"#).contains("unknown argument"));
        assert!(call("check", "{}").contains("missing argument"));
        assert!(call("nope", "{}").contains(r#""code":-32602"#));
    }

    #[test]
    fn protocol_errors() {
        let r = handle("{not json", &ECHO).unwrap();
        assert!(r.contains(r#""id":null"#) && r.contains("-32700"), "{r}");
        let r = handle(r#"{"jsonrpc":"2.0","id":"a","method":"x/y"}"#, &ECHO).unwrap();
        assert!(r.contains(r#""id":"a""#) && r.contains("-32601"), "{r}");
        assert_eq!(
            handle(
                r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
                &ECHO
            ),
            None
        );
    }
}
