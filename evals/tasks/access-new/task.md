Design a small health centre from its brief alone (`brief.req`), as a new bimowl model in `main.bimowl`, so that
everybody gets to every room on wheels:
- a plot with a street on one side; the ground lies 450 mm below the ground floor, so the front door has steps and, beside
  them, a ramp for people of at most 6 %;
- two floors, `L00` and `L01`, and a flat roof; a stair and a lift that stops on both floors;
- on each floor a waiting room, consulting rooms (use `office`) and a corridor; on each floor a wc for wheelchairs;
- the rules for it are in the model, so that `check` proves them: no step over 20 mm on the way to any room, a circle
  of 1500 mm to turn in before the lift and in one wc, 500 mm free beside the handle of every door, the 6 % of the ramp.
Finish when `check` has no warnings, `access` reaches every room from the street, and `test . --final` ends with `done`.
