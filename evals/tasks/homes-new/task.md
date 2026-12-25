Design a small apartment house to be sold home by home from its brief (`brief.req`), as a new bimowl model in
`main.bimowl`. It stands in Istanbul (latitude 41.03, longitude 29.02, zone 3), its long side to the south. Three storeys with two
homes each, one the mirror of the other, either side of a landing with a stair; no lift. Every home has a living room with a balcony to
the south, a kitchen, two bedrooms, a bath and a hall that the entrance door opens into; every room but the hall and the bath has a window.
Name the rooms by their home (`flat-1`, `flat-2` on each level) and say that all homes are of one type, A. A concrete frame, brick outside,
its foundation, a flat roof with a parapet. For the sale define a shot `street` from the south-west and an A1 board `sales` with that shot, the
plan of the ground floor, one home, the south side and the figures. The living rooms must have sun on 21 December. Finish when `check` (without
warnings), `test . --final` and `clash` are clean; the brief cannot see homes, sun or board, so look at `./bw homes . --sun` and
`./bw board . sales` too.
