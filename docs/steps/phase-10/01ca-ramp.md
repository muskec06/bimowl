# Phase 10 / 01ca — Ramps

**Goal:** A car ramp by name, really sloping, with the checks a stair-like opening needs.

**To do**
- `ramp width 3500 from <point> to <point> [thickness 200] [up to L01] as car`, like a stair.
- An exact leaning body in section, IFC (IfcRamp), GLB and pictures; slices of the same volume for
  what knows upright prisms only (clash, loads).
- W0520 slope and W0521 clear height (void too short, beam across), limits by `rule ramp …`.
- Usual slopes looked up, source named in docs/LANGUAGE.md.

**Done when:** a fixture passes the IFC, DXF and GLB validators and comes back from IFC with the
same ends, width and thickness; check finds a steep and a low ramp; push.

**Out of scope:** Curved ramps, gentler ends of a steep ramp, a "down" mark on the upper plan.
