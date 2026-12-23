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

"""Write the bindgen inputs of meos-sys from the MEOS-API catalog.

The catalog says WHAT the MEOS API is, bindgen says HOW it maps to Rust. From
meos-idl.json this writes:
  wrapper.h      one #include per MEOS header the catalog's entries come from,
                 resolved under the installed include directory;
  allowlist.txt  one `function`, `type` or `var` line per catalog function,
                 struct, enum and macro, and one `define` line per family the
                 headers guard, the names build.rs hands to bindgen.

usage: allowlist.py <meos-idl.json> <include-dir> <out-dir>
"""

import json
import sys
from pathlib import Path

from license_banner import c_banner


def main() -> None:
    if len(sys.argv) != 4:
        sys.exit(__doc__.strip().splitlines()[-1])
    catalog = json.loads(Path(sys.argv[1]).read_text())
    include = Path(sys.argv[2])
    out = Path(sys.argv[3])

    entries = catalog["functions"] + catalog["structs"] + catalog["enums"] + catalog.get("macros", [])
    installed = {p.name: p.relative_to(include).as_posix() for p in include.rglob("*.h")}
    headers = sorted({installed[e["file"]] for e in entries if e.get("file") in installed},
                     key=lambda h: (h != "meos.h", h != "meos_geo.h", "/" in h, h))
    (out / "wrapper.h").write_text(c_banner() + "\n" + "".join(f"#include <{h}>\n" for h in headers))

    lines = [f"define {family}" for family in catalog.get("families", [])]
    lines += [f"function {f['name']}" for f in catalog["functions"]]
    lines += [f"type {s['name']}" for s in catalog["structs"] + catalog["enums"]]
    lines += [f"var {m['name']}" for m in catalog.get("macros", [])]
    (out / "allowlist.txt").write_text("\n".join(sorted(set(lines))) + "\n")
    print(f"{len(headers)} headers, {len(lines)} allowlist entries")

    tests = no_answer_tests(catalog["functions"])
    (out / "src" / "no_answer.rs").write_text(tests)
    print(f"{tests.count('pub const fn ')} no-answer tests")

    errors = meos_errors(catalog.get("objectModel", {}).get("errors", {}))
    (out / "src" / "errors.rs").write_text(errors)
    print(f"{errors.count('pub struct ')} error types")


# The Rust type bindgen gives each C scalar a noAnswerTest is stated on.
RUST_SCALAR = {
    "int": "i32", "int8_t": "i8", "int16_t": "i16", "int32_t": "i32", "int64_t": "i64",
    "unsigned int": "u32", "uint8_t": "u8", "uint16_t": "u16", "uint32_t": "u32",
    "uint64_t": "u64", "long": "i64", "unsigned long": "u64", "double": "f64",
}


def no_answer_tests(functions: list) -> str:
    """The Rust source of no_answer.rs: one `const fn` per catalog function whose
    `shape.noAnswerTest` states when its scalar result answers nothing, named after
    the function and true when `result <op> value` holds. It reads the catalog's
    functions as #main does for allowlist.txt, and states the test PyMEOS-CFFI's
    `no_answer_tests` reads from the same field."""
    body = []
    for f in sorted(functions, key=lambda f: f["name"]):
        test = (f.get("shape") or {}).get("noAnswerTest")
        if not test:
            continue
        canonical = f["returnType"]["canonical"]
        if canonical not in RUST_SCALAR:
            sys.exit(f"{f['name']}: no Rust type for the result `{canonical}` of a noAnswerTest")
        rust = RUST_SCALAR[canonical]
        # Rust compares a float only with a float literal
        op, value = test["op"], float(test["value"]) if rust == "f64" else test["value"]
        body.append(f"/// `{f['name']}` answers nothing when its result is `{op} {value}`.\n"
                    f"#[inline]\n"
                    f"pub const fn {f['name']}(result: {rust}) -> bool {{\n"
                    f"    result {op} {value}\n"
                    f"}}\n")
    return ("//! When the scalar result of a MEOS function answers nothing, as the catalog's\n"
            "//! `shape.noAnswerTest` states it: each function takes the result of the MEOS\n"
            "//! function of its name and is true when that result answers nothing.\n"
            "//!\n"
            "//! sys/allowlist.py writes this file from the MEOS-API catalog, as it writes\n"
            "//! allowlist.txt, and sys/regenerate.sh runs it.\n"
            "\n" + "\n".join(body))


def meos_errors(errors: dict) -> str:
    """The Rust source of errors.rs: the errors a MEOS call reports, from the catalog's
    error contract (`objectModel.errors`), written beside the tests #no_answer_tests
    writes, as the error types of MEOS.js, MEOS.NET and GoMEOS are written from the
    same contract: the base the contract names (`MeosException`) carrying the code and
    the message, one type per code under the code's `exception` name, each holding the
    base and answering it as its `source`, and `raise`, which panics with the type of a
    code. A contract without its base or a code without its name stops the run."""
    base = errors.get("base")
    codes = [c for c in errors.get("codes", []) if c.get("value")]
    if not base or not codes:
        sys.exit("the catalog states no error base or no error codes")
    for c in codes:
        if not c.get("exception"):
            sys.exit(f"the catalog states no exception for {c['name']}")
    body = [f"/// A MEOS call failed: the error code MEOS recorded and its message. Each code\n"
            f"/// has a type of its own holding it.\n"
            f"#[derive(Debug, Clone, PartialEq, Eq)]\n"
            f"pub struct {base} {{\n"
            f"    pub code: i32,\n"
            f"    pub message: String,\n"
            f"}}\n"
            f"\n"
            f"impl fmt::Display for {base} {{\n"
            f"    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {{\n"
            f"        f.write_str(&self.message)\n"
            f"    }}\n"
            f"}}\n"
            f"\n"
            f"impl std::error::Error for {base} {{}}\n"]
    for c in codes:
        name = c["exception"]
        meaning = c.get("meaning", "").rstrip(".")
        body.append(f"/// `{c['name']}`: {meaning}.\n"
                    f"#[derive(Debug, Clone, PartialEq, Eq)]\n"
                    f"pub struct {name}(pub {base});\n"
                    f"\n"
                    f"impl fmt::Display for {name} {{\n"
                    f"    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {{\n"
                    f"        self.0.fmt(f)\n"
                    f"    }}\n"
                    f"}}\n"
                    f"\n"
                    f"impl std::error::Error for {name} {{\n"
                    f"    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {{\n"
                    f"        Some(&self.0)\n"
                    f"    }}\n"
                    f"}}\n")
    arms = "".join(f"        {int(c['value'])} => std::panic::panic_any({c['exception']}(error)),\n"
                   for c in codes)
    body.append(f"/// Panic with the error of the type of `code`, carrying `message`; a code the\n"
                f"/// contract does not state panics with the base.\n"
                f"pub fn raise(code: i32, message: String) -> ! {{\n"
                f"    let error = {base} {{ code, message }};\n"
                f"    match code {{\n"
                f"{arms}"
                f"        _ => std::panic::panic_any(error),\n"
                f"    }}\n"
                f"}}\n")
    return ("//! The errors a MEOS call reports, as the catalog's error contract\n"
            "//! (`objectModel.errors`) names them: a base carrying the code and the message,\n"
            "//! and one type per code.\n"
            "//!\n"
            "//! sys/allowlist.py writes this file from the MEOS-API catalog, as it writes\n"
            "//! allowlist.txt, and sys/regenerate.sh runs it.\n"
            "\n"
            "use std::fmt;\n"
            "\n" + "\n".join(body))


if __name__ == "__main__":
    main()
