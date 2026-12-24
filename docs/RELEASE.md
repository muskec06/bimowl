<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Copyright (C) 2026 Mustafa Keceli -->
# Release

## What is ready
`.github/workflows/binaries.yml` packs every change of the program on main for Linux (x86_64, static), macOS (one file for both
processors) and Windows (x86_64). Each package is tried on the system it was built on: `check` and `test` of every
example; then the IFC, GLB, DXF and quantities of all three are compared byte by byte. The artifacts stay 14 days.
CHANGELOG.md says what 0.1 promises. docs/THIRD-PARTY.md and `COPYRIGHT-library.html` travel in the package.

## For the owner to decide, once
Nothing below happens without a word from the owner.

| Question | What was found (2026-12-24) | Suggestion |
| --- | --- | --- |
| A GitHub release 0.1.0? | packages are ready; free | yes, marked as a preview |
| Do the promises of CHANGELOG.md hold for you? | language, codes and IDs stay within 0.1 | yes |
| crates.io | `bimowl` is free; a published version can never be deleted | wait: the crates are no library yet, `cargo install --git` works |
| npm | `bimowl` is free | wait: nobody asked for a package yet |
| A domain | bimowl.com is taken since 2022 by somebody else; bimowl.org, .dev and .app are not registered | the GitHub address is enough; a domain costs a yearly fee |
| The name | besides the domain, another GitHub account has a repository "BimOwl" (2026-06, not looked into); no product was found by a search; no trademark search was made | look into it before putting money into the name |
| Signing for macOS | needs the Apple Developer Program, about 99 USD a year; without it macOS warns and the user must allow the program | no, for 0.1 |
| Signing for Windows | needs a paid certificate or signing service, priced by month or year; without it SmartScreen warns | no, for 0.1 |
| Code from outside | CONTRIBUTING.md: not yet, later with a CLA that allows commercial licences | keep; issues only |

## How, after a yes
1. CHANGELOG.md: the date in place of "not released yet"; `check: ok`, both workflows green.
2. Tag `v0.1.0`; the packages, their `.sha256` files and the text of the changelog go to a GitHub release.
3. README: the section Install names the packages. `version` in Cargo.toml goes to 0.1.1.
