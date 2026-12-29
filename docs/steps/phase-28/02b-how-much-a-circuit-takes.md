# Phase 28 / 02b — How much a circuit takes

**Goal:** Whoever has another rule writes it; ours name their source.

**To do**
- `rule circuit lights max 9`, `rule circuit sockets max 7`, and the least number of circuits by the area of a home; `check` warns where a home has fewer.
- Read the text: article 52 of the Turkish rules for electricity in buildings (lexpera serves it in parts, mevzuat.gov.tr has it whole), today known from a commentary of EMO alone: 9 lights, 7 sockets, lights and sockets apart. DIN 18015-2 (a table of Hager): at least 3 circuits up to 50 m2 of a flat, 4 to 75, 5 to 100, 6 to 125, 7 above. They go to `rules tr` and `rules de` with what was read and what was not.
- Article 51 says a board stands inside the home, not on a landing (a summary, to be read): a note where it does not.
- `furnish` proposes a place for the board near the entrance.

**Done when:** `rules tr` and `rules de` have their lines, tested on `flats-40`.

**Out of scope:** Loads, breakers, cable sizes.
