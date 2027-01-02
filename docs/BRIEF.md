# bimowl brief: requirements as tests

A brief states what the building must achieve; `bimowl test` (phase-3/02) checks the model
against it. It lives next to the model as `<dir>/brief.req` and is the client's, not part of
the model (D-002). Same line style as the language: one statement per line, `#` comments,
`"quoted text"`. Examples: examples/*/brief.req; every form: tests/golden/brief/ok.req.

```
brief "Tower 30"                          # name (warning W0301 if missing)
prices "../sample.prices"                 # price book, needed for `cost`
require levels >= 30
require height <= 110 m                   # elevation of the top level
require elements column >= 1000           # number of elements of a kind
require space type office area >= 45000 m2          # sum of a qto measure
require wall material concrete volume >= 1200 m3
require level L01..L29 count door >= 4    # per level: every matching level must pass
require parking >= 60                     # bays that fit, not rows (docs/LANGUAGE.md)
require grid x spacing <= 8.1 m           # every spacing between neighbouring axes
require space type plant area >= 2 % of gross       # share of the gross floor area (see `compare`)
require home 2+1 count >= 12              # homes with two bedrooms and a living room
require home type A net >= 60 m2          # every home of the type; also gross, balcony
require coverage <= 40 %                  # of the plot, `site ground`
require floor ratio <= 1.5                # floor area above ground for each m2 of plot
require setback north >= 5 m              # from the building to that side of the plot; without a side: to each
require structure warnings = 0            # load path and pre-sizing (docs/LANGUAGE.md)
require cost <= 320000000                 # budget total in the book's currency
require carbon <= 400 kg/m2                # CO2 of what is built by the `carbon` of that book, for a m2 gross; or `<= 900 t`. `test` names what the book has no value for
```
- Comparisons: `= != < <= > >=`.
- `<number> % of gross` after an area compares it with the gross floor area of the model, the
  one `compare` shows. bimowl has no shares of its own: the number is the client's (D-094).
- `home [<n>+<n>] [type <glob>] [level <glob>] count|net|gross|balcony` asks for homes as `bimowl homes` finds them
  (docs/LANGUAGE.md "Homes"). An area must hold for each of them, and there must be one.
- `coverage`, `floor ratio` and `setback` measure what the building takes of its plot; `bimowl stats` prints them,
  `draw --site` shows them in a table with what this brief allows and the line up to which one may build. The limits are
  the town's or the client's, bimowl has none (D-172). A storey counts to the outside of its walls and columns, as far as a
  floor or roof lies over it: stair wells and shafts count, a hole of more than 12 m2 does not, nor a balcony, a
  terrace under the sky, paving or a pool, nor a storey more than 1 m under the ground. `coverage` is the ground under all
  storeys together, `floor ratio` their sum. Towns count otherwise in places (balconies, cellars, lift shafts): compare first. It is not
  the gross area of `compare`, which goes to the edges of the slabs without wells.
- An area sum counts a space inside another counted one (a room of a flat) once.
  A room that stands in a much larger one (a round cinema in a hall) is no part of it: its floor
  is taken out of the larger one, here as in every report.
- `height` goes to the top level; `--final` says so when a pitched roof goes higher, and what a
  room is between its walls when that is less than as drawn.
- Filters after a kind: `type <glob>` (for spaces `usage` is the same), `level <glob>`,
  `material <glob>`; `*` matches any text. Levels in `level …` take a glob or a range
  `L01..L29`.
- Measures are those of `bimowl qto` (docs/PRICEBOOK.md table). Values carry the measure's
  unit: lengths `mm`, `cm` or `m` (stored in m), areas `m2`, volumes `m3`; counts and cost
  have none. The unit may be attached (`110m`) or a separate word.

Early in a design (docs/LANGUAGE.md "Massing and stages") a requirement that more elements could
still meet, or still break, is not failed but listed as `later: brief.req:8 … (now 0)`: at least
100 columns with none yet, a cost limit not reached yet. Space areas of a use that has massing
are judged at once, on gross areas. `--final` makes every `later` a failure and also
runs `check` and `clash`: its last line is `done: …` (exit code 0), or `not done, left: …`. Check
warnings are named there but do not fail it. In `--json` such a result has `"pass": null`.

Diagnostics: E0301 syntax or unknown subject/statement, E0302 bad comparison, E0303 bad
number or unknown unit, E0304 wrong unit for the subject, E0305 unknown kind, E0306 measure
not available for the kind, E0307 `cost` or `carbon` without `prices`, E0308 `brief`/`prices` given
twice; W0301 no name.

Running: `bimowl test <file|dir> [--brief <file>] [--final] [--also "<report>; …"] [--json]` prints one located error per
failed requirement (`brief.req:7:1 error T0001 space type office area is 45,722.88 m2,
required >= 50,000 m2`; per-level failures list the levels: `1 on L00; 4 on L15`) and one
summary line `12 passed, 1 failed`; exit code 1 on any failure. A cost over the budget comes with
`hint: 936 m2 of floor for 280 m2 of rooms asked for; consulting has 324 of 100, …`: the gross floor against the sum of the
`space type … area >=` lines, then the uses more than a quarter over theirs. The price book path is
relative to the brief (E0309 if it has errors). With `--final` the numbers of the reports stand before the last line, a line each, where
the model asks for them: `measured:` (what is held against a limit), `areas:`, `heat:`, `cooling:`, `light:`, `sound:`, `air:`, `power:`. CI runs it on every example.
