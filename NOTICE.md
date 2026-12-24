# Notice

bimowl — Copyright (C) 2026 Mustafa Keceli

This program is free software: you can redistribute it and/or modify it under the
terms of the GNU Affero General Public License as published by the Free Software
Foundation, either version 3 of the License, or (at your option) any later version.
See [LICENSE](LICENSE).

## Commercial licensing

The copyright holder may offer this software under separate commercial terms for
uses that are not compatible with the AGPL (for example, embedding it in a closed
product or offering a modified version as a hosted service without publishing the
source). Contact the copyright holder through the GitHub profile of the repository owner.

## LibreDWG and ODA File Converter

`bimowl draw --dwg` starts a DWG converter as a separate program if the user has installed one:
`dxf2dwg` of GNU LibreDWG (GPL-3.0-or-later) or ODA File Converter (free of charge, under the
agreement of the Open Design Alliance, which the user accepts with them). bimowl does not contain,
link, download or distribute either. Its own tests build LibreDWG in CI and use it the same way.

## Blender

`bimowl render` starts Blender (GPL-3.0-or-later) as a separate program if the user has
installed it. bimowl does not contain, link or distribute Blender. The script it runs there is
`crates/bimowl-render/src/render.py`, under the AGPL like the rest of this repository.

## Google Gemini

`bimowl render --finish` sends a finished picture to Google Gemini with the user's own key, under the agreement the user
has with Google. bimowl does nothing of the kind unless asked for by that word (docs/FINISH.md).

## Textures and skies

`bimowl assets fetch` downloads the texture packs listed in `assets/looks.txt` from ambientCG,
which publishes them under CC0 1.0, and the skies listed in `assets/skies.txt` from Poly Haven,
also CC0 1.0. They are not part of this repository.

## Trademark

"bimowl" and its logo are not licensed under the AGPL. Forks must use a
different name for modified distributions.

## Third-party material

Borrowed code or ideas are listed here with their licence.

`crates/bimowl-core/src/math.rs` follows FDLIBM, whose polynomials and constants it uses:

> Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
> Developed at SunSoft, a Sun Microsystems, Inc. business. Permission to use, copy, modify, and
> distribute this software is freely granted, provided that this notice is preserved.
