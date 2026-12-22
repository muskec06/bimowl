# Phase 9 / 03 — Pre-sizing warnings

**Goal:** An agent hears early that a member is far too slim or far too thick.

**To do**
- Rules of thumb as data with their source, changeable in the model: `rule beam span/depth <= 14`,
  `rule slab span/thickness <= 30`, `rule column stress <= 10` (N/mm2, unfactored, from step 02).
- Warnings name the member, the value, the limit and the next size that would pass; several levels
  with the same finding are one line.
- `brief.req` can ask for them: `require structure warnings = 0`.
- Wording: "pre-sizing", never "safe" or "verified".

**Done when:** examples are checked and either changed or the warning is accepted by an own rule
in the model; one test per rule on both sides of its limit; push.

**Out of scope:** Reinforcement, steel grades, connections, any proof.
