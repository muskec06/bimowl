<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Copyright (C) 2026 Mustafa Keceli -->
# Heat and damp: what is reckoned and how right it is

bimowl finds early where a wall is thin, cold or wet inside. It is no certificate and takes the place of nobody who signs (D-009).

## What there is
| You ask | Command | It rests on |
|---|---|---|
| What does each wall, roof and window let through? | `bimowl heat <model>`, W0578 | thickness of layers, W/mK by word or `conducts`, `u` of windows |
| What does each room need on the coldest day? | `bimowl heat <model> --rooms` | the same, `site cold -12`, air by the hour |
| Does water gather inside a wall or roof? | `bimowl heat <model> --damp`, W0616 | the same layers, how vapour gets through each |

## Damp in a wall
In winter vapour goes outward through the layers. Where they are colder than the vapour bears, water stays between them; in summer it goes again.
```
wall               BR          0.41 gathers between brick and wool (max 1.0), dry again after 45 days
roof               S24         stays dry inside it
```
- The method is that of two periods (Glaser, DIN 4108-3): 90 days of 20 degrees inside with 1168 Pa of vapour and -5 outside with 321 Pa,
  then 90 days of 1200 Pa on both sides and 1700 Pa where the water is, 2000 Pa under a roof.
- At most 1.0 kg/m2 may gather, 0.5 where neither layer beside it takes up water, and 90 days have to dry it. `check` warns with W0616.
- `--damp` tells too where the inner face is under 12.6 degrees on such a day: there mould grows long before a wall is wet (DIN 4108-2).
- How much a layer holds vapour back is a number, mu: so many times as much as air of the same thickness. The list by word is in
  [LANGUAGE](LANGUAGE.md); `vapour brick 8` says another, `vapour foil sd 100` the metres of air that a foil is worth.
  Of two usual values the one counts that is worse: the lower inside of the water, the higher outside of it.
- Put a foil on the warm side, or the insulation outside.

## What it is checked against
The three examples of DIN 4108-3 as [ubakus.de](https://www.ubakus.de/berechnung-des-feuchteschutzes/) retells them:

| Example | Gathers, kg/m2 | Ours | Dry after days | Ours |
|---|---|---|---|---|
| wall of wood with wool | 0.269 | 0.270 | 36.7 | 36.9 |
| flat roof | 0.032 | 0.031 | 80 | 79 |
| old wall with wool inside | 0.872 | 0.869 | 24.5 | 23.0 |

The days of the last are 6 % off: there water lies in a zone and not in one plane, which we dry from its middle.

## What is left out
Rain and splash, water built in, damp from the ground, wind through gaps in a foil, corners and other cold bridges, baths and pools, what a material
stores and draws. A roof that is planted or has its water above the insulation, and wood outside a tight layer, ask for a simulation hour by hour.

## Where the numbers come from
| Number | From | Sure? |
|---|---|---|
| pressures, days, limits, resistance of surfaces | DIN 4108-3 as ubakus.de tells it | read there; the text itself not |
| mu by word | ISO 10456 and DIN 4108-4 as the [German Wikipedia](https://de.wikipedia.org/wiki/Wasserdampfdiffusionswiderstand) prints them | read there; `glass` and metals as good as tight, `gravel`, `soil` a wide guess |
| 2.0e-10 kg/(m s Pa) through air | known by heart | the examples come out right with it |
| 12.6 degrees for mould | DIN 4108-2, known by heart | a common number |
