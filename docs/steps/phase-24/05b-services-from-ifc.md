# Phase 24 / 05b — Services back from an IFC

**Goal:** What the services have in an IFC of ours is there again after its import.

**To do**
- Sockets, switches, lights and the other points come back; the maker and price of a product too.
- The points an import finds again by itself are not there twice.

**Done when:** villa written, read and written again has the same points and products.

**Out of scope:** Points from other tools; pipes in pictures.

**Notes from 05a**
- `import.rs` skips IfcOutlet, IfcJunctionBox, IfcSwitchingDevice and IfcLightFixture today; `points.rs` of `bimowl-ifc` writes them with the id of the
  point as tag, a box 80 wide at its place.
- A `Points` line of the project wants a side, a distance from an end and a height (`PointItem::On`): take them from the box and the walls of its room.
- What `bimowl_points::points` finds from the pieces alone is there already: compare by sort and place before adding one.
