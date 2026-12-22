# Phase 10 / 01c — Parking levels

**Goal:** Ramps and parking bays by name, not by coordinates.

**To do**
- `ramp width 3500 from <point> to <point>`: from its level down (or up) to the next one, slope
  checked against a limit the user can set; needs a void above it, like a stair. In plan with the
  arrow and slope, in section, IFC (IfcRamp), quantities and GLB.
- `parking` rows in a region: bay size, aisle side, one line per row; columns inside a bay take
  that bay away. Count as a measure for `brief.req` (`require parking >= 60`), drawn in plan.
- First look up usual sizes and slopes, name the source, and let the user change them.

**Done when:** a parking level of the trial model has both, check finds a ramp that is too steep
and a bay with a column in it, goldens are in place; push. Split into two steps if it is too big.

**Out of scope:** Curved ramps, traffic simulation, ventilation, accessibility rules of one country.
