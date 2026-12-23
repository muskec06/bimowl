This office block has its rooms and its frame, but nobody has thought of its services. Plan the room
for them and their main runs, in `main.bimowl`:
- Toilets need water, drain and exhaust air; kitchens water, drain and air; offices and meeting rooms
  air and power. Write that down in the model, with the client's limits: no toilet or kitchen farther
  than 7 m from a riser with its drain, every room at least 2600 mm high in the clear, and no toilet
  or kitchen over an office or a meeting room.
- Give up a part of the stores for the riser or risers and for a plant room on the ground floor.
- On every floor: supply air from a riser to every office and meeting room, exhaust air from the
  toilets, one cable tray, and drain pipes. Supply ducts 300x200, exhaust ducts 200 across, trays
  200x60, drains 110 across. They hang in the corridor over a ceiling.
- The kitchen on the top floor may move; it stays on that floor with at least 9 m2, and the floor
  keeps a north office.
Frame, floors, facades and stairs stay as they are. Finish when `check` and `services` have no
warnings and `test . --final` ends with `done`. In your report, say in one line each what you added.
