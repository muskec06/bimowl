# Phase 10 / 00 — AutoCAD opens our DXF

**Goal:** The owner's AutoCAD 2024 opens the DXF plans.

**Found (2026-12-22):** It crashed on residential-6-L01.dxf. The report shows an access violation
while the ribbon set ATTMODE, not what in the file led there. The raw file lacked the plot style
names and the layers' plot style, which other projects report as making AutoCAD refuse or hang.

**To do**
- Write the missing records; check the raw file, not only what ezdxf makes of it.
- Escape text that is not ASCII (R2000 is not Unicode).

**Done when:** the raw check passes on every example and fails on the old file; push. The owner's
test decides whether the cause was found.

**Out of scope:** New drawing content.
