#!/usr/bin/env python3
# This MobilityDB code is provided under The PostgreSQL License.
# Copyright (c) 2016-2026, Université libre de Bruxelles and MobilityDB
# contributors
# Permission to use, copy, modify, and distribute this software and its
# documentation for any purpose, without fee, and without a written
# agreement is hereby granted, provided that the above copyright notice and
# this paragraph and the following two paragraphs appear in all copies.
# IN NO EVENT SHALL UNIVERSITE LIBRE DE BRUXELLES BE LIABLE TO ANY PARTY FOR
# DIRECT, INDIRECT, SPECIAL, INCIDENTAL, OR CONSEQUENTIAL DAMAGES, INCLUDING
# LOST PROFITS, ARISING OUT OF THE USE OF THIS SOFTWARE AND ITS DOCUMENTATION,
# EVEN IF UNIVERSITE LIBRE DE BRUXELLES HAS BEEN ADVISED OF THE POSSIBILITY
# OF SUCH DAMAGE.
# UNIVERSITE LIBRE DE BRUXELLES SPECIFICALLY DISCLAIMS ANY WARRANTIES,
# INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY
# AND FITNESS FOR A PARTICULAR PURPOSE. THE SOFTWARE PROVIDED HEREUNDER IS ON
# AN "AS IS" BASIS, AND UNIVERSITE LIBRE DE BRUXELLES HAS NO OBLIGATIONS TO
# PROVIDE MAINTENANCE, SUPPORT, UPDATES, ENHANCEMENTS, OR MODIFICATIONS.

"""Write the traits that give the ever, always and temporal comparisons their readable names.

Chapter 18 reads the prefix of a comparison: e reads ever, a always and t temporal. The
MEOS-API catalog states the spelled-out name of each such member of its object model as its
`readableName` (everLessThan on eLessThan, temporalEqual on tEqual), which this crate spells
ever_less_than and temporal_equal. The crate names its comparisons by the prefix spelled out and
the operation abbreviated (ever_lt, temporal_eq), so each readable name the catalog gives the
class Temporal becomes a method of an extension trait calling the method of the crate it spells
out, with each operand the crate takes: another temporal value, a base value (`_value`) and, for
a temporal geometry, a geometry (`_geometry`). A readable name whose method the crate lacks is
reported, never written; the spatial relationships need no trait, their methods carrying the
readable names already (ever_intersects, always_contains).

It reads the catalog as #main of sys/check_drift.py does.

usage: readable.py <meos-idl.json> [--check]
"""

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "src" / "temporal" / "readable.rs"

# The abbreviation the crate gives each operation, and the trait that declares it
OPERATIONS = {
    "equal": ("eq", "Temporal"),
    "not_equal": ("ne", "Temporal"),
    "less_than": ("lt", "OrderedTemporal"),
    "less_equal": ("le", "OrderedTemporal"),
    "greater_than": ("gt", "OrderedTemporal"),
    "greater_equal": ("ge", "OrderedTemporal"),
}
PREFIXES = ("ever", "always", "temporal")


def snake(name: str) -> str:
    """The snake case of a catalog camelCase name, a word starting at each capital."""
    words = re.findall(r"[A-Z]+(?=[A-Z][a-z])|[A-Z]?[a-z0-9]+|[A-Z]+[0-9]*", name)
    return "_".join(w.lower() for w in words)


def readable_names(catalog: dict) -> list[str]:
    """The readable names the catalog gives the members of the class Temporal, snake-cased."""
    spec = catalog["objectModel"]["classes"]["Temporal"]
    names = {snake(e["readableName"]) for kind in ("methods", "operators")
             for e in spec.get(kind) or [] if e.get("readableName")}
    return sorted(names)


def declared(source: str) -> set[str]:
    """The names of the functions the crate's sources declare."""
    return set(re.findall(r"\bfn (\w+)\s*[<(]", source))


def method(readable: str, target: str, operand: str) -> str:
    """One method of a readable trait calling the crate's method `target`."""
    temporal = readable.startswith("temporal_")
    if operand == "other":
        ret = "Option<TBool>" if temporal else "Option<bool>"
        sig, arg = "other: &impl Temporal<Enum = Self::Enum>", "other"
    elif operand == "value":
        ret = "TBool" if temporal else "Option<bool>"
        sig, arg = "value: &Self::Type", "value"
    else:
        ret, sig, arg = "bool", "geometry: &Geometry", "geometry"
    return (f"    /// The readable name of [`{target}`](Self::{target}).\n"
            f'    #[doc(alias = "{target}")]\n'
            "    #[inline]\n"
            f"    fn {readable}(&self, {sig}) -> {ret} {{\n"
            f"        self.{target}({arg})\n"
            "    }\n")


def emit(names: list[str], have: set[str]) -> tuple[str, list[str]]:
    """The module of the readable traits, and the readable names no method of the crate answers."""
    traits = {"Temporal": [], "OrderedTemporal": [], "TGeoTrait": []}
    left = []
    for name in names:
        prefix, _, rest = name.partition("_")
        if prefix not in PREFIXES or rest not in OPERATIONS:
            left.append(name)
            continue
        abbr, trait = OPERATIONS[rest]
        target = f"{prefix}_{abbr}"
        if target not in have:
            left.append(name)
            continue
        traits[trait].append(method(name, target, "other"))
        if f"{target}_value" in have:
            traits[trait].append(method(f"{name}_value", f"{target}_value", "value"))
        if f"{target}_geometry" in have:
            traits["TGeoTrait"].append(method(f"{name}_geometry", f"{target}_geometry", "geometry"))
    out = [
        "// Generated by tools/readable.py from the readableName of the MEOS-API catalog. Do not edit.",
        "",
        "//! The readable names of the ever, always and temporal comparisons.",
        "//!",
        "//! Chapter 18 reads the prefix of a comparison: `e` reads ever, `a` always and `t`",
        "//! temporal. Each trait here gives the comparisons of a trait of the crate the names the",
        "//! catalog spells out (`ever_less_than` for [`ever_lt`](OrderedTemporal::ever_lt),",
        "//! `temporal_equal` for [`temporal_eq`](Temporal::temporal_eq)), each calling the method",
        "//! it spells out. They are opt-in: `use meos::readable::*` brings them into scope.",
        "",
        "use super::{",
        "    tbool::TBool,",
        "    temporal::{OrderedTemporal, Temporal},",
        "};",
        "",
    ]
    docs = {
        "Temporal": "The readable names of the equality comparisons of [`Temporal`].",
        "OrderedTemporal": "The readable names of the order comparisons of [`OrderedTemporal`].",
    }
    for trait in ("Temporal", "OrderedTemporal"):
        out += [f"/// {docs[trait]}", f"pub trait {trait}Readable: {trait} {{"]
        out += [m.rstrip("\n") for m in traits[trait]]
        out += ["}", "", f"impl<T: {trait}> {trait}Readable for T {{}}", ""]
    out += [
        '#[cfg(feature = "geos")]',
        "pub use geo::TGeoReadable;",
        "",
        '#[cfg(feature = "geos")]',
        "mod geo {",
        "    use super::super::geo::tgeo::TGeoTrait;",
        "    use geos::Geometry;",
        "",
        "    /// The readable names of the comparisons of [`TGeoTrait`] with a geometry.",
        "    pub trait TGeoReadable: TGeoTrait {",
    ]
    out += ["\n".join("    " + line if line else line for line in m.rstrip("\n").split("\n"))
            for m in traits["TGeoTrait"]]
    out += ["    }", "", "    impl<T: TGeoTrait> TGeoReadable for T {}", "}"]
    return "\n".join(out) + "\n", left


def main() -> int:
    if len(sys.argv) not in (2, 3) or (len(sys.argv) == 3 and sys.argv[2] != "--check"):
        print(__doc__)
        return 2
    catalog = json.loads(Path(sys.argv[1]).read_text())
    have = set()
    for path in (ROOT / "src").rglob("*.rs"):
        if path != OUT:
            have |= declared(path.read_text())
    text, left = emit(readable_names(catalog), have)
    for name in left:
        print(f"{name}: no method of the crate answers it")
    if len(sys.argv) == 3:
        if not OUT.exists() or OUT.read_text() != text:
            print(f"{OUT.relative_to(ROOT)} is not what the catalog gives: run tools/readable.py")
            return 1
        return 0
    OUT.write_text(text)
    print(f"{OUT.relative_to(ROOT)}: {text.count('    fn ')} methods")
    return 0


if __name__ == "__main__":
    sys.exit(main())
