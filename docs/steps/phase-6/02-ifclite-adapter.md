# Phase 6 / 02 — IFClite adapter decision

**Goal:** Decide whether IFClite is the reader behind the import (PROJECT.md §6) and, if so,
put it behind an adapter crate; otherwise keep the own reader and record why.

**To do**
- Check IFClite: licence (must be MIT/BSD/Apache-2.0/ISC/MPL-2.0/LGPL; anything else →
  stop and ask the owner), works offline, Rust API usable without a browser, release
  cadence; pin one version.
- If it qualifies: crate `bimowl-ifclite` implementing the same `IfcSource` trait as the
  own reader (entities by type, attributes, references); both must give identical results
  on the three example IFC files (golden comparison).
- If it does not: DECISIONS line with the reason; the own reader stays the only source.
- DECISIONS line either way, naming the fallback.

**Done when:** decision recorded; if adopted, the adapter passes the comparison; push.

**Out of scope:** Using IFClite's viewer or geometry kernel.
