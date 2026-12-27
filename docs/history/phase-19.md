# Phase 19 history

### phase-19/01-a-way-to-every-door — done (c1337eb)
- What exists: bimowl-lint falls.rs (W0571 doors, W0572 edges of holes; `drop`: how far one falls at a point), street.rs (W0573; `Walk`: raster of the plot with all heights to stand on), stairs.rs (W0566 sees railings too)
- Mended: five examples lacked guards (house, office, courtyard, podium-tower, round-tower), seven references, two blocks of docs/FORMS.md; four recorded runs fail now
- Next step will use: `at` of doors on a `loop` (north and west count from the far end), `into`, bimowl-geom doors.rs `leaves`
- Run: cargo test -p bimowl-lint falls; bimowl check examples/house
- Decision: D-188
- Open: paving with a level far from the storey is missing on its plan (slope-new/reference, L00); savoye fixture has open ramp edges, left as it is; no guard on the flights themselves
