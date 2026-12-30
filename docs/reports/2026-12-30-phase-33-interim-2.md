# Phase 33, second interim report (2026-12-30)

**Done since the last one:** 04b colours of light in 3D and on the web page, 05a a lamp from a folder, 05b glare and the curve of a lamp, 06a cases with an answer, 06b held against Radiance.

**What one can do now**
- See how bright a floor is in colours, on the web page by one button, and click a room for its numbers.
- `light --choose lamps --room office --lux 500 --even 0.6 --glare 20 --write`: the lamp of the fewest watts that does, into the model.
- Look up how right the numbers are: docs/LIGHT.md.

**Numbers**
- Against Radiance in one plain room of 8 x 5 m with three kinds of lamps: the mean within 1.1 %, no place farther off than 1.8 %.
- Against formulas: 0.5 % (a bright rectangle), 2 to 3 % (a bright ceiling), 2 % (a closed box).
- A clean Opus chose the right lamp for the office in one command; it asked for a limit of glare and for a word on other levels, both added.

**Not known**
- Files of real makers: none tried, the owner has them to give.
- Glare against another program; rooms with corners and columns against another program.
- What the texts of EN 12464-1 and CIE 117 say beyond the public formula: not read.

**Next:** 07, the end of the phase: live runs, plan of phase 34 (fire).
