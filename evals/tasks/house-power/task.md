This house has its rooms, its furniture, its heating and its water, but nobody has thought of its power. Plan it in `main.bimowl` so that an electrician can start:
- The board of the house hangs in the hall below, clear of doors and of the stair, and no point of the house is farther than 16 m of cable from it.
- The owners want a washing machine in the bath above. It has cold water and a drain, and a circuit of its own.
- They want one more double socket in the living room, on the wall to the hall, and one more in the master bedroom, on its east wall.
- Sockets in at most five places hang on one circuit, and at most seven lights.
Walls, windows, doors and radiators stay as they are; furniture may move within its room. Finish when `check` (without warnings), `test . --final` and `clash` are clean, and look at `./bw circuits .`
and at the plan for the electrician (`draw . --level L00 --power -o power.png`). In your report say in a few lines how many circuits there are, which one is the longest, and how many metres of cable the house needs.
