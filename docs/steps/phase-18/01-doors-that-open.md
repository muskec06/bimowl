# Phase 18 / 01 — Doors that open, stairs one can get on

**Goal:** A passing check means every door and stair can be used. Three of the four live runs of phase 17 pass and cannot be:
- `homes-new/haiku-4`: the stair starts at the outer wall with no floor before its first step; the entrance opens into it.
- `plot-new/haiku-1`: the same, and at the top the stair arrives at the outer wall; the kitchen door is under its landing.
- `plot-new/sonnet-1`: the door of the WC is under the landing of the stair, about 1.5 m high.

**To do**
- Warn of a stair with no free floor before its first or after its last step (as deep as the stair is wide), and why one cannot stand there: a wall, a door leaf, an edge.
- Warn of a door or opening with less than head height over the floor beside it (stair, landing, beam, sloping roof), on both sides; the map of places (`paint` in bimowl-lint access.rs) takes a stair from below as shut where it is lower than that.
- Warn of a leaf that meets a stair or a column, and of two leaves that meet; judge by the arcs `draw` draws. A partition that meets a window in its glass (`homes-new/haiku-4`, bedrooms).
- Run over all examples, fixtures and recorded eval runs: a run that now fails keeps its place, marked as such.
- The site of a stair in docs/FORMS.md and the prompt card shows a flight that leaves that floor free.

**Done when:** the three runs are named by the check, examples are clean, a test by hand for each warning.

**Out of scope:** Widths for wheelchairs by a country's rules (`rules` packs).
