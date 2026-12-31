# Phase 36 / 02 — What a year needs

**Goal:** Heat a building needs in a year, in kWh and kWh/m2, as a first estimate one can follow.

**To do**
- The months of the place are said in the model: `site months -1 1 6 …` (mean degrees outside), sun by direction if one has it; or read from an EPW file the user has beside the model (D-259 holds).
- Month by month (EN ISO 13790): losses through the envelope and by air, gains of sun by windows (area, direction, `g` of the type) and of people and lamps, the share of gains that is of use.
- `bimowl heat --year`: by month, by what loses most, by home; what is assumed is said in the answer.

**Done when:** a building worked out by hand comes out the same; docs/HEAT.md says what is left out.

**Out of scope:** Cooling, hot water, boilers and heat pumps, primary energy, any class of a certificate.
