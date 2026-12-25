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

# BINDING-HEADER-PARSE-OK: this generator reads only the meos-idl.json catalog
# and the allowlist meos-sys binds, never a MEOS header.
# NO-EXISTING-TOOL: this is the object-layer generator of the crate, the Rust
# projection MEOS.NET's tools/objectgen.py and PyMEOS's classgen.py are for
# their bindings; like #run of objectgen.py it replaces its output directory.
"""Generate the object layer of the meos crate from MEOS-API's meos-idl.json.

The catalog's ``objectModel`` assigns every public MEOS function to the class it
is a member of. This generator projects the classes of the families listed in
#FAMILIES onto Rust: one struct per concrete class, owning the MEOS value it
points to, and one method per member, calling the meos-sys function behind it.
MEOS.NET's tools/objectgen.py and PyMEOS's tools/oo_codegen/classgen.py project
the same model; the rules below are theirs, read for Rust.

A method is named snake(ooName), the catalog's name of the operation re-cased
(MEOS-API carries the SQL name of chapter 18 in ``ooName``), and the catalog's
``readableName`` of a member is a second method calling the same function. A
member of an abstract class (Span) is a member of each concrete class below it,
its operands typed as the class's SQL signatures instantiate them. Members of
one name over several operand types (``adjacent`` with a float, a span or a span
set) are one generic method bound by the operation's trait in the ops module,
so ``span.adjacent(1.5)`` and ``span.adjacent(&other)`` both resolve statically.
An SQL signature binding a C argument (``boundArgs``) passes the bound value, as an
operator passes the default of an argument besides its two operands (``argDefaults``:
``nad`` of a geography computes on the spheroid, as SQL's two-argument form does), a
geometry is a geos::Geometry, whose members come with the geos feature, and a scalar
the PG wrapper answers NULL for is an Option.

The temporal families of #TEMPORAL_FAMILIES are types the crate defines (TFloat, an
enum over its TFloatInstant, TFloatSequence and TFloatSequenceSet structs): the
generator gives each the members of the family and of its ancestors in the catalog's
lattice, and each struct those of its concrete subtype class (TFloatInst and its
TInstant), in a macro invoked for every type of the class. A name a trait of the crate
gives the type (tools/crate-methods.txt, which tools/renames.py writes) stays the
trait's.

Every member reaches the layer or is reported in tools/objectgen-ledger.txt with
the reason no rule of this generator reads it; nothing is wrapped by hand.

Usage:
    python3 tools/objectgen.py path/to/meos-idl.json

Writes src/generated/ and tools/objectgen-ledger.txt, replacing them.
"""

from __future__ import annotations

import argparse
import json
import re
import shutil
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "sys"))
sys.dont_write_bytecode = True  # no sys/__pycache__ beside the committed sources
from license_banner import c_banner  # noqa: E402

OUT = ROOT / "src" / "generated"
LEDGER = ROOT / "tools" / "objectgen-ledger.txt"
# The methods the crate's traits give the types of the layer (TFloat's at_value, of the
# trait Temporal), which tools/renames.py writes: the layer leaves those names to the trait.
HELD = ROOT / "tools" / "crate-methods.txt"
ALLOWLIST = ROOT / "sys" / "allowlist.txt"
LICENSE = ROOT / "LICENSE"

# The families this layer generates: the abstract classes of the catalog's
# Collection companion whose concrete classes it writes. Each family the layer
# gains adds its abstract class here.
FAMILIES = ("Set", "Span", "SpanSet", "Box")

# The temporal families of the catalog's lattice the crate defines as an enum over its
# instant, sequence and sequence-set structs (TFloat over TFloatInstant, TFloatSequence and
# TFloatSequenceSet), the shape meos 0.3.0 releases: the layer gives each of those types the
# members the lattice assigns the family and its ancestors.
TEMPORAL_FAMILIES = ("TBool", "TText", "TInt", "TFloat", "TGeomPoint", "TGeogPoint", "TGeometry", "TGeography")

# The trait of the crate a temporal value is, and the bound an argument of a family takes.
TEMPORAL_TRAIT = "crate::Temporal"

# The suffix of the catalog's concrete subtype classes (TFloatInst, TFloatSeq, TFloatSeqSet,
# as its summary's concreteClasses spell them) and the abstract subtype class of each; and
# the subtype traits of the crate whose from_inner reads a value of the subtype's C type.
SUBTYPE_SUFFIX = {"Inst": "TInstant", "Seq": "TSequence", "SeqSet": "TSequenceSet"}
SUBTYPE_TRAITS = {"TInstant": "crate::TInstant", "TSequence": "crate::TSequence", "TSequenceSet": "crate::TSequenceSet"}

# The attribute of a member the crate's geos feature carries: one taking or answering a
# geometry, or a value of a spatial temporal family.
GEOS = '#[cfg(feature = "geos")]'

# The by-value guards a PG wrapper returns NULL on, as the catalog states them
# (`shape.nullableResult`), each by the value it tests: the distance sentinel is the maximum of
# the type the C function answers in. The map of JMEOS's tools/codegen_jvm.py #_SENTINEL_GUARD
# and of MobilityDuck's SCALAR_NULL_GUARD.
SENTINEL_GUARD = {"if (result == DBL_MAX)": "max",
                  "if (datum_eq(result, distance_sentinel(basetype), basetype))": "max",
                  "if (result < 0)": "neg"}

# The Rust scalar each C scalar is, keyed by the slot's `canonical`.
SCALARS = {
    "bool": "bool",
    "double": "f64",
    "float": "f32",
    "int": "i32",
    "int8_t": "i8",
    "int16_t": "i16",
    "int32_t": "i32",
    "int64_t": "i64",
    "uint8_t": "u8",
    "uint16_t": "u16",
    "uint32_t": "u32",
    "uint64_t": "u64",
    "size_t": "usize",
}

# The C values the crate reads as a chrono value: the Rust type, how a Rust value
# becomes the C one, how a C value becomes the Rust one (crate::utils).
CHRONO = {
    "TimestampTz": ("DateTime<Utc>", "crate::utils::to_meos_timestamp(&{})",
                    "crate::utils::from_meos_timestamp({})"),
    "DateADT": ("NaiveDate", "crate::utils::to_meos_date({})", "crate::utils::from_meos_date({})"),
}

# The members a Rust standard trait states, implemented as that trait from the
# catalog member rather than as a method of their name: `cmp` answering an
# integer would hide Ord::cmp, and PartialOrd answers lt, le, gt and ge from it.
STD_TRAIT = {
    "eq": "PartialEq",
    "ne": "PartialEq",
    "cmp": "Ord",
    "lt": "PartialOrd",
    "le": "PartialOrd",
    "gt": "PartialOrd",
    "ge": "PartialOrd",
    "hash": "Hash",
    "copy": "Clone",
}

RUST_KEYWORDS = {
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn",
    "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref",
    "return", "self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use",
    "where", "while", "async", "await", "dyn", "abstract", "become", "box", "do", "final",
    "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try",
}


def clean(c_type: str) -> str:
    """A C type without its qualifiers, its pointer stars kept: `const Span *` is `Span *`."""
    return re.sub(r"\s+", " ", c_type.replace("const ", "")).strip()


def snake(oo_name: str) -> str:
    """The snake case of an ooName, as PyMEOS's classgen #snake writes it: a word at each
    capital, a run of capitals one word, and a hex format one word with its format
    (``asHexWKB`` is ``as_hexwkb``); a Rust keyword takes a trailing underscore."""
    words = re.findall(r"[A-Z]+(?=[A-Z][a-z])|[A-Z]?[a-z0-9]+|[A-Z]+[0-9]*", oo_name)
    for i in range(len(words) - 1, 0, -1):
        if words[i - 1] == "Hex" and words[i].isupper():
            words[i - 1: i + 1] = [words[i - 1] + words[i]]
    name = "_".join(w.lower() for w in words) if words else oo_name.lower()
    return name + "_" if name in RUST_KEYWORDS else name


def pascal(name: str) -> str:
    """The trait of an operation: its method name in upper camel case."""
    return "".join(w[:1].upper() + w[1:] for w in name.rstrip("_").split("_"))


class Model:
    """The catalog read for the layer: its functions, the classes of #FAMILIES and the
    SQL type name of each class."""

    def __init__(self, idl: dict, bound: set[str]):
        self.idl = idl
        self.functions = {f["name"]: f for f in idl["functions"]}
        # An enum MEOS reads and writes as text (interpType through interptype_from_string and
        # interptype_name) crosses as that text, as SQL writes it ('linear'): the function the
        # catalog's enums[].text names reads it.
        self.enum_text = {e["name"]: e["text"] for e in idl["enums"] if e.get("text")}
        self.bound = bound
        om = idl["objectModel"]
        self.classes = om["classes"]
        # The class trees the companions state (Collection, Box, Value), as one tree of nodes.
        self.nodes = {name: node for tree in om["companions"].values() if isinstance(tree, dict)
                      for name, node in (tree.get("nodes") or {}).items()}
        # The temporal lattice (Temporal, TNumber, TFloat, ...) is a class tree as they are.
        self.nodes.update({name: node for name, node in om["lattice"].items()
                           if isinstance(node, dict) and "kind" in node})
        # The structs of a temporal family, one per subtype of the catalog's subtype axis
        # (TInstant is TFloatInstant).
        self.subtypes = [v["class"].removeprefix("T") for v in om["axes"]["subtype"]["values"] if v.get("class")]
        # A class's SQL type is its name in lower case (FloatSpan is floatspan), the
        # spelling chapter 18 and the SQL signatures of the catalog use.
        self.by_sql = {name.lower(): name for name in self.nodes}
        # The values of the macros and enum constants an SQL signature binds an argument to
        # (`boundArgs`: REST_AT, INTERP_NONE).
        self.macros = {m["name"]: m["value"] for m in idl.get("macros") or [] if "value" in m}
        self.constants = {v["name"]: e["name"] for e in idl.get("enums") or [] for v in e.get("values") or []}
        # What releases a value of a C type is the catalog's to say (`release`, MEOS-API's
        # parser/ownership.py), as MEOS.NET's objectgen reads it: each function answering one
        # value of it the caller owns (`ownership` `caller`, no `shape.arrayReturn`, whose
        # values are views into one block) states the releaser taking the pointer alone
        # (`meos_free`, `rtree_free`), or nothing where no rule frees the value whole.
        self.release_by_ctype: dict[str, set[str | None]] = {}
        for f in idl["functions"]:
            if f.get("ownership") != "caller" or (f.get("shape") or {}).get("arrayReturn"):
                continue
            base = clean(f["returnType"]["canonical"]).removesuffix("*").strip()
            self.release_by_ctype.setdefault(base, set()).add(f.get("release"))
        # The function MEOS states frees any memory it returns: a void function whose one
        # parameter is a `void *` it frees (`@freed`, meos_free). A block of values MEOS
        # answers is one such allocation.
        self.free_any = next((f["name"] for f in idl["functions"]
                              if f["returnType"]["canonical"] == "void"
                              and [(clean(p["canonical"]), p.get("ownership")) for p in f.get("params") or []]
                              == [("void *", "freed")]), None)

    def leaves(self) -> list[tuple[str, str]]:
        """(family, concrete class) for each concrete class of #FAMILIES, in model order."""
        out = []
        for family in FAMILIES:
            for child in self.nodes[family]["children"]:
                if self.nodes[child]["kind"] == "leaf" and child in self.classes:
                    out.append((family, child))
        return out

    def ctype(self, cls: str) -> str:
        return self.classes[cls]["cType"]

    def release_of(self, cls: str) -> str:
        """The function the catalog states releases a value of the class: the one `release`
        every function answering one value of its C type states (#release_by_ctype). A class
        the catalog states no single release of stops the generation."""
        stated = self.release_by_ctype.get(self.ctype(cls)) or set()
        if len(stated) != 1 or None in stated:
            raise SystemExit(f"the catalog states no single release of a {self.ctype(cls)}: {sorted(map(str, stated))}")
        return next(iter(stated))

    def release_of_any(self) -> str:
        """The function the catalog states frees any memory MEOS returns (#free_any), which
        releases a block of values; a catalog stating none stops the generation."""
        if self.free_any is None:
            raise SystemExit("the catalog states no function freeing any memory MEOS returns")
        return self.free_any

    def temporal(self) -> list[str]:
        """The temporal families of #TEMPORAL_FAMILIES the catalog's lattice states."""
        return [f for f in TEMPORAL_FAMILIES if f in self.classes and self.nodes.get(f, {}).get("kind") == "leaf"]

    def subtype(self, cls: str) -> tuple[str, str, str] | None:
        """For a concrete subtype class of a temporal family (TFloatInst): the family, its
        abstract subtype class and the crate's struct of both (TFloat, TInstant, TFloatInstant)."""
        for family in self.temporal():
            for suffix, abstract in SUBTYPE_SUFFIX.items():
                if cls == family + suffix:
                    return family, abstract, family + abstract[1:]
        return None

    def concrete(self, family: str) -> list[str]:
        """The concrete subtype classes of a temporal family the catalog states."""
        return [family + s for s in SUBTYPE_SUFFIX if family + s in self.classes]

    def family_of(self, cls: str) -> str | None:
        """The temporal family of a family or of one of its concrete subtype classes."""
        if cls in self.temporal():
            return cls
        sub = self.subtype(cls)
        return sub[0] if sub else None

    def rust(self, cls: str) -> str:
        """The Rust type of a class: the crate's struct of a concrete subtype class."""
        sub = self.subtype(cls)
        return sub[2] if sub else cls

    def receivers(self, leaf: str) -> list[str]:
        """The Rust types a class's members are methods of: a temporal family's enum and its
        subtype structs, a concrete subtype class its struct, any other class its own struct."""
        if leaf in self.temporal():
            return [leaf] + [leaf + s for s in self.subtypes]
        return [self.rust(leaf)]

    def spatial(self, leaf: str) -> bool:
        """Whether a temporal family (or one of its subtype classes) is spatial (TSpatial is
        among its ancestors): the crate defines those types with its geos feature."""
        family = self.family_of(leaf)
        return family is not None and "TSpatial" in (self.nodes.get(family, {}).get("ancestors") or [])

    def chain(self, leaf: str) -> list[str]:
        """The abstract classes whose members a concrete class has: its family, or for a
        temporal family every ancestor of the lattice."""
        sub = self.subtype(leaf)
        if sub:
            return [sub[1]]
        node = self.nodes[leaf]
        return list(node.get("ancestors") or []) if leaf in self.temporal() else [node["parent"]]

    def members(self, family: str, leaf: str) -> list[dict]:
        """The members of a concrete class: its own, those of its abstract class, and the
        operators of its abstract class that an `instantiations` pair gives it, each with
        its other operand's class. A pair naming its own operation (`left_span_span` is
        `before` over time spans) is also a member of that name, and a member the catalog
        gives a `readableName` is also a member of that name, as MEOS.NET's
        #_instantiate and #with_readable_names state them."""
        out = []
        for kind in ("methods", "operators"):
            for e in self.classes[leaf].get(kind) or []:
                out.append(dict(e, owner=leaf))
        # A family the model gives no class of its own (Box) gives no members.
        for family in self.chain(leaf):
            out += self.inherited(family, leaf)
        named = [dict(e, ooName=e["readableName"], readableOf=e["ooName"])
                 for e in out if e.get("readableName")]
        return out + named

    def inherited(self, family: str, leaf: str) -> list[dict]:
        """The members of an abstract class a concrete class has."""
        out = []
        abstract = self.classes.get(family) or {}
        for e in abstract.get("methods") or []:
            out.append(dict(e, owner=family))
        for e in abstract.get("operators") or []:
            pairs = [p for p in e.get("instantiations") or [] if p["receiverClass"] == leaf]
            if not e.get("instantiations"):
                out.append(dict(e, owner=family))
            for p in pairs:
                member = {k: v for k, v in e.items() if k != "instantiations"}
                member.update(owner=family, otherClass=p["otherClass"])
                out.append(member)
                if p.get("ooName") and p["ooName"] != e["ooName"]:
                    out.append(dict(member, ooName=p["ooName"], readableName=None))
        return out


class Method:
    """One method of a class: its name, its Rust parameters, its answer and its body."""

    def __init__(self, name: str, entry: dict, function: dict):
        self.name = name
        self.entry = entry
        self.function = function
        self.receiver = False         # takes &self
        self.params: list[tuple[str, str]] = []  # (name, Rust type) beyond the receiver
        self.prelude: list[str] = []  # statements before the call
        self.args: list[str] = []     # the C call's arguments
        self.text: str | None = None  # the parameter of a text a constructor reads
        self.bytes = False            # a constructor reading a byte slice
        self.ret = "()"
        self.wrap = "{}"              # the answer as an expression of the call's result
        self.operand: tuple[str, str] | None = None  # (name, Rust type) of an operator's other operand
        self.out: tuple[str, str, str] | None = None  # (variable, Rust type, answer) of a value written to an out-parameter


class Generator:
    def held(self) -> dict[str, dict[str, str]]:
        """Each Rust type's names the crate's traits hold, with the trait holding each."""
        out: dict[str, dict[str, str]] = defaultdict(dict)
        if HELD.exists():
            for line in HELD.read_text(encoding="utf-8").splitlines():
                if line and not line.startswith("#"):
                    typ, name, trait = line.split("\t")
                    out[typ][name] = trait
        return out

    def __init__(self, model: Model):
        self.m = model
        self.ledger: list[tuple[str, str]] = []
        self.holds = self.held()
        # The names each Rust type is given, so that a subtype class does not give its
        # struct a name the family gives it.
        self.given: dict[str, set[str]] = defaultdict(set)

    def defer(self, cls: str, entry: dict, reason: str) -> None:
        self.ledger.append((f"{cls}.{snake(entry['ooName'])} {entry['function']}", reason))

    # -- typing ----------------------------------------------------------------

    def signature(self, leaf: str, entry: dict, f: dict, at: int | None) -> dict | None:
        """The SQL signature of the function for this class: the one whose receiver argument
        is the class (or, for a member taking no receiver, whose answer is the class), and
        for an operator whose other argument is the class `otherClass` names."""
        sql = (self.m.family_of(leaf) or leaf).lower()
        other = (entry.get("otherClass") or "").lower() or None
        fits = []
        for s in f.get("sqlSignatures") or []:
            args = s.get("args") or []
            if at is None:
                # A constructor answers the class; an operator the model makes static
                # (`receiver: none`) takes it as one of its arguments.
                if s.get("ret") == sql or (entry.get("role") == "operator" and sql in args):
                    fits.append(s)
                continue
            if len(args) <= at or args[at] != sql:
                continue
            # An operator's form takes two operands; an argument SQL defaults is no operand.
            defaults = s.get("argDefaults") or [None] * len(args)
            operands = sum(d is None for d in defaults)
            if other and entry.get("role") == "operator" and (operands != 2 or args[1 - at] != other):
                continue
            fits.append(s)
        # Of the signatures of the class, the one binding fewest arguments (`asText(floatspan,
        # int)` over `asText(floatspan)`, which binds the digits), so the method takes every
        # argument some SQL form of the class takes.
        return min(fits, key=lambda s: len(s.get("boundArgs") or {}), default=None)

    def answer_class(self, leaf: str, entry: dict, sig: dict | None) -> str | None:
        """The class a pointer answer is wrapped in: the `returnInstantiations` pair of the
        class, else the receiver's class where the member `answersReceiver`, else the class
        the SQL signature answers."""
        for r in entry.get("returnInstantiations") or []:
            if r.get("receiverClass") == leaf:
                return r.get("returnClass")
        if entry.get("answersReceiver"):
            return leaf
        if sig and sig.get("ret"):
            return self.m.by_sql.get(sig["ret"].removesuffix("[]"))
        return None

    def bound_value(self, c: str, value: str, const: bool) -> str | None:
        """The Rust expression of the value an SQL signature binds a C argument to: a literal,
        a macro's value, an enum constant of meos-sys or a null pointer."""
        if value in ("true", "false"):
            return value
        if value == "NULL" and c.endswith(" *"):
            return "std::ptr::null()" if const else "std::ptr::null_mut()"
        if re.fullmatch(r"-?\d+(\.\d+)?", value):
            return value + ".0" if c in ("double", "float") and "." not in value else value
        if value in self.m.macros:
            v = self.m.macros[value]
            return "true" if v is True else "false" if v is False else str(v)
        if value in self.m.constants:
            return f"meos_sys::{value}"
        return None

    def gated(self, text: str) -> bool:
        """Whether a text names a geometry or a type of a spatial temporal family, which
        the crate's geos feature defines."""
        names = [t for f in self.m.temporal() if self.m.spatial(f) for t in self.m.receivers(f)]
        return "geos::" in text or any(re.search(rf"\b{t}\b", text) for t in names)

    def generated(self, cls: str | None) -> bool:
        return cls is not None and (any(cls == leaf for _f, leaf in self.m.leaves()) or cls in self.m.temporal())

    def method(self, leaf: str, entry: dict) -> Method | None:
        fname = entry["function"]
        f = self.m.functions.get(fname)
        if f is None:
            self.defer(leaf, entry, "function absent from the catalog")
            return None
        if fname not in self.m.bound:
            self.defer(leaf, entry, "no meos-sys function")
            return None
        if entry.get("ooExclude"):
            self.defer(leaf, entry, f"ooExclude: {entry.get('ooExcludeReason') or 'the model leaves it out'}")
            return None
        params = f.get("params") or []
        shape = f.get("shape") or {}
        outs = set(shape.get("outParams") or [])
        arrays = {a["param"]: a for a in shape.get("inputArrays") or []}
        lengths = {a["lengthFrom"]["name"] for a in arrays.values()
                   if (a.get("lengthFrom") or {}).get("kind") == "param"}
        # The length of an array argument, typed as the C parameter naming it.
        length_of: dict[str, str] = {}
        for a in arrays.values():
            ref = a.get("lengthFrom") or {}
            if ref.get("kind") != "param":
                continue
            lp = next(p for p in params if p["name"] == ref["name"])
            n = f"{self.param_name(a['param'])}.len()"
            length_of[ref["name"]] = (n if clean(lp["canonical"]) == "size_t"
                                      else f'i32::try_from({n}).expect("MEOS reads at most i32::MAX values")')
        ctype = self.m.ctype(leaf)
        meth = Method(self.name(entry, f), entry, f)

        # The receiver: the first parameter, or the second for an operator the model
        # reflects onto its right operand; none for a constructor.
        at: int | None = None
        if entry.get("role") == "operator":
            at = None if entry.get("receiver") == "none" else (1 if entry.get("receiver") == "right" else 0)
        elif params and clean(params[0]["canonical"]) == f"{ctype} *":
            at = 0
        if at is not None and (len(params) <= at or clean(params[at]["canonical"]) != f"{ctype} *"):
            self.defer(leaf, entry, "receiver is no value of the class")
            return None
        if at is not None and "const" not in params[at]["canonical"]:
            self.defer(leaf, entry, "changes its receiver in place")
            return None
        meth.receiver = at is not None
        sig = self.signature(leaf, entry, f, at)
        sql_args = (sig or {}).get("args") or []
        bound = dict((sig or {}).get("boundArgs") or {})
        inputs = [p for p in params if p["name"] not in outs and p["name"] not in lengths and p["name"] not in bound]
        # An operator takes its receiver and one other operand, as the catalog's entry states
        # them (`receiver`, `other`): an argument besides them that the SQL signature gives a
        # default (`spheroid` of nad over a geography, true) takes it, as an argument the
        # signature binds does, and the method answers what SQL answers when the argument is
        # left out. Any other member keeps every argument its SQL form takes. Each default is
        # matched to its C argument through `sqlArgParams`, else by position.
        defaults = (sig or {}).get("argDefaults") or []
        if (entry.get("role") == "operator" and any(d is not None for d in defaults)
                and len(sql_args) == len(inputs)):
            order = (sig or {}).get("sqlArgParams") or [p["name"] for p in inputs]
            given = {name: d for name, d in zip(order, defaults) if d is not None}
            bound.update(given)
            sql_args = [a for name, a in zip(order, sql_args) if name not in given]
            inputs = [p for p in inputs if p["name"] not in given]
        ret = clean(f["returnType"]["canonical"])

        for i, p in enumerate(params):
            pname = p["name"]
            c = clean(p["canonical"])
            const = "const" in p["canonical"]
            if i == at:
                # A subtype's struct answers its Temporal pointer, which is its TInstant.
                meth.args.append("self.inner().cast()" if self.m.subtype(leaf) else "self.inner()")
                continue
            if pname in bound:
                # An argument the SQL signature of the class binds (`maxdd` of an intspan).
                value = self.bound_value(c, str(bound[pname]), const)
                if value is None:
                    self.defer(leaf, entry, f"argument {pname} is bound to {bound[pname]}, which has no rule")
                    return None
                meth.args.append(value)
                continue
            if pname in lengths:
                meth.args.append(length_of[pname])
                continue
            if pname in outs:
                if c == "size_t *" and ret in ("char *", "uint8_t *"):
                    meth.prelude.append("let mut size_out: usize = 0;")
                    meth.args.append("&raw mut size_out")
                    continue
                if c == "int *" and shape.get("arrayReturn"):
                    meth.prelude.append("let mut count: i32 = 0;")
                    meth.args.append("&raw mut count")
                    continue
                # The value a function answering whether it found it writes to its one
                # out-parameter (`intset_value_n`) is an Option of that value.
                elem = c[:-1].rstrip()  # the type the out-parameter points to
                if shape.get("nullableResult") and ret == "bool" and outs == {pname} and meth.out is None:
                    var = self.param_name(pname)
                    if elem in SCALARS:
                        rt = SCALARS[elem]
                        meth.prelude.append(f"let mut {var}: {rt} = Default::default();")
                        meth.out = (var, rt, var)
                    elif elem in CHRONO:
                        rt = CHRONO[elem][0]
                        meth.prelude.append(f"let mut {var}: meos_sys::{elem} = 0;")
                        meth.out = (var, rt, CHRONO[elem][2].format(var))
                    elif elem == "text *":
                        meth.prelude.append(f"let mut {var}: *mut meos_sys::text = std::ptr::null_mut();")
                        meth.out = (var, "String", f"crate::utils::take_text({var})")
                    if meth.out is not None:
                        meth.args.append(f"&raw mut {var}")
                        continue
                self.defer(leaf, entry, f"out-parameter {pname} ({c})")
                return None
            rust = self.param_name(pname)
            if pname in arrays:
                elem = clean(arrays[pname]["element"]["canonical"])
                if elem == "uint8_t" and entry.get("role") == "constructor":
                    # The bytes a reader reads (`span_from_wkb`).
                    meth.params.append((rust, "&[u8]"))
                    meth.args.append(f"{rust}.as_ptr()")
                    meth.bytes = True
                elif elem in SCALARS and const:
                    meth.params.append((rust, f"&[{SCALARS[elem]}]"))
                    meth.args.append(f"{rust}.as_ptr()")
                elif elem in CHRONO and const:
                    meth.params.append((rust, f"&[{CHRONO[elem][0]}]"))
                    meth.prelude.append(f"let {rust}: Vec<_> = {rust}.iter().map(|&v| {CHRONO[elem][1].format('v')}).collect();")
                    meth.args.append(f"{rust}.as_ptr()")
                elif elem == "text *":
                    # Each text is made for the call and released after it, as the set it
                    # makes holds copies (`textset_make`).
                    meth.params.append((rust, "&[&str]"))
                    meth.prelude += [
                        f"let {rust}: Vec<_> = {rust}.iter().map(|v| crate::utils::to_ctext(v)).collect();",
                        f"let mut {rust}_ptrs: Vec<_> = {rust}.iter().map(crate::utils::Owned::as_ptr).collect();"]
                    meth.args.append(f"{rust}_ptrs.as_mut_ptr()")
                else:
                    self.defer(leaf, entry, f"array argument {pname} of {elem}")
                    return None
                continue
            if c in SCALARS:
                # A scalar of a method is any value converting into it (a WKBVariant into
                # the u8 of its flags, an f32 into an f64); an operator's operand is the
                # type itself, the one its operation's trait is implemented for.
                if entry.get("role") == "operator":
                    meth.params.append((rust, SCALARS[c]))
                    meth.args.append(rust)
                else:
                    meth.params.append((rust, f"impl Into<{SCALARS[c]}>"))
                    meth.args.append(f"{rust}.into()")
                continue
            if c in CHRONO:
                rt, to_c, _ = CHRONO[c]
                meth.params.append((rust, rt))
                meth.args.append(to_c.format(rust))
                continue
            if c in self.m.enum_text:
                meth.params.append((rust, "&str"))
                meth.prelude.append(f'let {rust} = std::ffi::CString::new({rust}).expect("a C string holds no NUL");')
                meth.args.append(f"meos_sys::{self.m.enum_text[c]['fromString']}({rust}.as_ptr())")
                continue
            if c == "GSERIALIZED *" and sig and len(sql_args) == len(inputs):
                # A geometry or geography, read by GEOS and made for the call.
                kind = re.sub(r"\(.*", "", sql_args[inputs.index(p)])
                if kind not in ("geometry", "geography"):
                    self.defer(leaf, entry, f"argument {pname} is a {kind}, not a geometry")
                    return None
                meth.params.append((rust, "&geos::Geometry"))
                meth.prelude.append(f"let {rust} = crate::temporal::to_gserialized({rust}, {str(kind == 'geography').lower()});")
                meth.args.append(f"{rust}.as_ptr()")
                continue
            if c == "Interval *" and const:
                meth.params.append((rust, "TimeDelta"))
                meth.prelude.append(f"let {rust} = crate::utils::create_interval({rust});")
                meth.args.append(f"&raw const {rust}")
                continue
            if c == "char *" and const and entry.get("role") == "constructor" and meth.text is None:
                meth.params.append((rust, "&str"))
                meth.args.append("text")
                meth.text = rust
                continue
            if c == "char *" and const:
                # A C string any other function reads (`jsonbset_to_intset`'s key).
                meth.params.append((rust, "&str"))
                meth.prelude.append(f'let {rust} = std::ffi::CString::new({rust}).expect("a C string holds no NUL");')
                meth.args.append(f"{rust}.as_ptr()")
                continue
            if c == "text *":
                # A text is made for the call and released after it.
                meth.params.append((rust, "&str"))
                meth.prelude.append(f"let {rust} = crate::utils::to_ctext({rust});")
                meth.args.append(f"{rust}.as_ptr()")
                continue
            if c.endswith(" *") and const:
                # A value of a class: the other operand of an operator takes the class
                # `otherClass` names, any other the class its SQL argument names.
                cls = None
                if entry.get("role") == "operator" and entry.get("otherClass") and at is not None:
                    cls = entry["otherClass"]
                elif sig and len(sql_args) == len(inputs):
                    cls = self.m.by_sql.get(sql_args[inputs.index(p)])
                if cls is None:
                    self.defer(leaf, entry, f"argument {pname} names no class")
                    return None
                if not self.generated(cls):
                    self.defer(leaf, entry, f"argument {pname} is a {cls}, a class the layer does not generate")
                    return None
                if c != f"{self.m.ctype(cls)} *":
                    self.defer(leaf, entry, f"argument {pname} is a {c}, not the {cls} it names")
                    return None
                if cls in self.m.temporal():
                    # A temporal value of the family: its enum or any of its subtype structs.
                    meth.params.append((rust, f"&impl {TEMPORAL_TRAIT}<Enum = {cls}>"))
                else:
                    meth.params.append((rust, f"&{cls}"))
                meth.args.append(f"{rust}.inner()")
                continue
            self.defer(leaf, entry, f"argument {pname} ({c}) has no rule")
            return None

        if not self.answer(leaf, entry, f, sig, meth):
            return None
        if entry.get("role") == "operator" and meth.receiver and len(meth.params) == 1:
            meth.operand = meth.params[0]
        return meth

    def answer(self, leaf: str, entry: dict, f: dict, sig: dict | None, meth: Method) -> bool:
        c = clean(f["returnType"]["canonical"])
        shape = f.get("shape") or {}
        # The answer is absent where the catalog states a guard (`nullableResult`) whose
        # encoding (`noAnswer`, MEOS-API #325) is NULL; a catalog stating the guard and not
        # its encoding answers a pointer, whose absence is NULL, as #325 encodes it.
        nullable = bool(shape.get("nullableResult")) and (
            shape.get("noAnswer") == "null" or ("noAnswer" not in shape and c.endswith(" *")))
        sized = "&raw mut size_out" in meth.args
        if f.get("ownership") == "borrowed":
            self.defer(leaf, entry, "answers a value MEOS keeps")
            return False
        if meth.out is not None:
            var, rt, value = meth.out
            meth.ret = f"Option<{rt}>"
            meth.wrap = f"{{}}.then_some({var})" if value == var else f"{{}}.then(|| {value})"
            return True
        if c == "void":
            return True
        # The test of a scalar answering nothing: the catalog's own (`noAnswerTest`, which
        # meos-sys states as meos_sys::no_answer), else the value the guard of its PG wrapper
        # tests (#SENTINEL_GUARD).
        guard = SENTINEL_GUARD.get(shape.get("nullableResult") or "")
        if "noAnswerTest" in shape:
            answers = f"!meos_sys::no_answer::{f['name']}(*r)"
        elif guard == "max" and SCALARS.get(c) in ("f64", "i32", "i64"):
            answers = f"*r < {SCALARS[c]}::MAX"
        elif guard == "neg":
            answers = "*r >= 0"
        else:
            answers = None
        if c == "int" and sig and sig.get("ret") == "boolean":
            # A predicate MEOS answers as an int: positive is true, zero false, and a value
            # the test refuses, the answer SQL gives as NULL (`eintersects_tgeo_geo` of two
            # values sharing no time).
            if answers:
                meth.ret, meth.wrap = "Option<bool>", f"Some({{}}).filter(|r| {answers}).map(|r| r > 0)"
            else:
                meth.ret, meth.wrap = "bool", "{} > 0"
            return True
        if c in SCALARS and answers:
            # A value the PG wrapper answers NULL for (`nad_tfloat_tfloat` of two values
            # sharing no time) is None.
            meth.ret, meth.wrap = f"Option<{SCALARS[c]}>", f"Some({{}}).filter(|r| {answers})"
            return True
        if c in SCALARS:
            meth.ret = SCALARS[c]
            return True
        if c in CHRONO:
            meth.ret, meth.wrap = CHRONO[c][0], CHRONO[c][2]
            return True
        if c == "Interval *":
            meth.ret, meth.wrap = "TimeDelta", "crate::utils::from_owned_interval({})"
            return True
        if c == "char *" and sized:
            meth.ret = "String"
            meth.wrap = "unsafe { crate::utils::take_meos_string({}, size_out) }.expect(\"MEOS writes its text as UTF-8\")"
            return True
        if c == "uint8_t *" and sized:
            meth.ret, meth.wrap = "Vec<u8>", "unsafe { crate::utils::take_meos_bytes({}, size_out) }"
            return True
        if c == "text *":
            if nullable:
                self.defer(leaf, entry, "answers a text MEOS may not give")
                return False
            meth.ret, meth.wrap = "String", "crate::utils::take_text({})"
            return True
        array = shape.get("arrayReturn")
        if array:
            # An array of values (`intset_values`), each read as its Rust value.
            elem = clean(array["element"]["canonical"])
            taken = "unsafe { crate::utils::take_meos_array({}, count) }"
            if c == f"{elem} *" and elem in SCALARS:
                meth.ret, meth.wrap = f"Vec<{SCALARS[elem]}>", taken
                return True
            if c == f"{elem} *" and elem in CHRONO:
                path = CHRONO[elem][2].removesuffix("({})")
                meth.ret, meth.wrap = f"Vec<{CHRONO[elem][0]}>", f"{taken}.into_iter().map({path}).collect()"
                return True
            if c == "text **" and elem == "text *":
                meth.ret, meth.wrap = "Vec<String>", f"{taken}.into_iter().map(crate::utils::take_text).collect()"
                return True
        if c == "GSERIALIZED *" and sig and re.sub(r"\(.*", "", sig.get("ret") or "") in ("geometry", "geography"):
            if nullable:
                self.defer(leaf, entry, "answers a geometry MEOS may not give")
                return False
            meth.ret, meth.wrap = "Result<geos::Geometry, geos::Error>", "crate::temporal::take_geometry({})"
            return True
        family = self.m.family_of(leaf)
        if family and c.removesuffix(" *") in SUBTYPE_TRAITS and not array:
            # An instant, sequence or sequence set of the receiver's family.
            sub = c.removesuffix(" *")
            rt, read = family + sub[1:], f"<{family + sub[1:]} as {SUBTYPE_TRAITS[sub]}>::from_inner"
            if nullable:
                meth.ret, meth.wrap = f"Option<{rt}>", f"Some({{}}).filter(|p| !p.is_null()).map({read})"
            else:
                meth.ret, meth.wrap = rt, f"{read}({{}})"
            return True
        if family and array and clean(array["element"]["canonical"]).removesuffix(" *") in SUBTYPE_TRAITS \
                and c == clean(array["element"]["canonical"]) + "*":
            # The instants (sequences) of a value, each owned by its struct.
            sub = clean(array["element"]["canonical"]).removesuffix(" *")
            rt, read = family + sub[1:], f"<{family + sub[1:]} as {SUBTYPE_TRAITS[sub]}>::from_inner"
            meth.ret = f"Vec<{rt}>"
            meth.wrap = f"unsafe {{ crate::utils::take_meos_array({{}}, count) }}.into_iter().map({read}).collect()"
            return True
        cls = self.answer_class(leaf, entry, sig)
        if f["name"] == self.copy_function(leaf):
            # The copy member answers a value of the receiver's own class.
            cls = leaf
        if array:
            elem = clean(array["element"]["canonical"])
            # An array whose element is the C type of one class alone (TBox) is of that class.
            owners = [lf for _f, lf in self.m.leaves() if self.m.ctype(lf) == elem]
            if not self.generated(cls) and len(owners) == 1:
                cls = owners[0]
            if not self.generated(cls) or elem != self.m.ctype(cls) or c != f"{elem} *":
                self.defer(leaf, entry, f"answers an array of {elem}")
                return False
            meth.ret = f"Vec<{cls}>"
            meth.wrap = f"{cls}::from_block({{}}, count)"
            return True
        if c.endswith(" *") and cls is not None:
            if not self.generated(cls):
                self.defer(leaf, entry, f"answers a {cls}, a class the layer does not generate")
                return False
            if c != f"{self.m.ctype(cls)} *":
                self.defer(leaf, entry, f"answers a {c}, not the {cls} it names")
                return False
            if cls in self.m.temporal():
                # A temporal value is its family's enum, of the subtype MEOS answers.
                if nullable:
                    meth.ret, meth.wrap = f"Option<{cls}>", f"crate::factory_or_none::<{cls}>({{}})"
                else:
                    meth.ret, meth.wrap = cls, f"crate::factory::<{cls}>({{}})"
                return True
            if nullable:
                meth.ret, meth.wrap = f"Option<{cls}>", f"{cls}::from_nullable({{}})"
            else:
                meth.ret, meth.wrap = cls, f"{cls}::from_inner({{}})"
            return True
        self.defer(leaf, entry, f"answer ({c}) names no class")
        return False

    # -- names -----------------------------------------------------------------

    def name(self, entry: dict, f: dict) -> str:
        """The method's name: snake(ooName), or for the text reader and writer the portable
        name its SQL function has (``asText`` is ``as_text``, a ``...FromText`` reader is
        ``from_text``), as PyMEOS's classgen #name names them."""
        sqlfns = [s.get("sqlName") or f.get("sqlfn") or ""
                  for s in f.get("sqlSignatures") or [] if not s.get("typeSupport")]
        sqlfns = sqlfns or [f.get("sqlfn") or ""]
        if "io" in (entry.get("ooSugar") or []):
            if entry.get("role") == "output" and "asText" in sqlfns:
                return "as_text"
            written = [n for n in sqlfns if re.fullmatch(r"as[A-Z][A-Za-z0-9]*", n)]
            if entry.get("role") == "output" and len(written) == 1:
                return "as_" + written[0][2:].lower()
            if entry.get("role") == "constructor" and any(n.endswith("FromText") for n in sqlfns):
                return "from_text"
        return snake(entry["ooName"])

    @staticmethod
    def param_name(name: str) -> str:
        n = snake(name) if name else "arg"
        return "value" if n == "self" else n

    # -- emission --------------------------------------------------------------

    def body(self, meth: Method, receiver: str = "self") -> str:
        """The body of a method: the prelude, the call through meos_call!, the answer. A
        constructor reading a text or bytes answers a ParseError where MEOS refuses them."""
        args = ", ".join(a.replace("self.", f"{receiver}.") for a in meth.args)
        call = f"meos_sys::{meth.function['name']}({args})"
        if meth.text or meth.bytes:
            read = (f"crate::read_text({meth.text}, |text| unsafe {{ {call} }})" if meth.text
                    else f"crate::read_with(|| unsafe {{ {call} }})")
            # A wrap that is one call is handed to map as its path.
            if meth.wrap == "{}":
                return read
            if re.fullmatch(r"[\w:]+\(\{\}\)", meth.wrap):
                return f"{read}.map({meth.wrap[:-4]})"
            return f"{read}.map(|result| {meth.wrap.replace('{}', 'result')})"
        # The call is the answer's argument, unless the answer is itself unsafe.
        if "unsafe" in meth.wrap:
            return "\n".join(meth.prelude + [f"let result = unsafe {{ meos_call!({call}) }};",
                                             meth.wrap.replace("{}", "result")])
        # A block opening an expression statement ends it, so a call an operator follows
        # (`{} > 0`, a predicate MEOS answers as an int) is parenthesized.
        answer = f"unsafe {{ meos_call!({call}) }}"
        if re.match(r"\{\} [<>=!]", meth.wrap):
            answer = f"({answer})"
        return "\n".join(meth.prelude + [meth.wrap.replace("{}", answer)])

    @staticmethod
    def ret_of(meth: Method) -> str:
        return f"Result<{meth.ret}, ParseError>" if meth.text or meth.bytes else meth.ret

    @staticmethod
    def doc(meth: Method) -> list[str]:
        f = meth.function
        text = (f.get("doc") or meth.name).strip().rstrip(".").replace("\n", " ")
        lines = [f"/// {text}."]
        if meth.entry.get("readableOf"):
            lines += ["///", f"/// The readable name of `{snake(meth.entry['readableOf'])}`."]
        lines.append(f'#[doc(alias = "{f["name"]}")]')
        return lines

    def emit_class(self, leaf: str) -> tuple[str, dict[str, list[tuple[str, Method]]]]:
        """The module of a concrete class, and its operations of several operand types,
        each name with the (operand type, method) pairs #emit_ops writes."""
        family = (self.m.nodes.get(leaf) or {}).get("parent")
        ctype = self.m.ctype(leaf)
        temporal = self.m.family_of(leaf) is not None
        methods: dict[str, list[Method]] = defaultdict(list)
        std: dict[str, Method] = {}
        for entry in self.m.members(family, leaf):
            meth = self.method(leaf, entry)
            if meth is None:
                continue
            if meth.name in STD_TRAIT and meth.receiver:
                std.setdefault(meth.name, meth)
                done = ("the crate implements" if temporal else "generated as")
                self.ledger.append((f"{leaf}.{meth.name} {entry['function']}",
                                    f"{done} {STD_TRAIT[meth.name]}"))
                continue
            methods[meth.name].append(meth)

        inherent: list[str] = []
        overloads: dict[str, list[tuple[str, Method]]] = {}
        spatial = self.m.spatial(leaf)
        sub = self.m.subtype(leaf)
        receiver = "self.inner().cast()" if sub else "self.inner()"
        for name in sorted(methods):
            # A name a trait of the crate gives a type of the class stays the trait's, so a
            # call resolves as it did; a name the family gives a subtype's struct is the family's.
            traits = sorted({self.holds[t][name] for t in self.m.receivers(leaf) if name in self.holds[t]})
            taken = any(name in self.given[t] for t in self.m.receivers(leaf))
            if traits or taken:
                fate = (f"the crate's trait {', '.join(traits)} holds the name" if traits
                        else "the family's member of the name answers it")
                for meth in methods[name]:
                    self.ledger.append((f"{leaf}.{name} {meth.function['name']}", fate))
                continue
            for t in self.m.receivers(leaf):
                self.given[t].add(name)
            # One method per Rust signature: a member whose signature another of its name
            # already has (the reflected `overleft` of a float and a span) is left out.
            seen: dict[tuple, Method] = {}
            for meth in methods[name]:
                key = (meth.receiver, tuple(t for _n, t in meth.params))
                if key in seen:
                    self.defer(leaf, meth.entry, f"takes the arguments of {seen[key].function['name']}")
                    continue
                seen[key] = meth
            group = list(seen.values())
            if len(group) == 1:
                inherent.append(self.emit_method(group[0]))
                self.ledger.append((f"{leaf}.{name} {group[0].function['name']}", "generated"))
                continue
            # A static form of an operation (`minus` of a float and a span, which the model
            # gives no receiver) cannot stand beside its instance forms under one name.
            for meth in [m for m in group if not m.receiver]:
                self.defer(leaf, meth.entry, "a static form beside the instance forms of its name")
            group = [m for m in group if m.receiver]
            if not group:
                continue
            if len(group) == 1:
                inherent.append(self.emit_method(group[0]))
                self.ledger.append((f"{leaf}.{name} {group[0].function['name']}", "generated"))
                continue
            if not all(m.operand for m in group):
                for meth in group:
                    self.defer(leaf, meth.entry, "one name over signatures that are not one operand each")
                continue
            overloads[name] = [(m.operand[1], m) for m in group]
            for meth in group:
                self.ledger.append((f"{leaf}.{name} {meth.function['name']}", "generated"))
            docs = sorted({(m.function.get("doc") or "").strip().rstrip(".") for m in group})
            inherent.append("\n".join(
                [f"/// {d}." for d in docs if d][:1]
                + ["///", f"/// Over each operand type `ops::{pascal(name)}` is implemented for."]
                + [f'#[doc(alias = "{m.function["name"]}")]' for m in group]
                + [f"pub fn {name}<O: ops::{pascal(name)}<{self.m.rust(leaf)}>>(&self, other: O) -> O::Output {{",
                   "// SAFETY: the pointer is the receiver's own value, alive for the call.",
                   f"unsafe {{ O::{name.rstrip('_')}_of({receiver}, other) }}",
                   "}"]))

        if not spatial:
            inherent = [(GEOS + "\n" + t) if self.gated(t) else t for t in inherent]
        if temporal:
            # The crate defines the family's types (TFloat and its subtype structs) and their
            # standard traits; the layer gives each the members, written once in a macro.
            macro = f"{leaf.lower()}_members"
            lines = [f"/// The members the catalog gives {leaf}, as methods of each Rust type `$t` of the class.",
                     f"macro_rules! {macro} {{", "($t:ty) => {", "impl $t {"]
            lines += [x for text in inherent for x in ("", text)]
            lines += ["}", "};", "}", ""]
            lines += [f"{macro}!({t});" for t in self.m.receivers(leaf)]
            return "\n".join(lines), overloads
        lines = [
            f"/// A {leaf} of MEOS: the `{ctype}` it owns, released when dropped.",
            f"pub struct {leaf} {{",
            f"inner: ptr::NonNull<meos_sys::{ctype}>,",
            "}",
            "",
            "// SAFETY: one block MEOS allocated, with no reference to the thread that made it.",
            f"unsafe impl Send for {leaf} {{}}",
            "",
            f"impl Drop for {leaf} {{",
            "fn drop(&mut self) {",
            f"unsafe {{ meos_sys::{self.m.release_of(leaf)}(self.inner.as_ptr().cast::<c_void>()) }}",
            "}",
            "}",
            "",
            f"impl {leaf} {{",
            f"/// The `{ctype}` the value owns.",
            f"pub fn inner(&self) -> *const meos_sys::{ctype} {{",
            "self.inner.as_ptr()",
            "}",
            "",
            f"/// The value owning `inner`, a `{ctype}` MEOS allocated.",
            "///",
            "/// # Panics",
            "/// On a null pointer.",
            f"pub fn from_inner(inner: *mut meos_sys::{ctype}) -> Self {{",
            "Self { inner: ptr::NonNull::new(inner).expect(\"Null pointers not allowed\") }",
            "}",
            "",
            f"/// The value owning `inner`, or `None` where MEOS answers no {ctype}.",
            f"pub fn from_nullable(inner: *mut meos_sys::{ctype}) -> Option<Self> {{",
            "ptr::NonNull::new(inner).map(|inner| Self { inner })",
            "}",
        ]
        for text in inherent:
            lines += ["", text]
        lines.append("}")
        lines += self.std_impls(leaf, std)
        lines += self.text_impls(leaf)
        return "\n".join(lines), overloads

    def output_function(self, leaf: str) -> str | None:
        """The output function of the class's SQL type (`typeSupport: output`), taking the
        value, the number of decimal digits and the size it writes."""
        ctype = self.m.ctype(leaf)
        for f in self.m.functions.values():
            if f["name"] not in self.m.bound:
                continue
            if not any(sg.get("typeSupport") == "output" and sg.get("args") == [leaf.lower()]
                       for sg in f.get("sqlSignatures") or []):
                continue
            if [clean(p["canonical"]) for p in f.get("params") or []] == [f"{ctype} *", "int", "size_t *"]:
                return f["name"]
        return None

    def text_impls(self, leaf: str) -> list[str]:
        """Display writes the value as its SQL type's output function writes it, which
        `from_text` reads, with the decimal digits of the format's precision or MEOS's
        default; Debug writes the same text."""
        out = self.output_function(leaf)
        if out is None:
            return []
        return [
            "", f"impl std::fmt::Display for {leaf} {{",
            "fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {",
            f"crate::utils::write_meos_text(f, |digits, size| unsafe {{ meos_sys::{out}(self.inner(), digits, size) }})",
            "}", "}",
            "", f"impl std::fmt::Debug for {leaf} {{",
            "fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {",
            "std::fmt::Display::fmt(self, f)",
            "}", "}",
        ]

    def block_reader(self, leaf: str) -> str:
        """The reader of a block of values of the class MEOS answers (`spanset_spans`),
        emitted for a class some member answers such a block of."""
        ctype, copy = self.m.ctype(leaf), self.copy_function(leaf)
        if copy is None:
            raise SystemExit(f"{leaf} answers a block of values and states no copy member")
        return "\n".join([
            "",
            f"impl {leaf} {{",
            f"/// The values of a block of `count` {ctype}s MEOS allocated, each copied out and the block released.",
            f"pub(crate) fn from_block(block: *mut meos_sys::{ctype}, count: i32) -> Vec<Self> {{",
            "let values = (0..usize::try_from(count).unwrap_or(0))",
            f".map(|i| Self::from_inner(unsafe {{ meos_call!(meos_sys::{copy}(block.add(i))) }}))",
            ".collect();",
            f"unsafe {{ meos_sys::{self.m.release_of_any()}(block.cast::<c_void>()) }};",
            "values",
            "}",
            "}",
        ])

    def copy_function(self, leaf: str) -> str | None:
        """The function copying a value of the class: the `copy` member of its abstract class,
        or of the class itself where the family states none (TBox, STBox)."""
        for cls in (self.m.nodes[leaf]["parent"], leaf):
            for e in (self.m.classes.get(cls) or {}).get("methods") or []:
                if e["ooName"] == "copy":
                    return e["function"]
        return None

    def emit_method(self, meth: Method) -> str:
        params = (["&self"] if meth.receiver else []) + [f"{n}: {t}" for n, t in meth.params]
        # A method takes the parameters of its C function, however many they are.
        many = ["#[allow(clippy::too_many_arguments)]"] if len(params) > 7 else []
        return "\n".join(self.doc(meth) + many + [
            f"pub fn {meth.name}({', '.join(params)}) -> {self.ret_of(meth)} {{",
            self.body(meth),
            "}",
        ])

    def std_impls(self, leaf: str, std: dict[str, Method]) -> list[str]:
        """Clone from the copy member, PartialEq and Eq from eq, PartialOrd and Ord from
        cmp, Hash from hash, each where the class has the member."""
        for name in ("copy", "eq", "cmp", "hash"):
            m = std.get(name)
            if m and [t for _n, t in m.params] not in ([], [f"&{leaf}"]):
                raise SystemExit(f"{leaf}.{name} takes {m.params}, which {STD_TRAIT[name]} does not")

        def call(name: str, answer: str) -> str:
            m = std[name]
            args = ", ".join(a if a == "self.inner()" else "other.inner()" for a in m.args)
            return answer.replace("{}", f"unsafe {{ meos_call!(meos_sys::{m.function['name']}({args})) }}")

        out = []
        if "copy" in std:
            out += ["", f"impl Clone for {leaf} {{",
                    "fn clone(&self) -> Self {", call("copy", "Self::from_inner({})"), "}", "}"]
        if "eq" in std:
            out += ["", f"impl PartialEq for {leaf} {{",
                    "fn eq(&self, other: &Self) -> bool {", call("eq", "{}"), "}", "}",
                    "", f"impl Eq for {leaf} {{}}"]
        if "cmp" in std:
            out += ["", f"impl PartialOrd for {leaf} {{",
                    "fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {",
                    "Some(Ord::cmp(self, other))", "}", "}",
                    "", f"impl Ord for {leaf} {{",
                    "fn cmp(&self, other: &Self) -> std::cmp::Ordering {",
                    call("cmp", "{}.cmp(&0)"), "}", "}"]
        if "hash" in std:
            out += ["", f"impl Hash for {leaf} {{",
                    "fn hash<H: Hasher>(&self, state: &mut H) {",
                    call("hash", "state.write_u32({});"), "}", "}"]
        return out

    def emit_ops(self, overloads: dict[str, dict[str, list[tuple[str, Method]]]]) -> str:
        """The trait of each operation of several operand types, implemented for each
        operand type of each class: a scalar operand by value and by reference, a value of
        a class by reference."""
        names: dict[str, list[tuple[str, str, Method]]] = defaultdict(list)
        for leaf, ops in overloads.items():
            for name, pairs in ops.items():
                for operand, meth in pairs:
                    names[name].append((leaf, operand, meth))
        classes = sorted({leaf for ops in names.values() for leaf, _o, _m in ops})
        lines = ["", "/// A class whose members take an operand of several types: `Ptr` is the MEOS",
                 "/// pointer each of its types answers with `inner()`, the receiver of the operation.",
                 "pub trait Class {", "/// The receiver's pointer.", "type Ptr;", "}"]
        for leaf in classes:
            rust = self.m.rust(leaf)
            lines += [""] + ([GEOS] if self.gated(rust) else []) + [
                f"impl Class for {rust} {{", f"type Ptr = *const meos_sys::{self.m.ctype(leaf)};", "}"]
        for name in sorted(names):
            trait, fn = pascal(name), f"{name.rstrip('_')}_of"
            lines += [
                "",
                f"/// The operand types `{name}` takes, each with its own answer.",
                f"pub trait {trait}<R: Class> {{",
                "/// The answer of the operation for this operand type.",
                "type Output;",
                f"/// `{name}` of the value `receiver` points to and `other`.",
                "///",
                "/// # Safety",
                "/// `receiver` points to a live value of the class `R`.",
                f"unsafe fn {fn}(receiver: R::Ptr, other: Self) -> Self::Output;",
                "}",
            ]
            for leaf, operand, meth in names[name]:
                body = self.body(meth, receiver="receiver")
                pname = meth.operand[0]
                family = re.fullmatch(rf"&impl {re.escape(TEMPORAL_TRAIT)}<Enum = (\w+)>", operand)
                if family:
                    # A temporal operand of a family: its enum and each of its subtype structs.
                    kinds = [(f"&'_ {t}", f"let {pname} = other;") for t in self.m.receivers(family.group(1))]
                elif operand.startswith("&"):
                    kinds = [(f"&'_ {operand[1:]}", f"let {pname} = other;")]
                else:
                    kinds = [(operand, f"let {pname} = other;"),
                             (f"&'_ {operand}", f"let {pname} = *other;")]
                body = body.replace("receiver.inner()", "receiver")
                for rust, bind in kinds:
                    gate = [GEOS] if self.gated(f"{self.m.rust(leaf)} {rust} {body} {self.ret_of(meth)}") else []
                    lines += [
                        "",
                        *gate,
                        f"impl {trait}<{self.m.rust(leaf)}> for {rust} {{",
                        f"type Output = {self.ret_of(meth)};",
                        f"unsafe fn {fn}(receiver: *const meos_sys::{self.m.ctype(leaf)}, other: Self) -> Self::Output {{",
                        bind,
                        body,
                        "}",
                        "}",
                    ]
        return "\n".join(lines)

    # -- files -----------------------------------------------------------------

    def imports(self, text: str, own: str | None = None) -> list[str]:
        """The use lines of a module: each name the text uses, and no other; a name only the
        items of the geos feature use is imported with that feature."""
        # The text without the items of the geos feature (each emitted as the attribute, then
        # the item, then a blank line or the end of the text).
        plain = re.sub(re.escape(GEOS) + r"\n.*?(?=\n\n|\Z)", "", text, flags=re.S)
        everywhere = self.used(plain, own)
        gated = [u for u in self.used(text, own) if u not in everywhere]
        return self.use_lines(everywhere) + self.use_lines(gated, GEOS)

    def used(self, text: str, own: str | None) -> list[tuple[str, str]]:
        """The (path, name) pairs a text uses."""
        def uses(name: str) -> bool:
            # A name written as a path of its own (`std::ptr::null_mut`) needs no use line.
            return re.search(rf"(?<!::)\b{name}\b", text) is not None
        out = []
        paths = {"ptr": "ptr", "c_void": "ffi::c_void", "Hash": "hash::Hash", "Hasher": "hash::Hasher"}
        out += [("std", paths[n]) for n in ("ptr", "c_void", "Hash", "Hasher") if uses(n)]
        out += [("chrono", n) for n in ("DateTime", "NaiveDate", "TimeDelta", "Utc") if uses(n)]
        local = [leaf for _f, leaf in self.m.leaves() if leaf != own and uses(leaf)]
        if own is not None and re.search(r"\bops::", text):
            local.append("ops")
        out += [("super", n) for n in sorted(local)]
        # The temporal types the crate defines, and its Temporal trait, whose inner() a
        # generated member calls on them.
        crate = sorted({t for f in self.m.temporal() for t in self.m.receivers(f) if uses(t)})
        out += [("crate", n) for n in crate]
        # A temporal receiver's pointer, and a temporal operand's in the operations module.
        if crate and ("self.inner()" in text or (own is None and ".inner()" in text)):
            out.append(("crate", "Temporal as _"))
        if uses("ParseError"):
            out.append(("crate", "ParseError"))
        return out

    @staticmethod
    def use_lines(names: list[tuple[str, str]], attribute: str | None = None) -> list[str]:
        """One use line per path, each preceded by the attribute if one is given."""
        out = []
        for path in dict.fromkeys(p for p, _n in names):
            group = [n for p, n in names if p == path]
            body = group[0] if len(group) == 1 else "{" + ", ".join(group) + "}"
            out += ([attribute] if attribute else []) + [f"use {path}::{body};"]
        return out

    def run(self) -> None:
        if OUT.exists():
            shutil.rmtree(OUT)
        OUT.mkdir(parents=True)
        overloads: dict[str, dict[str, list[tuple[str, Method]]]] = {}
        texts: dict[str, str] = {}
        temporal = self.m.temporal()
        for leaf in [lf for _f, lf in self.m.leaves()] + temporal + [c for f in temporal for c in self.m.concrete(f)]:
            texts[leaf], overloads[leaf] = self.emit_class(leaf)
        ops_text = self.emit_ops(overloads)
        everything = "\n".join(list(texts.values()) + [ops_text])
        modules = []
        for leaf, text in texts.items():
            if f"{leaf}::from_block(" in everything:
                text += self.block_reader(leaf)
            module = leaf.lower()
            modules.append((module, leaf))
            write_rust(OUT / f"{module}.rs", "\n".join(
                ["//! The class of its name; see the module of the generated layer.",
                 "// The documentation of each member is the catalog's prose.",
                 "#![allow(clippy::doc_markdown)]", ""]
                + self.imports(text, own=leaf) + ["", text]))
        write_rust(OUT / "ops.rs", "\n".join(
            ["//! The operations of several operand types: `span.adjacent(1.5)` and",
             "//! `span.adjacent(&other)` are one method, bound by the trait of its operation.",
             "// The documentation of each member is the catalog's prose.",
             "#![allow(clippy::doc_markdown)]", ""]
            + self.imports(ops_text) + [ops_text]))
        write_rust(OUT / "mod.rs", "\n".join(
            ["//! The classes of the object layer, generated from the MEOS-API catalog by",
             "//! tools/objectgen.py; regenerate rather than edit.", "",
             "pub mod ops;"]
            + [(GEOS + "\n" if self.m.spatial(leaf) else "") + f"mod {module};"
               for module, leaf in modules] + [""]
            + [f"pub use {module}::{leaf};" for module, leaf in modules if self.m.family_of(leaf) is None]))
        rows = sorted(set(self.ledger))
        # The ledger opens with the licence banner in the hash form, as MobilityNebula's
        # tools/codegen/coverage-ledger.txt does.
        banner = "".join(f"# {line}\n" if line else "#\n" for line in LICENSE.read_text(encoding="utf-8").splitlines())
        LEDGER.write_text(
            banner + "\n"
            "# The members of the classes tools/objectgen.py generates, each with its fate:\n"
            "# `generated`, or the reason no rule of the generator reads it.\n"
            "# Generated by tools/objectgen.py from the MEOS-API catalog; regenerate rather than edit.\n"
            + "".join(f"{key}\t{fate}\n" for key, fate in rows), encoding="utf-8")
        made = sum(1 for _k, fate in rows if fate.startswith("generated"))
        print(f"objectgen: {len(modules)} classes, {made} members generated, {len(rows) - made} left out "
              f"(tools/objectgen-ledger.txt)")


def write_rust(path: Path, text: str) -> None:
    """Write a module under the licence banner, laid out by rustfmt, so the committed file is
    the generator's output."""
    formatted = subprocess.run(["rustfmt", "--edition", "2021", "--emit", "stdout"],
                               input=text, capture_output=True, text=True)
    if formatted.returncode != 0:
        path.write_text(c_banner() + "\n" + text + "\n", encoding="utf-8")
        raise SystemExit(f"rustfmt refuses {path}:\n{formatted.stderr}")
    path.write_text(c_banner() + "\n" + formatted.stdout, encoding="utf-8")


def bound_functions() -> set[str]:
    """The MEOS functions meos-sys binds: the `function` lines of sys/allowlist.txt."""
    out = set()
    for line in ALLOWLIST.read_text(encoding="utf-8").splitlines():
        kind, _, name = line.partition(" ")
        if kind == "function":
            out.add(name.strip())
    return out


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("catalog", help="the meos-idl.json catalog")
    args = parser.parse_args()
    idl = json.loads(Path(args.catalog).read_text(encoding="utf-8"))
    Generator(Model(idl, bound_functions())).run()
    return 0


if __name__ == "__main__":
    sys.exit(main())
