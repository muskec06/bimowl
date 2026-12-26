# Phase 17 / 02 — What the plot allows

**Goal:** The first question about a plot is how much may be built on it; bimowl knows the plot and the building and does not answer.

**To do**
- Measures of the plot: area covered, share of it, floor area above ground and its ratio to the plot, distance of the building to each side;
  a line each in `stats` or a command of its own. What counts as covered and as floor is written down once (balconies, terraces, storeys below ground).
- In a brief: `require coverage <= 40 %`, `require floor ratio <= 1.5`, `require setback north >= 5 m`. Numbers are the client's; none of bimowl's own.
- `draw --site` shows the line up to which one may build and a small table of these figures.
- `forms site`, the prompt card if it fits its limit.

**Done when:** villa and bend agree with a hand calculation; a brief that asks for less than is built fails with the number; push.

**Out of scope:** Zoning rules of a town or country; plots that are no rectangles.
