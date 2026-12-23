# Phase 12 / 06 — Release, ready but not sent

**Goal:** Version 0.1.0 can go out with one approval.

**To do**
- CI builds binaries for Linux, macOS and Windows as artifacts, with checksums and licence list; each runs `check` on
  the examples where it was built.
- CHANGELOG.md, what is promised to stay (language, codes, ids) and what is not; `bimowl --version`.
- README rewritten for a reader who has never heard of it; every claim with its script or its "not tried".
- Look up (read only) whether the name is free on crates.io and npm and as a domain.

**Ask the owner, once, in one list:** GitHub release yes or no; crates.io and npm names; signing costs
for macOS and Windows; where the pages go; what "contributions" may do (CLA).

**Done when:** artifacts of all three systems pass in CI; the list is with the owner; push.

**Out of scope:** Publishing anything without the answer.
