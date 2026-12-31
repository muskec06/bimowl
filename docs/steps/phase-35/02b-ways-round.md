# Phase 35 / 02b — Ways round

**Goal:** What goes round the wall through floors and side walls, so that DnT,w is an estimate for the building.

**To do**
- The simplified model of EN 12354-1 (ISO 15712-1) as an open guide has it: National Research Council Canada, "Guide to calculating airborne sound transmission in buildings", 2nd edition 2016 (RR-331), section 2.4, equations 2.4.1 to 2.4.3 (<https://nrc-publications.canada.ca/eng/view/object/?id=74d6f3a0-fb04-4b01-99d2-f6a24c7791fc>).
  Path ij: `Ri/2 + Rj/2 + Kij + 10 lg(S / lij)`, three paths at each edge, all added up with the direct one.
- Kij of rigid junctions by M = lg(mass of what crosses / mass of the element). The guide prints values, not the formula: cross 6.1 / 11.6 (Ff) and 8.8 (Fd, Df) for 238 and 345 kg/m2, T 3.6 / 5.7 / 8.1 and 5.7 to 5.8. Any formula used must give these.
- Only where all parts are heavy (masonry, concrete) and joined; else a loss the user types (`sound round 5 by "…"`), or the output says that ways round are missing.
- `rule room sound min DnT 52 with C between home and others`, W0614.

**Done when:** examples 2.4.1 (47) and 2.4.2 (51) of the guide agree within 1 dB.

**Out of scope:** Linings, elastic layers, light frames; facades.
