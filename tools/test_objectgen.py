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

"""The rules of tools/objectgen.py, each over a catalog entry of its kind.

Each test gives the generator's own #Model and #Generator one member of a class of a
small catalog, written in the catalog's own fields, and states the line of `methods!`
#emit_method writes for it, or the reason #method leaves it out; PyMEOS tests its class
generator the same way, calling the generator rather than restating it
(tests/test_oo_codegen_coverage.py, #GeneratedClasses). CI checks the committed layer
against the generator's output over the whole catalog; these tests state each rule alone.

    python3 -m unittest tools/test_objectgen.py
"""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True  # no tools/__pycache__ beside the committed sources
import objectgen  # noqa: E402  (the generator, found through the path set above)


def param(name, canonical):
    """A parameter of a catalog function (`functions[].params[]`)."""
    return {"name": name, "canonical": canonical}


def function(name, ret, params, sql, shape=None):
    """A catalog function (`functions[]`) its caller owns the answer of."""
    f = {"name": name, "returnType": {"canonical": ret}, "params": params,
         "sqlSignatures": sql, "ownership": "caller", "doc": f"The doc of {name}."}
    if shape:
        f["shape"] = shape
    return f


def catalog(functions):
    """A catalog of one family (Span) and its concrete class FloatSpan, as #Model reads one."""
    return {
        "functions": functions,
        "enums": [],
        "macros": [],
        "objectModel": {
            "classes": {"FloatSpan": {"cType": "Span", "methods": []}},
            # Each family of #FAMILIES, Span holding FloatSpan and the others empty.
            "companions": {"Collection": {"nodes": dict(
                {family: {"kind": "abstract", "children": []} for family in objectgen.FAMILIES},
                Span={"kind": "abstract", "children": ["FloatSpan"]},
                FloatSpan={"kind": "leaf", "parent": "Span"},
            )}},
            "lattice": {},
            "axes": {"subtype": {"values": []}},
        },
    }


def generate(f, **entry):
    """The generator over a catalog of `f`, and the method #method makes of the member
    `entry` of FloatSpan."""
    gen = objectgen.Generator(objectgen.Model(catalog([f]), {f["name"]}))
    return gen, gen.method("FloatSpan", dict({"function": f["name"]}, **entry))


SELF = param("s", "const Span *")


class Lines(unittest.TestCase):
    """The line of `methods!` each rule writes."""

    def line(self, f, **entry):
        gen, meth = generate(f, **entry)
        self.assertIsNotNone(meth, gen.ledger)
        return gen.emit_method(meth).splitlines()[-1]

    def test_scalars_pass_as_their_c_type(self):
        f = function("floatspan_shift_scale", "Span *",
                     [SELF, param("shift", "double"), param("haswidth", "bool")],
                     [{"args": ["floatspan", "float", "boolean"], "ret": "floatspan"}])
        self.assertEqual(
            self.line(f, ooName="shiftScale"),
            "fn shift_scale(&self, shift: impl Into<f64>, haswidth: impl Into<bool>) -> FloatSpan"
            " = floatspan_shift_scale(self.inner(), Into::<f64>::into(shift), Into::<bool>::into(haswidth));")

    def test_a_text_of_its_size_is_read_sized(self):
        f = function("span_as_hexwkb", "char *",
                     [SELF, param("variant", "uint8_t"), param("size_out", "size_t *")],
                     [{"args": ["floatspan", "integer"], "ret": "text"}],
                     {"outParams": ["size_out"]})
        self.assertEqual(
            self.line(f, ooName="asHexWKB"),
            "fn as_hexwkb(&self, variant: impl Into<u8>) -> String"
            " = span_as_hexwkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];")

    def test_a_reader_answers_a_parse_error(self):
        f = function("floatspan_in", "Span *", [param("str", "const char *")],
                     [{"args": ["cstring"], "ret": "floatspan"}])
        self.assertEqual(
            self.line(f, ooName="in", role="constructor"),
            "fn in_(str: &str) -> Result<FloatSpan, ParseError> = floatspan_in(str) [read str];")

    def test_the_catalog_test_of_no_answer(self):
        f = function("nad_floatspan_floatspan", "double", [SELF, param("t", "const Span *")],
                     [{"args": ["floatspan", "floatspan"], "ret": "float"}],
                     {"nullableResult": "if (result == DBL_MAX)", "noAnswerTest": "max"})
        self.assertEqual(
            self.line(f, ooName="nad"),
            "fn nad(&self, t: &FloatSpan) -> Option<f64>"
            " = nad_floatspan_floatspan(self.inner(), t.inner()) [no_answer];")

    def test_the_sentinel_of_the_pg_wrapper(self):
        f = function("distance_floatspan_floatspan", "double", [SELF, param("t", "const Span *")],
                     [{"args": ["floatspan", "floatspan"], "ret": "float"}],
                     {"nullableResult": "if (result == DBL_MAX)"})
        self.assertEqual(
            self.line(f, ooName="distance"),
            "fn distance(&self, t: &FloatSpan) -> Option<f64>"
            " = distance_floatspan_floatspan(self.inner(), t.inner()) [unless_max];")

    def test_a_value_written_to_its_out_parameter(self):
        f = function("floatspan_value_n", "bool",
                     [SELF, param("n", "int"), param("result", "double *")],
                     [{"args": ["floatspan", "integer"], "ret": "float"}],
                     {"outParams": ["result"], "nullableResult": "if (! found)"})
        self.assertEqual(
            self.line(f, ooName="valueN"),
            "fn value_n(&self, n: impl Into<i32>) -> Option<f64>"
            " = floatspan_value_n(self.inner(), Into::<i32>::into(n), &raw mut result) [found result];")

    def test_a_block_of_values_of_a_class(self):
        f = function("floatspan_bins", "Span *",
                     [SELF, param("vsize", "double"), param("count", "int *")],
                     [{"args": ["floatspan", "float"], "ret": "floatspan[]"}],
                     {"outParams": ["count"], "arrayReturn": {"element": {"canonical": "Span"}}})
        gen, meth = generate(f, ooName="bins")
        self.assertEqual(
            gen.emit_method(meth).splitlines()[-1],
            "fn bins(&self, vsize: impl Into<f64>) -> Vec<FloatSpan>"
            " = floatspan_bins(self.inner(), Into::<f64>::into(vsize), &raw mut count) [block count];")
        self.assertEqual(gen.blocks, {"FloatSpan"})


class Bound(unittest.TestCase):
    """The value of an argument an SQL signature binds, typed as its C parameter."""

    def setUp(self):
        self.gen = objectgen.Generator(objectgen.Model(catalog([]), set()))

    def test_a_number_takes_the_type_of_its_c_scalar(self):
        self.assertEqual(self.gen.bound_value("int", "15", True), "15_i32")
        self.assertEqual(self.gen.bound_value("double", "0", True), "0.0_f64")

    def test_a_null_pointer_takes_its_c_type(self):
        self.assertEqual(self.gen.bound_value("Span *", "NULL", True), "std::ptr::null::<meos_sys::Span>()")


class LeftOut(unittest.TestCase):
    """A member no rule reads goes to the ledger with the reason."""

    def test_an_argument_no_rule_reads(self):
        f = function("floatspan_odd", "bool", [SELF, param("cb", "void (*)(int)")],
                     [{"args": ["floatspan", "internal"], "ret": "boolean"}])
        gen, meth = generate(f, ooName="odd")
        self.assertIsNone(meth)
        self.assertEqual(gen.ledger, [("FloatSpan.odd floatspan_odd", "argument cb (void (*)(int)) has no rule")])


if __name__ == "__main__":
    unittest.main()
