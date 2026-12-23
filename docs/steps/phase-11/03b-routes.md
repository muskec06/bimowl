# Phase 11 / 03b — Routes through rooms

**Goal:** A run is placed by the rooms it passes: from a shaft, along a corridor, into rooms.

**To do**
- `duct SUP from shaft riser through corridor to office-1, office-2 under beams as sup`: from the
  edge of the shaft along the middle line of the rooms named in `through`, with a branch square to
  it into each room of `to`. Extends `ElementData::Run` (`Run.pieces`): a branch starts at the side
  of the main piece, lengths count from its centre line.
- Two runs in one corridor lie side by side in file order, a gap between them; the row is centred.
- The shaft must be on the level and have the medium of the type (error or warning, one line).
- examples/office gets a shaft, supply, extract and a tray in under ten lines.

**Done when:** the lengths in examples/office match a hand calculation in the tests; push.

**Out of scope:** Sizing, pressure loss, slopes of drains, routing by search, terminals and devices.
