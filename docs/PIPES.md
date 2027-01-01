# Pressure in pipes

A first estimate for choosing and comparing, no design of a heating (D-009). Ways and sizes are found by bimowl (docs/LANGUAGE.md, heating pipes).

## The pump of a heating
`bimowl heat <model> --pipes` ends each boiler with what its pump has to give:
```
  pump: 1.01 m3/h at 29 kPa; 14.1 kPa of them in the pipes to L01/piece/villa.master.radiator and back, the way that takes most
```
- **Water:** the watts of the radiators over 4180 J/kgK and the 10 degrees between flow and return.
- **Friction:** Darcy and Weisbach for each piece of the way by its size and the water in it, there and back; 64/Re where it runs quietly, Blasius (0.3164 / Re^0.25) beyond Re 2320.
- **More than friction:**

| Taken for | Value | From |
|---|---|---|
| water of 50 C | 988 kg/m3, 0.554 mm2/s | handbooks, known by heart |
| bends and tees | half of the friction again | assumed |
| a radiator with its valve | 5 kPa | assumed, usual for valves that share the water |
| a boiler with its filter | 10 kPa | assumed: its maker says it |

- `--json` has `pump` with `m3/h`, `kPa`, `pipes_kPa` and `to`.

## Boiler, hot water and vessel
Under the pump `heat --pipes` says what has to stand there:
```
  boiler: 8.9 kW for its rooms at 0 C outside; hot water for 5 persons: 21.9 kW as it runs, or a tank of 200 l (40 l each a day) with 3.9 kW in 3 hours
  vessel: 12 l with 0.7 bar before filling, for 78 l of water up to 4.1 m over it
```
- **Boiler:** W the rooms of its homes need on the coldest day, in a building without homes all rooms (`heat --rooms`, `site cold`). Hot water goes before the radiators, so it needs the larger of both, not the sum.
- **Persons:** one for each bedroom or study of a home and one more. **Assumed:** 40 l of 60 C a person a day; a tank is warm again in 3 hours, from 10 to 60 C.
- **As it runs:** a shower of 0.15 l/s in each home, from 10 to 45 C, as many as run at once by the curve below: 22 kW for one home.
- **Vessel:** water in pipes by their size, 3.5 l for each kW of radiators, 3 l in the boiler. It grows by 2.27 % up to 70 C, 0.5 % or 3 l are kept for losses; before filling it has the height over it and 0.3 bar,
  0.7 at least, and is full at 2.5 bar, under a valve of 3. Sizes are those one can buy.
- `type piece K24 shape boiler watts 24000 litres 150`: `check` names a boiler that gives too little (W0618) or keeps too little hot water (W0619); without these words nothing is judged. A boiler without
  `litres` warms water as it runs.
- `--json` has `plant` with each number. The figures are the usual ones of handbooks, known by heart; the texts of EN 12828 and EN 12831-3 were not read. Heat pumps with a store of their own, legionella and
  several boilers in a row are left out.

## Cold water kept
```
type piece T2000 shape tank size 1200x1200 height 1700 litres 2000
rule piece litres min 100 for tank         # cold water kept for each person
furnish plant: T2000 x2 on north
```
- `check` holds all tanks of the building against the persons of all homes (one for each bedroom or study and one more): W0620. How many litres a town or a client asks for is for the model to say, nothing is assumed.
- `heat --pipes` tells litres, persons and what a full tank presses on the floor under it; `structure --loads` counts its water on the columns below. A type without `litres` keeps four fifths of its box.
- `rule piece litres min 50 for boiler` sets the hot water of a person in place of the 40 l above.
- Left out: water for fire, rain that is kept, the pump behind a tank, pipes to and from it; shops and offices have no persons here.

## Loops of warm floors
```
finish living floor oak-boards warm 150
furnish hall: manifold on south             # 600x110x600, 200 over the floor; the boiler of the home feeds it
```
```
L00/piece/villa.pass.manifold: 4 loops of a warm floor in villa.living, 379 m of 16x2 with the ways to them, the longest 98 m
  pump of its own, behind a valve that mixes: 0.41 m3/h at 20 kPa
```
- **Which:** each warm floor hangs on the nearest manifold of its home on its level; `check` names one that has none while others have (W0621). Without any manifold nothing is laid and `heat --rooms` counts the metres by area.
- **How they lie:** the free floor is cut into squares of twice the space between pipes, the squares into loops of 100 m at most with the way there and back (shorter ones far from the manifold), and the pipe runs once round a tree that joins the squares of a loop. So it covers all of them, never crosses itself and comes back beside where it began.
  Kitchens, wardrobes, baths, showers, washers, boilers and tanks have none under them; walls and columns 50 mm more.
- **The way to them:** as other pipes, along the walls and through the doors. It is drawn once for all loops of a manifold and counted for each of them.
- **Where one sees them:** `draw --services` (the first half of a loop as flow, the second as return, its metres and space beside it), `qto` (`pipe floor-16x2`, one row a room), `preview --services`.
- **Assumed:** the boiler sends a manifold 50 W for each m2 of its floors; pipes are 16x2.
- **Pump:** radiators want hotter water than floors, so a manifold mixes its own and has a pump of its own: flow for 50 W/m2 with 5 K less on the way back, pressure of the loop that takes most with bends (half as much again) and 5 kPa of its valve.
- **IFC:** the manifold (`IfcPipeFitting`, JUNCTION), a pipe segment `loops` for each room in the system of the boiler, and the space between pipes on the covering of the floor; reading the file back gives the same `warm` and the same loops.
- Left out: settings of valves, closer pipes under windows, joints of the screed. Works do not compare loops.

## What taps ask for
Cold and hot water end with the tap that asks most:
```
  asks for 265 kPa before the meter: 74 in the pipes to L01/piece/villa.ensuite.shower, 41 for 4.2 m of height, 100 before the tap, 50 in what it begins at
```
- Friction as above, one way, with what runs at once of all taps behind a pipe (1.48 sum^0.19 - 0.94 l/s, never more than their sum); cold water of 10 C, hot of 60.
- Height is that of the tap over the floor its meter or boiler stands on. **Assumed:** 100 kPa (1 bar) before each tap, 50 kPa for a meter with its filter, 50 kPa for a boiler that warms
  water as it runs. A shower or a machine may ask for more: its maker says it.
- Hot water has been cold before: what the boiler is asked for comes on top of the way from the meter to it.
- A shaft `for water` feeds each level by itself: told is what it has to give there. Its own riser and a booster for the whole building are not worked out.
- What the mains give is asked of the water works. `--json` has `asks` with `kPa` (without meter or boiler), `pipes_kPa`, `height_m` and `to`.

## The fan of a shaft
`bimowl air` ends each shaft that takes stale air with its fan:
```
riser-1: 300 m3/h out over RF, D100 from L01, D125 from L02, D160 from L03, D200 from L04; a fan of 98 Pa and 16 W, most for L01/space/flat-1.bath
```
- Friction as above with air of 20 C (1.2 kg/m3, 15.1 mm2/s) in smooth round ducts, along the way of each grille and up the stack; the grille that asks most is named.
- Each piece of the way takes once more the pressure of its speed, for the bend or branch at its end.
- Supply (`brought by L01/piece/plant.ahu`, or `brought from over RF` without a unit) is reckoned alike: from the unit to its farthest grille, 20 Pa where the air comes in; what goes back (`back to L02/piece/plant.ahu`) from the hall. What the unit itself takes, its maker says.
- W: the air moved against that, with a fan and motor that give half of their power to it (**assumed**); what it takes in a year is not said.
- **Assumed:** 40 Pa for a grille with its valve, 20 Pa for the hood over the roof. Hoods of kitchens and filters ask for more: their maker says it.
- `--json` has `fan` with `m3/h`, `Pa`, `W`, `ducts_Pa`, `stack_Pa` and `to` at each stack.

## What is left out
- Settings of the valves, curves of real pumps, water of another temperature or with glycol, pipes of other makes and rough steel pipes.
- The way that takes most need not be the longest: it is the one with most friction.
- The friction was worked by hand in a test. It was not held against a maker's table: the one looked for could not be opened.

## A file for EPANET
```
bimowl heat examples/villa --epanet water.inp      # cold water; hot in water-hot.inp
```
- [EPANET](https://www.epa.gov/water-research/epanet) (public domain) opens it: junctions with their heights and l/s, pipes with length, inside and roughness of plastic, and where the water comes from as a reservoir with the pressure
  our own estimate asks for. Every flat has a net of its own in the same file, its names begin with its number.
- The tap that asks most runs as it should, the others share the rest of what runs at once: EPANET adds what its junctions take, while bimowl sizes each pipe by what runs at once behind it. Bends are not in the file.
- **Held against it** (EPANET 2.2, examples/villa): at the same flow our friction is 0.97 to 1.06 of EPANET's for each pipe of the cold water, 1.01 in all; hot 0.99 to 1.02. At the shower that asks most it finds 139 kPa for cold and 119 for hot,
  where ours keeps 100: ours lets more run in the pipes on the way, and counts bends.
- Heating, waste, pumps and valves are not written. Nothing is read back.
