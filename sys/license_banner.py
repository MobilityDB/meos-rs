#!/usr/bin/env python3
# This MobilityDB code is provided under The PostgreSQL License.
# Copyright (c) 2020-2026, Université libre de Bruxelles and MobilityDB
# contributors
#
# Permission to use, copy, modify, and distribute this software and its
# documentation for any purpose, without fee, and without a written
# agreement is hereby granted, provided that the above copyright notice and
# this paragraph and the following two paragraphs appear in all copies.
#
# IN NO EVENT SHALL UNIVERSITE LIBRE DE BRUXELLES BE LIABLE TO ANY PARTY FOR
# DIRECT, INDIRECT, SPECIAL, INCIDENTAL, OR CONSEQUENTIAL DAMAGES, INCLUDING
# LOST PROFITS, ARISING OUT OF THE USE OF THIS SOFTWARE AND ITS DOCUMENTATION,
# EVEN IF UNIVERSITE LIBRE DE BRUXELLES HAS BEEN ADVISED OF THE POSSIBILITY
# OF SUCH DAMAGE.
#
# UNIVERSITE LIBRE DE BRUXELLES SPECIFICALLY DISCLAIMS ANY WARRANTIES,
# INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY
# AND FITNESS FOR A PARTICULAR PURPOSE. THE SOFTWARE PROVIDED HEREUNDER IS ON
# AN "AS IS" BASIS, AND UNIVERSITE LIBRE DE BRUXELLES HAS NO OBLIGATIONS TO
# PROVIDE MAINTENANCE, SUPPORT, UPDATES, ENHANCEMENTS, OR MODIFICATIONS.

"""The licence banner every source file of the repository opens with, in the C comment
form a Rust or C file carries it: the root LICENSE between two lines of seventy-seven
stars, as MobilityDB and MEOS.NET keep it in their tools/license/banner.txt and as
MEOS.js's codegen derives its LICENSE_BANNER from its LICENSE.

allowlist.py writes wrapper.h under it and regenerate.sh writes
prebuilt-bindings/meos.rs under it, one empty line after, so the files the bindgen
pipeline writes carry it as their output.

usage: license_banner.py      print the banner
"""

from pathlib import Path

LICENSE = Path(__file__).resolve().parent.parent / "LICENSE"


def c_banner() -> str:
    """The root LICENSE in the C comment form, ending with a newline. The crate has no
    banner routine besides this one; #main of allowlist.py is the writer it serves."""
    lines = LICENSE.read_text(encoding="utf-8").splitlines()
    body = [f" * {line}" if line else " *" for line in lines]
    return "\n".join(["/" + "*" * 77, " *", *body, " *", " " + "*" * 77 + "/"]) + "\n"


if __name__ == "__main__":
    print(c_banner(), end="")
