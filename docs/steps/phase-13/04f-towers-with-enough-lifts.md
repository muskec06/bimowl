# Phase 13 / 04f — Towers with enough lifts

**Goal:** The office towers carry their people. `bimowl people` says that tower-30 takes 2 % of 4,400 persons up in five minutes, podium-tower
6 % and round-tower 7 %; early design for offices aims at about 12 %.

**To do**
- tower-30: a lift core in the middle bay, groups for low and high floors that share a lobby; a group knows its floors, so people of a floor
  are counted for the groups that stop there. Still under 150 source lines.
- podium-tower and round-tower: more or larger cars, one for a stretcher (PAİY 34(5)); a second stair where only one serves the tower.
- A `require` on lifts in the briefs if a requirement can say it; pictures, goldens, README.

**Worked out so far**
- About 16 cars for tower-30: a car of 21 persons takes up some 30 people in five minutes to 14 floors. The bay D-E/3-4 has no rooms and takes
  two rows of three with a lobby between; B-C/3-4 the same.
- High floors need `shaft … cars 3 P16 doors east stops L00, L15..L29`: the shaft passes the others without a door, and W0549 is quiet there.

**Done when:** the three towers carry 11 % and more by `bimowl people`, every check passes, plans are looked at; push.

**Out of scope:** Sky lobbies, double-deck cars, destination control.
