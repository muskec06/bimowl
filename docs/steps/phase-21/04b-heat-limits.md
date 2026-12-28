# Phase 21 / 04b — How warm it has to be

**Goal:** `check` says where a wall, floor, roof or window misses the limit of its place; files carry the values.

**To do**
- `rule heat wall|roof|floor|window max …`; the zone of the place chooses the line of `rules tr`.
- TS 825:2024, recommended U in W/m2K (İZODER, "Yeni TS 825 standardı ve sektörümüze etkileri",
  izoder.org.tr/dosyalar, read on 28 December 2026; the standard itself has to be bought and was not read):
  zone 1 wall 0.45, roof 0.35, floor 0.40; zones 2 and 3 0.40, 0.30, 0.35; zone 4 0.35, 0.25, 0.30;
  zones 5 and 6 0.25, 0.20, 0.25; windows 1.8 everywhere. Named there: Antalya zone 1, İstanbul 3, Ankara 4,
  Erzurum 6. Provinces beyond these are for the user to say.
- `ThermalTransmittance` in the IFC; a column in the lists of types.

**Done when:** a wall without insulation is named with its limit and the layer that would meet it; the IFC has the value.

**Out of scope:** The proof the standard asks for (yearly demand, condensation).
