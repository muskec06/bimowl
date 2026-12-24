<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Copyright (C) 2026 Mustafa Keceli -->
# What is in the program besides our code

bimowl has no dependencies (`Cargo.lock` lists our own crates only). A packed program still holds what the
compiler puts into every Rust program:

| Part | Licence | Where |
| --- | --- | --- |
| Rust standard library and the crates it is made of | MIT or Apache-2.0, some parts others that ask for a notice only | all; every notice in `COPYRIGHT-library.html` of the package |
| musl, the C library | MIT, below | Linux |
| Microsoft C runtime, linked in | terms of Visual Studio, which allow it | Windows |

Programs bimowl can start but does not contain (Blender, DWG converters) and files it can fetch: NOTICE.md.

## musl

Copyright © 2005-2020 Rich Felker, et al.

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the Software without restriction, including without limitation the
rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the
Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE
WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
