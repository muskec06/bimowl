# Phase 35 / 05 — Rules and a list

**Goal:** The regulation as rules, a sheet and a list for a program of acoustics.

**To do**
- `rules tr`: `rule quiet` for the rooms of class I of table 2.1 (class rooms, libraries, meeting rooms, dormitories, wards) from plant, sports, music, restaurants, shops; without W0005 for uses the model has not.
- `rule room sound min DnT 52 with C between home and others`, W0615, judged by `bimowl_sound::rooms`; a value "at most" that is too low is told, one that is high enough is not said to pass.
- `rule room steps max 53 between home and others`, judged by `bimowl_sound::rooms` (`Step::level`); beside and aslant (5 dB less, only by heavy walls) if simple.
- Class C of tables 3.4 and 3.5 in `rules tr`, once table 3.5 of 2018 is read (numbers.md); class D for `works`; 14 dB less with a door.
- `draw --sound`: walls in the colour of their decibels, weak ones red, as with fire.
- CSV of pairs: rooms, areas, volumes, types, values.

**Done when:** docs/RULES.md names each article and what is not judged.

**Out of scope:** Echo in rooms (annex 6).
