# bimowl progress report — 2026-12-28 — phase 21 interim

## Summary
Four steps of phase 21 are done: one call answers what took five, the plans that live runs drew badly are readable, landings and
baths are checked for their edges and sockets, and `bimowl heat` tells what a building lets through. The most important finding:
roofs and ground floors of nearly every example are bare concrete; the villa lost 1,475 W/K without insulation there and loses 305 with it.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01 one answer | 1a76014 | faults beside unreadable lines, `forms a b c`, `<command> --help`, all plans in words in one call |
| 02 plans left over | 95df6c2 | bubbles of near axes stand apart, no size written twice, texts beside furniture, equal storeys share a size |
| 03 edges and points | 9df1e61 | open edges round landings (W0577), sockets over a bath (W0576), drains and lights with their distances on room sheets |
| 04a heat | HASH2104A | new crate `bimowl-heat`: U-values of the envelope from layers and types; the villa has insulation |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 517 passed | 508 (phase 20) | green |
| U-values of a wall, roof and floor against a sum by hand | agree to 0.0005 W/m2K | — | agree |
| Villa: mean U of the envelope | 0.49 W/m2K | 2.38 with bare slabs | limits in 04b |
| Agent eval | 61/118 runs pass on 24 tasks | 61/118 | |

## New decisions
- D-207: conductivities are usual values by material word, a model's `conducts` line or a type's `u` wins; what is assumed is marked

## Risks and open questions
- The standards (TS 825:2024, EN ISO 10456) have to be bought and were not read; values come from papers and tables that quote them → owner, if a permit is to rest on them
- `masonry` counts as solid brick, so hollow brick looks worse than it is until a model says `conducts masonry 0.33`

## Next
- 04b limits by climate zone, `ThermalTransmittance` in the IFC; 05 ground in the IFC; 06 phase end
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials
