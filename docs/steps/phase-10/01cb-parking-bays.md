# Phase 10 / 01cb — Parking bays

**Goal:** Rows of parking bays by name, counted and checked.

**To do**
- One line per row: where it runs, on which side the aisle is, bay size; columns, walls and ramps
  inside a bay take that bay away.
- A check that the aisle beside a row is wide and free enough, with a limit the user can set.
- Drawn in plan, count per level in `stats` and `qto`, `require parking >= 60` in `brief.req`.
- Sizes: Otopark Yönetmeliği 2018 asks at least 4.90 x 2.40 m, 3.50 m wide for disabled users
  (read from secondary pages: check the text before naming it in the docs).

**Done when:** the parking level of the trial model has rows on both sides of an aisle, a bay with
a column in it is not counted, goldens are in place; push.

**Out of scope:** Slanted bays, charging points, traffic simulation, ventilation.
