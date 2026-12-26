# Phase 15 history

### phase-15/01-homes — done (d633d27)
- What exists: crates/bimowl-homes (`homes`, `measure` -> `Size`, `same`, `strays`), `home` lines (`Project.homes`), `room_group`, `poly::without`, CLI homes.rs, `Subject::Home`, W0555/W0556, one IfcZone per home (`zones` in ifc-validate.py)
- Next step will use: `Home.rooms`/`open` as places in `Project::elements`; assets/rooms.txt groups
- Run: `cargo run -q -p bimowl-cli -- homes examples/residential-6`
- Decision: D-156 (areas by PAİY 4(1)ğ)
- Open: not in docs/AGENT-PROMPT.md (full; runs of the evals hang on it) nor an MCP tool; plaster is not taken off

### phase-15/02-drawn-furniture — done (1e44c28)
- What exists: bimowl-draw symbols.rs (`symbol(shape, size, side, colours)` -> drawing and shadow), colour.rs (`define`, `lay`, `laid`, patterns), seven new shapes, `Frame.left`, `furniture::outline`/`open`, `PieceType::arm`
- Next step will use: `colour::sheet` (rooms, pieces, `define`), `bimowl_homes::homes`/`measure`
- Run: `cargo run -q -p bimowl-cli -- draw tests/fixtures/flat --level L00 --colour warm --by finish --style japandi -o flat.svg`
- Decision: D-157
- Open: the layout search (bimowl-layout sets.rs) does not choose the new shapes yet

### phase-15/03-sales-plan — done (1c414a7)
- What exists: bimowl-draw sales.rs (`cut` -> `Cut` with clip polygons, order, entrance; `beside`, `plan_of_floor`), `colour::home_svg`, `By::Home`, CLI `draw --home`, `office "…" logo "….svg"` (`Project.office`), E0147
- Next step will use: `colour::home_svg`/`plan_svg` and `svg::svg` texts as input of a PDF writer; subset: path, rect, use, pattern, clipPath, text, image
- Run: `cargo run -q -p bimowl-cli -- draw examples/residential-6 --home L02/flat-1 -o flat.svg`
- Decision: D-158
- Open: homes of one floor get eight tints in turn; a name on two levels needs `L02/flat-1`

### phase-15/04-pdf — done (783b0d7)
- What exists: crate bimowl-pdf (`pdf(&[svg], title) -> Pdf{bytes, missing, skipped}`; font.rs, path.rs, style.rs, xml.rs), CLI `Pages` (`draw … --pdf` or `-o x.pdf`, also --colour and --home), scripts/pdf-check.py (pdfium)
- Next step will use: `Pages`, `bimowl_pdf::pdf` with sheets of `colour::home_svg` and new cover and table sheets
- Run: `cargo run -q -p bimowl-cli -- draw examples/house --all -o house.pdf`
- Decision: D-159
- Open: blurred shadows are plain ones in a PDF; the file is not compressed (30-page tower 0.7 MB); text is searchable, letters like ş by /ActualText

### phase-15/05-catalogue — done (66d893b)
- What exists: `bimowl_draw::catalogue::catalogue(p, g, pal, &Extra{logo, cover, by}) -> Vec<(name, svg)>`, CLI `catalogue` (homes.rs `catalogue`, `book`), `bimowl_homes::groups`, pictures in PDFs (picture.rs), example examples/bend (six types at a bend) with its catalogue in the gallery
- Next step will use: `Sheet::blank/done/office` (colour.rs), `Pages`/`book` for the PDF, `Extra.cover` as the way a picture gets in
- Run: `cargo run -q -p bimowl-cli -- catalogue examples/bend -o flats.pdf`
- Decision: D-160
- Open: `rooms`, `door … between` and `balcony` now work on turned grids (golden turned-rooms); the picture `bend-street` is made by CI after the push

### phase-15/06-boards — done (2787b87)
- What exists: `board <name> [calm|modern] [A3|A1] [title "…"]: shot …, plan …, home …, section …, view south, figures` (core `Project.boards`, E0148); bimowl-draw `board.rs` (`Shown`, `rows`, `board`); bimowl-glb `svg::write_side` on `shots::straight`; CLI `board <model> [name] [--pictures folder] [-o x.pdf|x.svg|folder]`.
- Boards stand in examples/bend (sales, drawings), examples/office, tests/fixtures/flat and hall; `gallery.json` key `board`.
- Next step will use: a `board` line in the villa, `board` in its gallery entry.
- Run: `bimowl board examples/bend sales -o sales.pdf`
- Decision: D-161. PDF: drawings inside a drawing keep names of their own (furniture was mixed up).
- Open: a rendered picture must be JPEG or PNG; the gallery has WebP, so its board shows the drawn shot. Sections on boards are lines only.

### phase-15/07-villa — done (574894a)
- What exists: `site pool|paving <side> gap … size …x… [at …] [rim …]` (core `Patch`, `Project::patch`; bodies `pool.1`, `pool.1.rim`, `paving.1` in bimowl-geom site.rs; look `pool`; E0031 beyond the plot or across the edge of a paving); examples/villa (two storeys, furnished, brief 9/9, no warnings, no clashes); gallery entry `villa` with its board (the one after the Villa Savoye is `savoye` now).
- `home` on a board shows every level of a home, each with its own rooms.
- Next step will use: `Home`, `Size.sides`, price books for prices of homes; `shots`' sun for hours of sun.
- Run: `bimowl board examples/villa -o villa.pdf`
- Decision: a railing of glass has `material glass`; masonry, not brick, for bearing walls: `structure` counts brick as a facing.
- Open: plans do not show pool and paving; the coloured plan of an upper floor shows a stair well empty (no steps from below); depth of a pool is not modelled.

### phase-15/08-prices-and-sun — done (22f6904)
- What exists: `bimowl_homes::sun::hours(p, g, &[(Home, Size)])` (days `DAYS`), `Size.lights`; `bimowl_cost::sale` (`Unit`, `Rule`, `Offer`, `sale`), `Book.sales/round`; CLI `homes --sun --prices <book>`, also in `--csv` and `--json`; sums in `cost`, `schedule`, `compare` (homes.rs `offered`, `beside`); examples/homes.prices.
- Next step will use: `homes --json --sun --prices` for the data of the page; `homes::sized`, `asked`.
- Run: `bimowl homes examples/bend --sun --prices examples/homes.prices`
- Decision: D-162
- Open: sun only for living rooms; ground that rises (it is flat in the model) and trees do not shade; boards and catalogue do not show sun or price yet.

### phase-15/09-choose-a-home — done (02d97ae)
- What exists: `bimowl catalogue <model> --web [--prices <book>] [--state <file>]`; crate bimowl-page (`write(p, g, &[(Home, Size)], &Extra)`, `deflate`, page.html, page.mjs); `bimowl_homes::state` (homes.state, E0210, W0206); web/viewer.mjs `mark(list, through)` and the place in `onpick`; bimowl-draw `board::floors` (each floor drawn once), `board::title`; words of the page in assets/rooms.txt.
- Next step will use: `node scripts/viewer-check.mjs --only choose` for one part of the browser check.
- Run: `bimowl catalogue examples/bend --web -o homes.html`
- Decision: D-163
- Open: the page carries the viewer under the AGPL (notice and link in it); settled by D-164. The program was not tried on a real phone. A home at the back is seen through the building, the camera does not turn to it.

### phase-15/10-phase-end — done (278d6b2)
- What exists: agent task homes-new (six homes to sell) with a reference and two live runs, second runs of residential-sales; `forms homes` (also `forms board`); E0105 says how a second bedroom keeps its use; a drawn shot on a board is widened, no longer cut above and below (bimowl-cli board.rs `shot`); NOTICE.md permission for made pages; docs/steps/phase-16/ 01 to 05.
- Next step will use: `test` in crates/bimowl-cli, `Size` of bimowl-homes, scripts/eval-live.py
- Run: `python3 scripts/eval.py homes-new`
- Decision: D-164 (pages written by `catalogue --web` may be published under any terms)
- Open: docs/RELEASE.md (owner); AutoCAD, Revit and phone trials (owner); a balcony door without glass is not noticed (put into phase-16/01)

## Phase 15 steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-homes](../steps/phase-15/01-homes.md) | done | d633d27 |
| [02-drawn-furniture](../steps/phase-15/02-drawn-furniture.md) | done | 1e44c28 |
| [03-sales-plan](../steps/phase-15/03-sales-plan.md) | done | 1c414a7 |
| [04-pdf](../steps/phase-15/04-pdf.md) | done | 783b0d7 |
| [05-catalogue](../steps/phase-15/05-catalogue.md) | done | 66d893b |
| [06-boards](../steps/phase-15/06-boards.md) | done | 2787b87 |
| [07-villa](../steps/phase-15/07-villa.md) | done | 574894a |
| [08-prices-and-sun](../steps/phase-15/08-prices-and-sun.md) | done | 22f6904 |
| [09-choose-a-home](../steps/phase-15/09-choose-a-home.md) | done | 02d97ae |
| [10-phase-end](../steps/phase-15/10-phase-end.md) | done | 278d6b2 |
