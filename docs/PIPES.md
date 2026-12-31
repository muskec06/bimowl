# Pressure in pipes

A first estimate for choosing and comparing, no design of a heating (D-009). Ways and sizes are found by bimowl (docs/LANGUAGE.md, heating pipes).

## The pump of a heating
`bimowl heat <model> --pipes` ends each boiler with what its pump has to give:
```
  pump: 1.01 m3/h at 29 kPa; 14.0 kPa of them in the pipes to L01/piece/villa.master.radiator and back, the way that takes most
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

## What taps ask for
Cold and hot water end with the tap that asks most:
```
  asks for 260 kPa before the meter: 69 in the pipes to L01/piece/villa.ensuite.shower, 41 for 4.2 m of height, 100 before the tap, 50 in what it begins at
```
- Friction as above, one way, with what runs at once of all taps behind a pipe (1.48 sum^0.19 - 0.94 l/s, never more than their sum); cold water of 10 C, hot of 60.
- Height is that of the tap over the floor its meter or boiler stands on. **Assumed:** 100 kPa (1 bar) before each tap, 50 kPa for a meter with its filter, 50 kPa for a boiler that warms
  water as it runs. A shower or a machine may ask for more: its maker says it.
- Hot water has been cold before: what the boiler is asked for comes on top of the way from the meter to it.
- A shaft `for water` feeds each level by itself: told is what it has to give there. Its own riser and a booster for the whole building are not worked out.
- What the mains give is asked of the water works. `--json` has `asks` with `kPa` (without meter or boiler), `pipes_kPa`, `height_m` and `to`.

## What is left out
- Settings of the valves, curves of real pumps, water of another temperature or with glycol, pipes of other makes and rough steel pipes.
- The way that takes most need not be the longest: it is the one with most friction.
- The friction was worked by hand in a test. It was not held against a maker's table: the one looked for could not be opened.
