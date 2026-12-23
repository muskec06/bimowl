# Phase 12 / 02a — Staged pictures: light and ground

**Goal:** One word on a shot makes a picture that can be shown: `shot plaza … mood dusk`.

**To do**
- Words: at least `day` (as now), `dusk`, `overcast`. The shot line stays one line.
- CC0 sky pictures of Poly Haven, listed with SHA-256 in assets/, fetched by `bimowl assets fetch`;
  without them the plain sky stays and the command says so.
- Wet or dry ground (few puddles: many read as a sea), bevelled edges, lamps under the slabs on a grid
  of 2.8 m, whole bays on or off, warm and neutral, the same choice at every run (no random seed).
- Look at every picture before the step is called done; send the owner before and after.

**Known:** 1920x1080 with 128 samples took 250 s on 4 CPU cores in the trial (2026-12-23).

**Done when:** podium-tower and house render at dusk and by day; `--draft` stays under a minute; the
scene file is the same at every run; push. No picture in git.

**Out of scope:** Surroundings (02b), furniture (02c), AI enhancement (a cost decision).
