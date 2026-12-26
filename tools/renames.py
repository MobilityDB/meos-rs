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

# BINDING-HEADER-PARSE-OK: this tool reads the crate's own Rust (its macro expansion
# and its trait declarations) and objectgen.py's ledger, never a MEOS header.
# NO-EXISTING-TOOL: no routine of the crate reads its own methods; the nearest is
# objectgen.py's #Model.members, which lists the catalog's members of a class the way
# #Crate lists the crate's.
"""Pair the methods meos 0.3.0 releases with the members tools/objectgen.py generates.

meos 0.3.0 gives the temporal types (TFloat and its TFloatInstant, TFloatSequence and
TFloatSequenceSet structs) methods through the crate's traits: Temporal, TNumber,
OrderedTemporal, TGeoTrait and the rest. The generator gives the same types the members
the catalog assigns them, each named snake(ooName). This tool reads the two from the
crate's macro expansion (`-Zunpretty=expanded`, where every `meos_sys::` call a method
makes is written out) and from tools/objectgen-ledger.txt:

* tools/crate-methods.txt lists the names the crate's traits give each temporal type;
  the generator leaves such a name to the trait, so that a 0.3.0 call resolves as before.
* A trait method that calls one MEOS function, which the generator gives the same type
  under another name taking as many arguments, is the old name of that member. With
  --apply it is marked `#[deprecated(note = "use `<member>`")]` on its trait when every
  type the trait is implemented for names the same member: PyMEOS's rule for the names
  of its 1.3 release, an old name staying one release as an alias only where its
  successor gives the same answer. A type whose member of that name calls another MEOS
  function keeps the trait's name, unless both functions are position operations (a
  `*_bbox_pos` group of the catalog), which compare one dimension of the bounding box
  whatever its family: `before` of a TFloat answers `is_before` by before_tnumber_tnumber,
  while `adjacent` of a TFloat compares values and times where `is_temporally_adjacent`
  compares times.
* tools/renames.txt lists every method of the crate's traits on the temporal types with
  its fate: the catalog's name, renamed to a member, or the crate's own (it calls no
  MEOS function, several, or one the generator names with other arguments).

meos 0.3.0 is released, so the pairing changes only with the crate's traits: the tables
and the deprecations are committed, and the tool runs again where a change to a trait
needs them rewritten. CI does not run it, as the expansion it reads is nightly-only.

Usage: renames.py EXPANDED CATALOG [--apply], EXPANDED being the output of
  RUSTC_BOOTSTRAP=1 cargo rustc --lib --profile=check -- -Zunpretty=expanded
  and CATALOG the meos-idl.json tools/objectgen.py reads
"""
from __future__ import annotations

import json
import re
import sys
from collections import defaultdict
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import objectgen  # noqa: E402  (the sibling generator: its paths, families and licence banner)

ROOT = objectgen.ROOT
METHODS = ROOT / "tools" / "crate-methods.txt"
RENAMES = ROOT / "tools" / "renames.txt"
SUBTYPES = ("", "Instant", "Sequence", "SequenceSet")
# The fate of a method whose MEOS function the catalog gives the type no member of.
NONE = ""


def mask(text: str) -> str:
    """The text with the content of every string and character literal and comment
    blanked, so that braces and names are read only where they are code."""
    out, i, n = list(text), 0, len(text)
    while i < n:
        c = text[i]
        if text.startswith("//", i):
            j = text.find("\n", i)
            j = n if j < 0 else j
            out[i:j] = " " * (j - i)
            i = j
        elif text.startswith("/*", i):
            j = text.find("*/", i) + 2
            out[i:j] = " " * (j - i)
            i = j
        elif c == "r" and re.match(r'r#*"', text[i:i + 8]) and not (text[i - 1].isalnum() or text[i - 1] == "_"):
            hashes = re.match(r'r(#*)"', text[i:]).group(1)
            j = text.find('"' + hashes, i + len(hashes) + 2) + len(hashes) + 1
            out[i + 1:j] = " " * (j - i - 1)
            i = j
        elif c == '"':
            j = i + 1
            while text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            out[i + 1:j] = " " * (j - i - 1)
            i = j + 1
        elif c == "'":
            m = re.match(r"'(\\[^']+|[^\\'])'", text[i:])
            if m:
                out[i + 1:i + m.end() - 1] = " " * (m.end() - 2)
                i += m.end()
            else:
                i += 1  # a lifetime
        else:
            i += 1
    return "".join(out)


def block(code: str, start: int) -> int:
    """The index just past the brace block opening at `start`."""
    depth = 0
    for j in range(start, len(code)):
        if code[j] == "{":
            depth += 1
        elif code[j] == "}":
            depth -= 1
            if depth == 0:
                return j + 1
    raise SystemExit("unbalanced braces in the expansion")


def last_ident(path: str) -> str:
    """The name a type or trait path ends in: `crate::Temporal<Enum = X>` is Temporal."""
    depth, plain = 0, ""
    for c in path:
        if c == "<":
            depth += 1
        elif c == ">" and depth:
            depth -= 1
        elif depth == 0:
            plain += c
    names = re.findall(r"\w+", plain)
    return names[-1] if names else ""


def arity(params: str) -> int:
    """The arguments of a method but its receiver."""
    depth, parts, cur = 0, [], ""
    for c in params:
        if c in "<([":
            depth += 1
        elif c in ")]" or (c == ">" and depth):
            depth -= 1
        if c == "," and depth == 0:
            parts.append(cur)
            cur = ""
        else:
            cur += c
    parts.append(cur)
    return sum(1 for p in parts if p.strip() and not re.fullmatch(r"\s*&?\s*(mut\s+)?self\s*", p))


def functions(code: str, start: int, end: int) -> dict[str, tuple[int, int, int]]:
    """The functions declared directly in the block [start, end): name to (body start,
    body end, arguments); a declaration without a body has an empty span."""
    out, i = {}, start + 1
    for m in re.finditer(r"\bfn\s+(\w+)", code[start:end]):
        at = start + m.start()
        if at < i:
            continue
        depth, j, opened = 0, code.index("(", at), None
        while True:
            c = code[j]
            if c in "([":
                depth += 1
                opened = j if opened is None else opened
            elif c in ")]":
                depth -= 1
                if depth == 0 and c == ")" and opened is not None and code[opened] == "(":
                    params, opened = code[opened + 1:j], -1
            elif depth == 0 and c in "{;":
                break
            j += 1
        if code[j] == "{":
            k = block(code, j)
            out[m.group(1)] = (j, k, arity(params))
            i = k
        else:
            out[m.group(1)] = (j, j, arity(params))
            i = j + 1
    return out


class Crate:
    """The impls and traits of the crate's macro expansion."""

    def __init__(self, text: str, releasers: frozenset[str] = frozenset()):
        # The functions releasing a value MEOS answers, which a method calls beside the
        # operation it performs and which pair it with no member: the catalog's `release`
        # values, as objectgen's #release_of reads them for the Drop it writes, and the
        # function freeing any memory (#release_of_any, meos_free).
        self.releasers = releasers
        self.text, code = text, mask(text)
        # type -> name -> trait (None for an inherent method) -> (body, arguments)
        self.methods: dict[str, dict[str, dict[str | None, tuple[str, int]]]] = defaultdict(lambda: defaultdict(dict))
        self.traits: dict[str, dict[str, tuple[int, int, int]]] = {}
        for m in re.finditer(r"\btrait\s+(\w+)[^{;]*\{", code):
            open_ = m.end() - 1
            self.traits.setdefault(m.group(1), functions(code, open_, block(code, open_)))
        for m in re.finditer(r"\bimpl\b", code):
            j = m.end()
            if code[j] == "<":
                depth = 0
                while True:
                    if code[j] == "<":
                        depth += 1
                    elif code[j] == ">" and code[j - 1] != "-":
                        depth -= 1
                    j += 1
                    if depth == 0:
                        break
            brace, semi = code.find("{", j), code.find(";", j)
            if brace < 0 or 0 <= semi < brace or re.match(r"\s*(Fn|FnMut|FnOnce)\b", code[j:]):
                continue
            header = re.sub(r"\bwhere\b.*", "", code[j:brace], flags=re.S)
            if re.search(r"\bfor\b", header):
                trait_path, typ = re.split(r"\bfor\b", header, maxsplit=1)
                trait = last_ident(trait_path)
            else:
                trait, typ = None, header
            typ = last_ident(typ)
            fns = functions(code, brace, block(code, brace))
            for name, (b0, b1, n) in fns.items():
                self.methods[typ][name][trait] = (text[b0:b1], n)
            # The methods the trait provides and the impl does not override.
            for name, (b0, b1, n) in (self.traits.get(trait) or {}).items():
                if b0 != b1 and name not in fns:
                    self.methods[typ][name].setdefault(trait, (text[b0:b1], n))

    def body(self, typ: str, name: str, trait: str | None = None) -> str | None:
        """The body of a method of a type: of the trait given, else of a trait of the crate
        (what the crate's own code calls), else the inherent one."""
        forms = self.methods[typ].get(name) or {}
        if trait in forms:
            return forms[trait][0]
        for t, (b, _n) in forms.items():
            if t is not None:
                return b
        return forms[None][0] if None in forms else None

    def arguments(self, typ: str, name: str, inherent: bool = True) -> int | None:
        """The arguments of the inherent method of a name (a generated member), or of the
        method a trait of the crate gives it, if any."""
        forms = self.methods[typ].get(name) or {}
        if inherent:
            return forms[None][1] if None in forms else None
        return next((n for t, (_b, n) in forms.items() if t is not None), None)

    def calls(self, typ: str, name: str, trait: str | None = None, seen: frozenset = frozenset()) -> set[str]:
        """The MEOS functions a method calls, itself or through the type's other methods."""
        text = self.body(typ, name, trait)
        if (typ, name) in seen or text is None:
            return set()
        body = mask(text)
        out = set(re.findall(r"\bmeos_sys::(\w+)\s*\(", body)) - self.releasers
        # A delegation on the receiver (`self.shift_scale_time(..)`, `Temporal::at_value(self, ..)`);
        # a call making a value of a pointer (`Self::from_inner_as_temporal(ptr)`) answers nothing.
        for other in re.findall(r"\bself\.(\w+)\s*\(|\b(?:Self|[A-Z]\w*)::(\w+)\s*\(\s*&?self\b", body):
            other = other[0] or other[1]
            if other != name and other in self.methods[typ]:
                out |= self.calls(typ, other, None, seen | {(typ, name)})
        return out


def catalog_names() -> dict[str, set[str]]:
    """Each class's names of members in the catalog, whatever the generator does with them
    (TInstant's `value`, which reads a Datum the layer has no rule for)."""
    out = defaultdict(set)
    for line in objectgen.LEDGER.read_text(encoding="utf-8").splitlines():
        if line.startswith("#") or "\t" not in line:
            continue
        cls, name = line.split("\t", 1)[0].split(" ", 1)[0].split(".", 1)
        out[cls].add(name)
    return out


def ledger() -> dict[tuple[str, str], list[tuple[str, bool]]]:
    """(class, MEOS function) to the names tools/objectgen.py gives the member, each with
    whether it is generated (else left to a trait of the crate)."""
    out = defaultdict(list)
    for line in objectgen.LEDGER.read_text(encoding="utf-8").splitlines():
        if line.startswith("#") or "\t" not in line:
            continue
        key, fate = line.split("\t", 1)
        cls_name, function = key.split(" ", 1)
        cls, name = cls_name.split(".", 1)
        if fate.startswith(("generated", "the crate's trait")):
            out[(cls, function)].append((name, fate.startswith("generated")))
    return out


def deferred() -> dict[tuple[str, str], list[tuple[str, str]]]:
    """(class, MEOS function) to the members the catalog assigns the class and
    tools/objectgen.py does not generate, each with the reason its ledger states, read as
    #ledger reads the generated ones."""
    out = defaultdict(list)
    for line in objectgen.LEDGER.read_text(encoding="utf-8").splitlines():
        if line.startswith("#") or "\t" not in line:
            continue
        key, fate = line.split("\t", 1)
        cls_name, function = key.split(" ", 1)
        cls, name = cls_name.split(".", 1)
        if not fate.startswith(("generated", "the crate's trait")):
            out[(cls, function)].append((name, fate))
    return out


def generated_traits() -> set[str]:
    """The traits tools/objectgen.py writes (one per operation of several operand types)."""
    text = (objectgen.OUT / "ops.rs").read_text(encoding="utf-8")
    return set(re.findall(r"\bpub trait (\w+)\b", text))


def deprecate(trait: str, name: str, new: str) -> bool:
    """Mark the declaration of `name` in the trait `trait` under src/ deprecated in favour
    of `new`; whether the declaration was found."""
    for path in sorted((ROOT / "src").rglob("*.rs")):
        if objectgen.OUT in path.parents:
            continue
        text = path.read_text(encoding="utf-8")
        code = mask(text)
        m = re.search(rf"\btrait\s+{trait}\b[^{{;]*\{{", code)
        if not m:
            continue
        open_ = m.end() - 1
        fn = re.search(rf"\bfn\s+{name}\b", code[open_:block(code, open_)])
        if not fn:
            return False
        at = text.rfind("\n", 0, open_ + fn.start()) + 1
        indent = re.match(r"\s*", text[at:]).group(0)
        attribute = f'{indent}#[deprecated(note = "use `{new}`")]\n'
        # The declaration's attributes and documentation, above it: one deprecation is enough.
        above = []
        for line in reversed(text[:at].splitlines()):
            if not line.strip().startswith(("///", "#[")):
                break
            above.append(line.strip())
        if any(line.startswith("#[deprecated") for line in above):
            return True
        path.write_text(text[:at] + attribute + text[at:], encoding="utf-8")
        return True
    return False


def undeprecate(trait: str, name: str) -> None:
    """Remove the deprecation of `name` in the trait `trait` under src/, found as
    #deprecate finds the declaration, where the rename table no longer deprecates it."""
    for path in sorted((ROOT / "src").rglob("*.rs")):
        if objectgen.OUT in path.parents:
            continue
        text = path.read_text(encoding="utf-8")
        code = mask(text)
        m = re.search(rf"\btrait\s+{trait}\b[^{{;]*\{{", code)
        if not m:
            continue
        open_ = m.end() - 1
        fn = re.search(rf"\bfn\s+{name}\b", code[open_:block(code, open_)])
        if not fn:
            return
        at = text.rfind("\n", 0, open_ + fn.start()) + 1
        # The declaration's attributes and documentation, above it.
        start = at
        while start > 0:
            prev = text.rfind("\n", 0, start - 1) + 1
            line = text[prev:start].strip()
            if not line.startswith(("///", "#[")):
                break
            if line.startswith('#[deprecated(note = "use `'):
                path.write_text(text[:prev] + text[start:], encoding="utf-8")
                return
            start = prev
        return


def banner() -> str:
    return "".join(f"# {line}\n" if line else "#\n"
                   for line in objectgen.LICENSE.read_text(encoding="utf-8").splitlines()) + "\n"


def main() -> None:
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    if len(args) != 2:
        raise SystemExit(__doc__.split("Usage: ")[1])
    catalog = json.loads(Path(args[1]).read_text(encoding="utf-8"))
    # The releasers the catalog states: each function's `release` (MEOS-API's
    # parser/ownership.py) and the function freeing any memory MEOS returns (objectgen's
    # #Model.free_any).
    model = objectgen.Model(catalog, set())
    releasers = {f["release"] for f in catalog["functions"] if f.get("release")}
    releasers |= {model.free_any} if model.free_any else set()
    crate = Crate(Path(args[0]).read_text(encoding="utf-8"), frozenset(releasers))
    group = {f["name"]: f.get("group", "") for f in catalog["functions"]}
    names, named, held_back = ledger(), catalog_names(), deferred()
    # The MEOS functions each class's member of a name calls.
    member_calls = defaultdict(set)
    for (cls, f), ns in names.items():
        for n, _g in ns:
            member_calls[(cls, n)].add(f)
    generated = {(cls, n) for (cls, _f), ns in names.items() for n, _g in ns}
    ours = generated_traits() | {"Class"}
    # Every type of the layer: each temporal family's enum and structs, each other class.
    families = {f + s: f for f in objectgen.TEMPORAL_FAMILIES for s in SUBTYPES}
    families.update({cls: cls for cls, _n in generated if cls not in objectgen.TEMPORAL_FAMILIES})
    # The classes whose names a type answers to: a subtype's struct its concrete class too.
    classes = {typ: {fam} | {fam + sfx for sfx, abstract in objectgen.SUBTYPE_SUFFIX.items()
                             if typ == fam + abstract[1:]}
               for typ, fam in families.items()}
    held, fates, called = set(), defaultdict(dict), defaultdict(dict)
    for typ, family in sorted(families.items()):
        for name, trait, n_args in sorted((n, t, a) for n, forms in crate.methods[typ].items()
                                          for t, (_b, a) in forms.items() if t is not None):
            if trait in ours or trait not in crate.traits:
                continue  # the layer's own trait or a trait of another crate
            if family in objectgen.TEMPORAL_FAMILIES:
                # The temporal types meos 0.3.0 gives their methods through traits alone;
                # a span's struct is the layer's, its members taking the names.
                held.add((typ, name, trait))
            calls = crate.calls(typ, name, trait)
            if len(calls) != 1:
                fates[(trait, name)][typ] = (None, "calls " + ("no MEOS function" if not calls else "several MEOS functions"))
                continue
            (function,) = calls
            members = names.get((family, function), [])
            known = [n for n, _g in members]
            # A successor is the generated member, or a method of a trait of the crate calling
            # the same function (the trait then holds the member's name).
            same = [n for n, gen in members if n != name
                    and crate.arguments(typ, n, gen) == n_args
                    and (gen or crate.calls(typ, n) == {function})]
            if name in known:
                fates[(trait, name)][typ] = (name, function)
            elif any(name in named[c] for c in classes[typ]):
                # The catalog's name of a member, which the method answers by another function.
                fates[(trait, name)][typ] = (name, function)
            elif same:
                fates[(trait, name)][typ] = (same[0], function)
            elif known:
                fates[(trait, name)][typ] = (None, f"{function}, whose member {', '.join(known)} takes other arguments")
            elif deferred_members := [(n, why) for c in (family, *classes[typ])
                                      for n, why in held_back.get((c, function), [])]:
                # A member the catalog assigns the type and the layer does not generate (`nad`
                # of a geography point, whose spheroid argument SQL defaults): the trait's
                # method is the type's only way to the function, so it keeps the name.
                n, why = deferred_members[0]
                fates[(trait, name)][typ] = (None, f"{function}, whose member {n} the layer does not generate: {why}")
            else:
                fates[(trait, name)][typ] = (NONE, f"{function}, of which the layer gives the type no member")
            called[(trait, name)][typ] = function
    METHODS.write_text(
        banner() + "# The methods the crate's traits give each type of the generated layer, which\n"
        "# tools/objectgen.py leaves to the trait. Written by tools/renames.py; regenerate rather than edit.\n"
        + "".join(f"{t}\t{n}\t{tr}\n" for t, n, tr in sorted(held)), encoding="utf-8")
    rows, apply = [], "--apply" in sys.argv
    for (trait, name), per_type in sorted(fates.items()):
        # A type the catalog gives no member of the function (`left` of a geography point,
        # which MEOS has no operation for) neither names a successor nor keeps the name.
        targets = {new for new, _why in per_type.values()} - {NONE} or {None}
        if len(targets) == 1 and None not in targets:
            # A type with no member of the function in its family but a member of the
            # successor's name: the same answer where that member calls the function itself (on
            # the type's concrete class) or both are position operations.
            (new,) = targets
            for typ, (n, _why) in list(per_type.items()):
                if n is not NONE:
                    continue
                function = called[(trait, name)][typ]
                others = set().union(*(member_calls[(c, new)] for c in classes[typ]))
                if not others:
                    continue
                if function in others or all(group[f].endswith("_bbox_pos") for f in others | {function}):
                    per_type[typ] = (new, function)
                else:
                    per_type[typ] = (None, f"{function}, where its member {new} calls {', '.join(sorted(others))}")
            targets = {new for new, _why in per_type.values()} - {NONE} or {None}
        if targets == {name}:
            if apply:
                undeprecate(trait, name)
            rows.append((f"{trait}::{name}", name, "the catalog's name"))
        elif len(targets) == 1 and None not in targets:
            (new,) = targets
            if apply and not deprecate(trait, name, new):
                raise SystemExit(f"no declaration of {trait}::{name} under src/")
            rows.append((f"{trait}::{name}", new, "deprecated: the member of the MEOS function it calls"))
            rows += [(f"{trait}::{name} of {typ}", "-", f"the catalog gives the type no member: it calls {why}")
                     for typ, (n, why) in sorted(per_type.items()) if n is NONE]
        else:
            # The types disagree: each states its own fate, and the trait keeps the name.
            if apply:
                undeprecate(trait, name)
            for typ, (new, why) in sorted(per_type.items()):
                new = None if new is NONE else new
                if new == name:
                    fate = "the catalog's name"
                elif new:
                    fate = "the member of the MEOS function it calls on this type"
                elif why.startswith("calls"):
                    fate = f"the crate's own: it {why}"
                else:
                    fate = f"the crate's own: it calls {why}"
                rows.append((f"{trait}::{name} of {typ}", new or "-", fate))
    RENAMES.write_text(
        banner() + "# The methods meos 0.3.0 gives the types of the generated layer through the crate's\n"
        "# traits, each with the member of the catalog that answers it. Written by tools/renames.py;\n"
        "# regenerate rather than edit.\n"
        + "".join("\t".join(r) + "\n" for r in rows), encoding="utf-8")
    counts = defaultdict(int)
    for _k, _n, fate in rows:
        counts[fate.split(":")[0]] += 1
    print("renames:", ", ".join(f"{n} {k}" for k, n in sorted(counts.items())))


if __name__ == "__main__":
    main()
