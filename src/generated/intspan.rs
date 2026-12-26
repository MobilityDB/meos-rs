/*****************************************************************************
 *
 * This MobilityDB code is provided under The PostgreSQL License.
 * Copyright (c) 2020-2026, Université libre de Bruxelles and MobilityDB
 * contributors
 *
 * Permission to use, copy, modify, and distribute this software and its
 * documentation for any purpose, without fee, and without a written
 * agreement is hereby granted, provided that the above copyright notice and
 * this paragraph and the following two paragraphs appear in all copies.
 *
 * IN NO EVENT SHALL UNIVERSITE LIBRE DE BRUXELLES BE LIABLE TO ANY PARTY FOR
 * DIRECT, INDIRECT, SPECIAL, INCIDENTAL, OR CONSEQUENTIAL DAMAGES, INCLUDING
 * LOST PROFITS, ARISING OUT OF THE USE OF THIS SOFTWARE AND ITS DOCUMENTATION,
 * EVEN IF UNIVERSITE LIBRE DE BRUXELLES HAS BEEN ADVISED OF THE POSSIBILITY
 * OF SUCH DAMAGE.
 *
 * UNIVERSITE LIBRE DE BRUXELLES SPECIFICALLY DISCLAIMS ANY WARRANTIES,
 * INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY
 * AND FITNESS FOR A PARTICULAR PURPOSE. THE SOFTWARE PROVIDED HEREUNDER IS ON
 * AN "AS IS" BASIS, AND UNIVERSITE LIBRE DE BRUXELLES HAS NO OBLIGATIONS TO
 * PROVIDE MAINTENANCE, SUPPORT, UPDATES, ENHANCEMENTS, OR MODIFICATIONS.
 *
 *****************************************************************************/

//! The class of its name; see the module of the generated layer.
// The documentation of each member is the catalog's prose.
#![allow(clippy::doc_markdown)]

use super::{ops, FloatSpan, IntSpanSet, TBox};
use crate::ParseError;
use std::{ffi::c_void, hash::Hash, hash::Hasher, ptr};

/// A IntSpan of MEOS: the `Span` it owns, released when dropped.
pub struct IntSpan {
    inner: ptr::NonNull<meos_sys::Span>,
}

// SAFETY: one block MEOS allocated, with no reference to the thread that made it.
unsafe impl Send for IntSpan {}

impl Drop for IntSpan {
    fn drop(&mut self) {
        unsafe { meos_sys::meos_free(self.inner.as_ptr().cast::<c_void>()) }
    }
}

impl IntSpan {
    /// The `Span` the value owns.
    pub fn inner(&self) -> *const meos_sys::Span {
        self.inner.as_ptr()
    }

    /// The value owning `inner`, a `Span` MEOS allocated.
    ///
    /// # Panics
    /// On a null pointer.
    pub fn from_inner(inner: *mut meos_sys::Span) -> Self {
        Self {
            inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        }
    }

    /// The value owning `inner`, or `None` where MEOS answers no Span.
    pub fn from_nullable(inner: *mut meos_sys::Span) -> Option<Self> {
        ptr::NonNull::new(inner).map(|inner| Self { inner })
    }

    methods! {

    /// Return the Well-Known Binary (WKB) representation of a span.
    #[doc(alias = "span_as_wkb")]
    fn as_binary(&self, variant: impl Into<u8>) -> Vec<u8> = span_as_wkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

    /// Return the ASCII hex-encoded Well-Known Binary (HexWKB) representation of a span.
    #[doc(alias = "span_as_hexwkb")]
    fn as_hexwkb(&self, variant: impl Into<u8>) -> String = span_as_hexwkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

    /// Return the Well-Known Text (WKT) representation of a span, the output of every span type, as #span_as_wkb writes its Well-Known Binary.
    #[doc(alias = "span_out")]
    fn as_text(&self) -> String = span_out(self.inner(), 15, &raw mut size_out) [sized size_out];

    /// Return the bins of an integer span.
    #[doc(alias = "intspan_bins")]
    fn bins(&self, vsize: impl Into<i32>, vorigin: impl Into<i32>, border_inc: impl Into<bool>) -> Vec<IntSpan> = intspan_bins(self.inner(), Into::<i32>::into(vsize), Into::<i32>::into(vorigin), Into::<bool>::into(border_inc), &raw mut count) [block count];

    /// Return an integer span with its bounds expanded/decreased by a value.
    #[doc(alias = "intspan_expand")]
    fn expand(&self, value: impl Into<i32>) -> Option<IntSpan> = intspan_expand(self.inner(), Into::<i32>::into(value));

    /// Return a span from its Well-Known Binary (WKB) representation.
    #[doc(alias = "span_from_wkb")]
    fn from_binary(wkb: &[u8]) -> Result<IntSpan, ParseError> = span_from_wkb(wkb, wkb.len()) [read];

    /// Return a span from its ASCII hex-encoded Well-Known Binary (WKB) representation.
    #[doc(alias = "span_from_hexwkb")]
    fn from_hexwkb(hexwkb: &str) -> Result<IntSpan, ParseError> = span_from_hexwkb(hexwkb) [read hexwkb];

    /// Convert an integer into a span.
    #[doc(alias = "int_to_span")]
    fn from_int(i: impl Into<i32>) -> IntSpan = int_to_span(Into::<i32>::into(i));

    /// Return an integer span from its Well-Known Text (WKT) representation.
    #[doc(alias = "intspan_in")]
    fn from_text(str: &str) -> Result<IntSpan, ParseError> = intspan_in(str) [read str];

    /// Return the bin that contains an integer.
    #[doc(alias = "intspan_get_bin")]
    fn get_bin(value: impl Into<i32>, vsize: impl Into<i32>, vorigin: impl Into<i32>) -> IntSpan = intspan_get_bin(Into::<i32>::into(value), Into::<i32>::into(vsize), Into::<i32>::into(vorigin));

    /// Return the 64-bit hash of a span using a seed.
    #[doc(alias = "span_hash_extended")]
    fn hash_extended(&self, seed: impl Into<u64>) -> u64 = span_hash_extended(self.inner(), Into::<u64>::into(seed));

    /// Return the lower bound of an integer span.
    #[doc(alias = "intspan_lower")]
    fn lower(&self) -> i32 = intspan_lower(self.inner());

    /// Return true if the lower bound of a span is inclusive.
    #[doc(alias = "span_lower_inc")]
    fn lower_inc(&self) -> bool = span_lower_inc(self.inner());

    /// Return an integer span from the bounds.
    #[doc(alias = "intspan_make")]
    fn make(lower: impl Into<i32>, upper: impl Into<i32>, lower_inc: impl Into<bool>, upper_inc: impl Into<bool>) -> IntSpan = intspan_make(Into::<i32>::into(lower), Into::<i32>::into(upper), Into::<bool>::into(lower_inc), Into::<bool>::into(upper_inc));

    /// Return the nearest approach distance between an integer span and a temporal box, the distance of the box of the span to the box.
    #[doc(alias = "nad_intspan_tbox")]
    fn nad(&self, bbox: &TBox) -> i32 = nad_intspan_tbox(self.inner(), bbox.inner());

    /// Return an integer span scaled to a width.
    #[doc(alias = "intspan_scale")]
    fn scale(&self, width: impl Into<i32>) -> IntSpan = intspan_scale(self.inner(), Into::<i32>::into(width));

    /// Return an integer span shifted by a value.
    #[doc(alias = "intspan_shift")]
    fn shift(&self, shift: impl Into<i32>) -> IntSpan = intspan_shift(self.inner(), Into::<i32>::into(shift));

    /// Return an integer span shifted by a value and scaled to a width.
    #[doc(alias = "intspan_shift_scale")]
    fn shift_scale(&self, shift: impl Into<i32>, width: impl Into<i32>) -> IntSpan = intspan_shift_scale(self.inner(), Into::<i32>::into(shift), Into::<i32>::into(width));

    /// Return the sort key of a span, the bytes whose unsigned byte order is the order of #span_cmp and whose byte equality is #span_eq.
    #[doc(alias = "span_sortkey")]
    fn sortkey(&self) -> Vec<u8> = span_sortkey(self.inner(), &raw mut size_out) [sized size_out];

    /// Convert an integer span into a float span.
    #[doc(alias = "intspan_to_floatspan")]
    fn to_floatspan(&self) -> FloatSpan = intspan_to_floatspan(self.inner());

    /// Convert a span into a span set.
    #[doc(alias = "span_to_spanset")]
    fn to_spanset(&self) -> IntSpanSet = span_to_spanset(self.inner());

    /// Convert a number span into a temporal box.
    #[doc(alias = "span_to_tbox")]
    fn to_tbox(&self) -> TBox = span_to_tbox(self.inner());

    /// Return the upper bound of an integer span.
    #[doc(alias = "intspan_upper")]
    fn upper(&self) -> i32 = intspan_upper(self.inner());

    /// Return true if the upper bound of a span is inclusive.
    #[doc(alias = "span_upper_inc")]
    fn upper_inc(&self) -> bool = span_upper_inc(self.inner());

    /// Return the width of an integer span.
    #[doc(alias = "intspan_width")]
    fn width(&self) -> i32 = intspan_width(self.inner());
    }

    /// Return true if a span and a span set are adjacent.
    ///
    /// Over each operand type `ops::Adjacent` is implemented for.
    #[doc(alias = "adjacent_span_int")]
    #[doc(alias = "adjacent_span_span")]
    #[doc(alias = "adjacent_span_spanset")]
    pub fn adjacent<O: ops::Adjacent<IntSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::adjacent_of(self.inner(), other) }
    }

    /// Return true if a span is contained in a span set.
    ///
    /// Over each operand type `ops::Contained` is implemented for.
    #[doc(alias = "contained_span_span")]
    #[doc(alias = "contained_span_spanset")]
    pub fn contained<O: ops::Contained<IntSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::contained_of(self.inner(), other) }
    }

    /// Return true if a span contains a span set.
    ///
    /// Over each operand type `ops::Contains` is implemented for.
    #[doc(alias = "contains_span_int")]
    #[doc(alias = "contains_span_span")]
    #[doc(alias = "contains_span_spanset")]
    pub fn contains<O: ops::Contains<IntSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::contains_of(self.inner(), other) }
    }

    /// Return the distance between a span and an integer as a double.
    ///
    /// Over each operand type `ops::Distance` is implemented for.
    #[doc(alias = "distance_intspan_intspan")]
    #[doc(alias = "distance_span_int")]
    pub fn distance<O: ops::Distance<IntSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::distance_of(self.inner(), other) }
    }

    /// Return the intersection of a span and a set.
    ///
    /// Over each operand type `ops::Intersection` is implemented for.
    #[doc(alias = "intersection_span_int")]
    #[doc(alias = "intersection_span_set")]
    #[doc(alias = "intersection_span_span")]
    #[doc(alias = "intersection_span_spanset")]
    pub fn intersection<O: ops::Intersection<IntSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::intersection_of(self.inner(), other) }
    }

    /// Return true if a span is before a span set.
    ///
    /// Over each operand type `ops::Left` is implemented for.
    #[doc(alias = "left_span_int")]
    #[doc(alias = "left_span_span")]
    #[doc(alias = "left_span_spanset")]
    pub fn left<O: ops::Left<IntSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::left_of(self.inner(), other) }
    }

    /// Return the difference of a span and a set.
    ///
    /// Over each operand type `ops::Minus` is implemented for.
    #[doc(alias = "minus_span_int")]
    #[doc(alias = "minus_span_set")]
    #[doc(alias = "minus_span_span")]
    #[doc(alias = "minus_span_spanset")]
    pub fn minus<O: ops::Minus<IntSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::minus_of(self.inner(), other) }
    }

    /// Return true if a span and a span set overlap.
    ///
    /// Over each operand type `ops::Overlaps` is implemented for.
    #[doc(alias = "overlaps_span_span")]
    #[doc(alias = "overlaps_span_spanset")]
    pub fn overlaps<O: ops::Overlaps<IntSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overlaps_of(self.inner(), other) }
    }

    /// Return true if a span does not extend to the right of a span set.
    ///
    /// Over each operand type `ops::Overleft` is implemented for.
    #[doc(alias = "overleft_span_int")]
    #[doc(alias = "overleft_span_span")]
    #[doc(alias = "overleft_span_spanset")]
    pub fn overleft<O: ops::Overleft<IntSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overleft_of(self.inner(), other) }
    }

    /// Return true if a span does not extend to the left of a span set.
    ///
    /// Over each operand type `ops::Overright` is implemented for.
    #[doc(alias = "overright_span_int")]
    #[doc(alias = "overright_span_span")]
    #[doc(alias = "overright_span_spanset")]
    pub fn overright<O: ops::Overright<IntSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overright_of(self.inner(), other) }
    }

    /// Return true if a span is to the right of a span set.
    ///
    /// Over each operand type `ops::Right` is implemented for.
    #[doc(alias = "right_span_int")]
    #[doc(alias = "right_span_span")]
    #[doc(alias = "right_span_spanset")]
    pub fn right<O: ops::Right<IntSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::right_of(self.inner(), other) }
    }

    /// Return the union of a span and a set.
    ///
    /// Over each operand type `ops::Union` is implemented for.
    #[doc(alias = "union_span_int")]
    #[doc(alias = "union_span_set")]
    #[doc(alias = "union_span_span")]
    #[doc(alias = "union_span_spanset")]
    pub fn union<O: ops::Union<IntSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::union_of(self.inner(), other) }
    }
}

impl crate::call::FromPtr for IntSpan {
    type C = meos_sys::Span;
    fn from_ptr(ptr: *mut meos_sys::Span) -> Self {
        Self::from_inner(ptr)
    }
}

impl Clone for IntSpan {
    fn clone(&self) -> Self {
        Self::from_inner(unsafe { meos_call!(meos_sys::span_copy(self.inner())) })
    }
}

impl PartialEq for IntSpan {
    fn eq(&self, other: &Self) -> bool {
        unsafe { meos_call!(meos_sys::span_eq(self.inner(), other.inner())) }
    }
}

impl Eq for IntSpan {}

impl PartialOrd for IntSpan {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(Ord::cmp(self, other))
    }
}

impl Ord for IntSpan {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe { meos_call!(meos_sys::span_cmp(self.inner(), other.inner())) }.cmp(&0)
    }
}

impl Hash for IntSpan {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u32(unsafe { meos_call!(meos_sys::span_hash(self.inner())) });
    }
}

impl std::fmt::Display for IntSpan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        crate::utils::write_meos_text(f, |digits, size| unsafe {
            meos_sys::span_out(self.inner(), digits, size)
        })
    }
}

impl std::fmt::Debug for IntSpan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}
impl IntSpan {
    /// The values of a block of `count` Spans MEOS allocated, each copied out and the block released.
    pub(crate) fn from_block(block: *mut meos_sys::Span, count: i32) -> Vec<Self> {
        let values = (0..usize::try_from(count).unwrap_or(0))
            .map(|i| Self::from_inner(unsafe { meos_call!(meos_sys::span_copy(block.add(i))) }))
            .collect();
        unsafe { meos_sys::meos_free(block.cast::<c_void>()) };
        values
    }
}

impl crate::call::FromBlock for IntSpan {
    type C = meos_sys::Span;
    fn read_block(block: *mut meos_sys::Span, count: i32) -> Vec<Self> {
        Self::from_block(block, count)
    }
}
