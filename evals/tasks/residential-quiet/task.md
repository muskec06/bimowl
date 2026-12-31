This block of flats was drawn without a thought of noise; its types say no dB. An acoustician asks for class C of the Turkish regulation (`rules tr` in the model has its limits from room to room and for steps) and gives you what makers have tested:

| Part | Tested |
| --- | --- |
| concrete 200 mm | Rw 57 (C -2; Ctr -6) |
| masonry 250 mm, plastered | Rw 55 (-2; -6) |
| gypsum wall 100 mm, one row of studs | Rw 42 (-3; -9) |
| gypsum wall 120 mm, one row of studs, double boards | Rw 50 (-3; -9) |
| gypsum wall 205 mm, two rows of studs, double boards | Rw 64 (-3; -9) |
| concrete slab 250 mm, bare | Rw 61 (-2; -6), Ln,w 67 |
| the same with a floating screed (60 mm on 30 mm of insulation) | Rw 66 (-2; -7), Ln,w 67 of the bare slab, less 28 dB by the screed |
| door as in the model | Rw 27 (-1; -3) |
| door with seals on four sides, 1000x2200 | Rw 42 (-2; -5) |
| steel hatch with seals | Rw 40 (-1; -4) |

- The types say these values (source: "test, given by the acoustician"); other values are not to be made up. Balcony slabs and lift doors need none.
- Between two flats, a flat and the corridor or the stair, a flat and a shop, `check` finds nothing louder than the rules allow (W0615), and no wall there stands open to the next room. Steps from the flat above keep the limit too.
- Stair, lift, risers and facades stay where they are; walls may grow and cost a little floor. Rules are not weakened. If something cannot be reached with these parts, leave it told, say so in your report and why.

Work in `main.bimowl`, `types.bimowl` and `floors/`. Finish when `check` has no warning but those you explain, `test . --final` is clean, and you have looked at the plan of sound (`draw . --level L01 --sound -o sound.png`).
In your report say what you changed, what stays open, and what somebody who signs for acoustics has to look at.
