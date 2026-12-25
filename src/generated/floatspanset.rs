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

/// A FloatSpanSet of MEOS: the `SpanSet` it owns, released when dropped.
pub struct FloatSpanSet {
    inner: ptr::NonNull<meos_sys::SpanSet>,
}

// SAFETY: one block MEOS allocated, with no reference to the thread that made it.
unsafe impl Send for FloatSpanSet {}

impl Drop for FloatSpanSet {
    fn drop(&mut self) {
        unsafe { meos_sys::meos_free(self.inner.as_ptr().cast::<c_void>()) }
    }
}

impl FloatSpanSet {
    /// The `SpanSet` the value owns.
    pub fn inner(&self) -> *const meos_sys::SpanSet {
        self.inner.as_ptr()
    }

    /// The value owning `inner`, a `SpanSet` MEOS allocated.
    ///
    /// # Panics
    /// On a null pointer.
    pub fn from_inner(inner: *mut meos_sys::SpanSet) -> Self {
        Self {
            inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        }
    }

    /// The value owning `inner`, or `None` where MEOS answers no SpanSet.
    pub fn from_nullable(inner: *mut meos_sys::SpanSet) -> Option<Self> {
        ptr::NonNull::new(inner).map(|inner| Self { inner })
    }

    /// Return true if a span set and a float are adjacent.
    ///
    /// Over each operand type `ops::Adjacent` is implemented for.
    #[doc(alias = "adjacent_spanset_float")]
    #[doc(alias = "adjacent_spanset_span")]
    #[doc(alias = "adjacent_spanset_spanset")]
    pub fn adjacent<O: ops::Adjacent<FloatSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::adjacent_of(self.inner(), other) }
    }

    /// Return the Well-Known Binary (WKB) representation of a span set.
    #[doc(alias = "spanset_as_wkb")]
    pub fn as_binary(&self, variant: impl Into<u8>) -> Vec<u8> {
        let mut size_out: usize = 0;
        let result = unsafe {
            meos_call!(meos_sys::spanset_as_wkb(
                self.inner(),
                variant.into(),
                &raw mut size_out
            ))
        };
        unsafe { crate::utils::take_meos_bytes(result, size_out) }
    }

    /// Return the ASCII hex-encoded Well-Known Binary (HexWKB) representation of a span set.
    #[doc(alias = "spanset_as_hexwkb")]
    pub fn as_hexwkb(&self, variant: impl Into<u8>) -> String {
        let mut size_out: usize = 0;
        let result = unsafe {
            meos_call!(meos_sys::spanset_as_hexwkb(
                self.inner(),
                variant.into(),
                &raw mut size_out
            ))
        };
        unsafe { crate::utils::take_meos_string(result, size_out) }
            .expect("MEOS writes its text as UTF-8")
    }

    /// Return the Well-Known Text (WKT) representation of a span set, the output of every span set type, as #spanset_as_wkb writes its Well-Known Binary.
    #[doc(alias = "spanset_out")]
    pub fn as_text(&self, maxdd: impl Into<i32>) -> String {
        let mut size_out: usize = 0;
        let result = unsafe {
            meos_call!(meos_sys::spanset_out(
                self.inner(),
                maxdd.into(),
                &raw mut size_out
            ))
        };
        unsafe { crate::utils::take_meos_string(result, size_out) }
            .expect("MEOS writes its text as UTF-8")
    }

    /// Return the bins of a float span set.
    #[doc(alias = "floatspanset_bins")]
    pub fn bins(
        &self,
        vsize: impl Into<f64>,
        vorigin: impl Into<f64>,
        border_inc: impl Into<bool>,
    ) -> Vec<FloatSpan> {
        let mut count: i32 = 0;
        FloatSpan::from_block(
            unsafe {
                meos_call!(meos_sys::floatspanset_bins(
                    self.inner(),
                    vsize.into(),
                    vorigin.into(),
                    border_inc.into(),
                    &raw mut count
                ))
            },
            count,
        )
    }

    /// Return a float span set rounded up to the nearest integer.
    #[doc(alias = "floatspanset_ceil")]
    pub fn ceil(&self) -> FloatSpanSet {
        FloatSpanSet::from_inner(unsafe { meos_call!(meos_sys::floatspanset_ceil(self.inner())) })
    }

    /// Return true if a span set is contained in a span set.
    ///
    /// Over each operand type `ops::Contained` is implemented for.
    #[doc(alias = "contained_spanset_span")]
    #[doc(alias = "contained_spanset_spanset")]
    pub fn contained<O: ops::Contained<FloatSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::contained_of(self.inner(), other) }
    }

    /// Return true if a span set contains a float.
    ///
    /// Over each operand type `ops::Contains` is implemented for.
    #[doc(alias = "contains_spanset_float")]
    #[doc(alias = "contains_spanset_span")]
    #[doc(alias = "contains_spanset_spanset")]
    pub fn contains<O: ops::Contains<FloatSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::contains_of(self.inner(), other) }
    }

    /// Return a float span set with the values converted to degrees.
    #[doc(alias = "floatspanset_degrees")]
    pub fn degrees(&self, normalize: impl Into<bool>) -> FloatSpanSet {
        FloatSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::floatspanset_degrees(
                self.inner(),
                normalize.into()
            ))
        })
    }

    /// Return the distance between a float span set and a span.
    ///
    /// Over each operand type `ops::Distance` is implemented for.
    #[doc(alias = "distance_floatspanset_floatspan")]
    #[doc(alias = "distance_floatspanset_floatspanset")]
    #[doc(alias = "distance_spanset_float")]
    pub fn distance<O: ops::Distance<FloatSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::distance_of(self.inner(), other) }
    }

    /// Return a copy of the end span of a span set.
    #[doc(alias = "spanset_end_span")]
    pub fn end_span(&self) -> FloatSpan {
        FloatSpan::from_inner(unsafe { meos_call!(meos_sys::spanset_end_span(self.inner())) })
    }

    /// Return a float span set rounded down to the nearest integer.
    #[doc(alias = "floatspanset_floor")]
    pub fn floor(&self) -> FloatSpanSet {
        FloatSpanSet::from_inner(unsafe { meos_call!(meos_sys::floatspanset_floor(self.inner())) })
    }

    /// Return a span set from its Well-Known Binary (WKB) representation.
    #[doc(alias = "spanset_from_wkb")]
    pub fn from_binary(wkb: &[u8]) -> Result<FloatSpanSet, ParseError> {
        crate::read_with(|| unsafe { meos_sys::spanset_from_wkb(wkb.as_ptr(), wkb.len()) })
            .map(FloatSpanSet::from_inner)
    }

    /// Convert a float into a span set.
    #[doc(alias = "float_to_spanset")]
    pub fn from_float(d: impl Into<f64>) -> FloatSpanSet {
        FloatSpanSet::from_inner(unsafe { meos_call!(meos_sys::float_to_spanset(d.into())) })
    }

    /// Return a span set from its ASCII hex-encoded Well-Known Binary (WKB) representation.
    #[doc(alias = "spanset_from_hexwkb")]
    pub fn from_hexwkb(hexwkb: &str) -> Result<FloatSpanSet, ParseError> {
        crate::read_text(hexwkb, |text| unsafe {
            meos_sys::spanset_from_hexwkb(text)
        })
        .map(FloatSpanSet::from_inner)
    }

    /// Return a float span from its Well-Known Text (WKT) representation.
    #[doc(alias = "floatspanset_in")]
    pub fn from_text(str: &str) -> Result<FloatSpanSet, ParseError> {
        crate::read_text(str, |text| unsafe { meos_sys::floatspanset_in(text) })
            .map(FloatSpanSet::from_inner)
    }

    /// Return the 64-bit hash value of a span set using a seed.
    #[doc(alias = "spanset_hash_extended")]
    pub fn hash_extended(&self, seed: impl Into<u64>) -> u64 {
        unsafe { meos_call!(meos_sys::spanset_hash_extended(self.inner(), seed.into())) }
    }

    /// Return the intersection of a span set and a float.
    ///
    /// Over each operand type `ops::Intersection` is implemented for.
    #[doc(alias = "intersection_spanset_float")]
    #[doc(alias = "intersection_spanset_set")]
    #[doc(alias = "intersection_spanset_span")]
    #[doc(alias = "intersection_spanset_spanset")]
    pub fn intersection<O: ops::Intersection<FloatSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::intersection_of(self.inner(), other) }
    }

    /// Return true if a span set is to the left a span.
    ///
    /// Over each operand type `ops::Left` is implemented for.
    #[doc(alias = "left_spanset_float")]
    #[doc(alias = "left_spanset_span")]
    #[doc(alias = "left_spanset_spanset")]
    pub fn left<O: ops::Left<FloatSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::left_of(self.inner(), other) }
    }

    /// Return the lower bound of a float span set.
    #[doc(alias = "floatspanset_lower")]
    pub fn lower(&self) -> f64 {
        unsafe { meos_call!(meos_sys::floatspanset_lower(self.inner())) }
    }

    /// Return true if the lower bound of a span set is inclusive.
    #[doc(alias = "spanset_lower_inc")]
    pub fn lower_inc(&self) -> bool {
        unsafe { meos_call!(meos_sys::spanset_lower_inc(self.inner())) }
    }

    /// Return the size in bytes of a span set.
    #[doc(alias = "spanset_mem_size")]
    pub fn mem_size(&self) -> i32 {
        unsafe { meos_call!(meos_sys::spanset_mem_size(self.inner())) }
    }

    /// Return an array of spans obtained by merging the boxes of the consecutive elements of a span set, each time the consecutive pair whose union adds the least size to theirs, until a box holds on average a number of them.
    #[doc(alias = "spanset_merge_each_n_spans")]
    pub fn merge_each_n_spans(&self, elems_per_span: impl Into<i32>) -> Vec<FloatSpan> {
        let mut count: i32 = 0;
        FloatSpan::from_block(
            unsafe {
                meos_call!(meos_sys::spanset_merge_each_n_spans(
                    self.inner(),
                    elems_per_span.into(),
                    &raw mut count
                ))
            },
            count,
        )
    }

    /// Return an array of N spans obtained by merging the boxes of the consecutive elements of a span set, each time the consecutive pair whose union adds the least size to theirs.
    #[doc(alias = "spanset_merge_n_spans")]
    pub fn merge_n_spans(&self, span_count: impl Into<i32>) -> Vec<FloatSpan> {
        let mut count: i32 = 0;
        FloatSpan::from_block(
            unsafe {
                meos_call!(meos_sys::spanset_merge_n_spans(
                    self.inner(),
                    span_count.into(),
                    &raw mut count
                ))
            },
            count,
        )
    }

    /// Return an array of spans obtained by merging the boxes of the consecutive elements of a span set into those a query of the width of a query span is expected to read least.
    #[doc(alias = "spanset_merge_query_spans")]
    pub fn merge_query_spans(&self, query: &FloatSpan) -> Vec<FloatSpan> {
        let mut count: i32 = 0;
        FloatSpan::from_block(
            unsafe {
                meos_call!(meos_sys::spanset_merge_query_spans(
                    self.inner(),
                    query.inner(),
                    &raw mut count
                ))
            },
            count,
        )
    }

    /// Return the difference of a span set and a float.
    ///
    /// Over each operand type `ops::Minus` is implemented for.
    #[doc(alias = "minus_spanset_float")]
    #[doc(alias = "minus_spanset_set")]
    #[doc(alias = "minus_spanset_span")]
    #[doc(alias = "minus_spanset_spanset")]
    pub fn minus<O: ops::Minus<FloatSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::minus_of(self.inner(), other) }
    }

    /// Return the number of spans of a span set.
    #[doc(alias = "spanset_num_spans")]
    pub fn num_spans(&self) -> i32 {
        unsafe { meos_call!(meos_sys::spanset_num_spans(self.inner())) }
    }

    /// Return true if a span set and a span overlap.
    ///
    /// Over each operand type `ops::Overlaps` is implemented for.
    #[doc(alias = "overlaps_spanset_span")]
    #[doc(alias = "overlaps_spanset_spanset")]
    pub fn overlaps<O: ops::Overlaps<FloatSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overlaps_of(self.inner(), other) }
    }

    /// Return true if a span set does not extend to the right of a float.
    ///
    /// Over each operand type `ops::Overleft` is implemented for.
    #[doc(alias = "overleft_spanset_float")]
    #[doc(alias = "overleft_spanset_span")]
    #[doc(alias = "overleft_spanset_spanset")]
    pub fn overleft<O: ops::Overleft<FloatSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overleft_of(self.inner(), other) }
    }

    /// Return true if a span set does not extend to the left of a float.
    ///
    /// Over each operand type `ops::Overright` is implemented for.
    #[doc(alias = "overright_spanset_float")]
    #[doc(alias = "overright_spanset_span")]
    #[doc(alias = "overright_spanset_spanset")]
    pub fn overright<O: ops::Overright<FloatSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overright_of(self.inner(), other) }
    }

    /// Return a float span set with the values converted to radians.
    #[doc(alias = "floatspanset_radians")]
    pub fn radians(&self) -> FloatSpanSet {
        FloatSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::floatspanset_radians(self.inner()))
        })
    }

    /// Return true if a span set is to the right of a float.
    ///
    /// Over each operand type `ops::Right` is implemented for.
    #[doc(alias = "right_spanset_float")]
    #[doc(alias = "right_spanset_span")]
    #[doc(alias = "right_spanset_spanset")]
    pub fn right<O: ops::Right<FloatSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::right_of(self.inner(), other) }
    }

    /// Return a float span set with the precision of the spans set to a number of decimal places.
    #[doc(alias = "floatspanset_round")]
    pub fn round(&self, maxdd: impl Into<i32>) -> FloatSpanSet {
        FloatSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::floatspanset_round(self.inner(), maxdd.into()))
        })
    }

    /// Return a float span set scaled to a width.
    #[doc(alias = "floatspanset_scale")]
    pub fn scale(&self, width: impl Into<f64>) -> FloatSpanSet {
        FloatSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::floatspanset_scale(self.inner(), width.into()))
        })
    }

    /// Return a float span set shifted by a value.
    #[doc(alias = "floatspanset_shift")]
    pub fn shift(&self, shift: impl Into<f64>) -> FloatSpanSet {
        FloatSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::floatspanset_shift(self.inner(), shift.into()))
        })
    }

    /// Return a float span set shifted by a value and scaled to a width.
    #[doc(alias = "floatspanset_shift_scale")]
    pub fn shift_scale(&self, shift: impl Into<f64>, width: impl Into<f64>) -> FloatSpanSet {
        FloatSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::floatspanset_shift_scale(
                self.inner(),
                shift.into(),
                width.into()
            ))
        })
    }

    /// Return the sort key of a span set, the bytes whose unsigned byte order is the order of #spanset_cmp and whose byte equality is #spanset_eq.
    #[doc(alias = "spanset_sortkey")]
    pub fn sortkey(&self) -> Vec<u8> {
        let mut size_out: usize = 0;
        let result =
            unsafe { meos_call!(meos_sys::spanset_sortkey(self.inner(), &raw mut size_out)) };
        unsafe { crate::utils::take_meos_bytes(result, size_out) }
    }

    /// Return the bounding span of a span set.
    #[doc(alias = "spanset_span")]
    pub fn span(&self) -> FloatSpan {
        FloatSpan::from_inner(unsafe { meos_call!(meos_sys::spanset_span(self.inner())) })
    }

    /// Return a copy of the n-th span of a span set.
    #[doc(alias = "spanset_span_n")]
    pub fn span_n(&self, i: impl Into<i32>) -> Option<FloatSpan> {
        FloatSpan::from_nullable(unsafe {
            meos_call!(meos_sys::spanset_span_n(self.inner(), i.into()))
        })
    }

    /// Return the array of spans of a spanset.
    #[doc(alias = "spanset_spans")]
    pub fn spans(&self) -> Vec<FloatSpan> {
        let mut count: i32 = 0;
        FloatSpan::from_block(
            unsafe { meos_call!(meos_sys::spanset_spans(self.inner(), &raw mut count)) },
            count,
        )
    }

    /// Return an array of N spans from a spanset obtained by merging consecutive composing spans.
    #[doc(alias = "spanset_split_each_n_spans")]
    pub fn split_each_n_spans(&self, elems_per_span: impl Into<i32>) -> Vec<FloatSpan> {
        let mut count: i32 = 0;
        FloatSpan::from_block(
            unsafe {
                meos_call!(meos_sys::spanset_split_each_n_spans(
                    self.inner(),
                    elems_per_span.into(),
                    &raw mut count
                ))
            },
            count,
        )
    }

    /// Return an array of N spans from the composing spans of a spanset.
    #[doc(alias = "spanset_split_n_spans")]
    pub fn split_n_spans(&self, span_count: impl Into<i32>) -> Vec<FloatSpan> {
        let mut count: i32 = 0;
        FloatSpan::from_block(
            unsafe {
                meos_call!(meos_sys::spanset_split_n_spans(
                    self.inner(),
                    span_count.into(),
                    &raw mut count
                ))
            },
            count,
        )
    }

    /// Return a copy to the the start span of a span set.
    #[doc(alias = "spanset_start_span")]
    pub fn start_span(&self) -> FloatSpan {
        FloatSpan::from_inner(unsafe { meos_call!(meos_sys::spanset_start_span(self.inner())) })
    }

    /// Convert a float span set into an integer span set.
    #[doc(alias = "floatspanset_to_intspanset")]
    pub fn to_intspanset(&self) -> IntSpanSet {
        IntSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::floatspanset_to_intspanset(self.inner()))
        })
    }

    /// Convert a number span set into a temporal box.
    #[doc(alias = "spanset_to_tbox")]
    pub fn to_tbox(&self) -> TBox {
        TBox::from_inner(unsafe { meos_call!(meos_sys::spanset_to_tbox(self.inner())) })
    }

    /// Return the union of a span set and a float.
    ///
    /// Over each operand type `ops::Union` is implemented for.
    #[doc(alias = "union_spanset_float")]
    #[doc(alias = "union_spanset_set")]
    #[doc(alias = "union_spanset_span")]
    #[doc(alias = "union_spanset_spanset")]
    pub fn union<O: ops::Union<FloatSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::union_of(self.inner(), other) }
    }

    /// Return the upper bound of a float span set.
    #[doc(alias = "floatspanset_upper")]
    pub fn upper(&self) -> f64 {
        unsafe { meos_call!(meos_sys::floatspanset_upper(self.inner())) }
    }

    /// Return true if the upper bound of a span set is inclusive.
    #[doc(alias = "spanset_upper_inc")]
    pub fn upper_inc(&self) -> bool {
        unsafe { meos_call!(meos_sys::spanset_upper_inc(self.inner())) }
    }

    /// Return the width of a float span set.
    #[doc(alias = "floatspanset_width")]
    pub fn width(&self, boundspan: impl Into<bool>) -> f64 {
        unsafe { meos_call!(meos_sys::floatspanset_width(self.inner(), boundspan.into())) }
    }
}

impl Clone for FloatSpanSet {
    fn clone(&self) -> Self {
        Self::from_inner(unsafe { meos_call!(meos_sys::spanset_copy(self.inner())) })
    }
}

impl PartialEq for FloatSpanSet {
    fn eq(&self, other: &Self) -> bool {
        unsafe { meos_call!(meos_sys::spanset_eq(self.inner(), other.inner())) }
    }
}

impl Eq for FloatSpanSet {}

impl PartialOrd for FloatSpanSet {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(Ord::cmp(self, other))
    }
}

impl Ord for FloatSpanSet {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe { meos_call!(meos_sys::spanset_cmp(self.inner(), other.inner())) }.cmp(&0)
    }
}

impl Hash for FloatSpanSet {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u32(unsafe { meos_call!(meos_sys::spanset_hash(self.inner())) });
    }
}

impl std::fmt::Display for FloatSpanSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        crate::utils::write_meos_text(f, |digits, size| unsafe {
            meos_sys::spanset_out(self.inner(), digits, size)
        })
    }
}

impl std::fmt::Debug for FloatSpanSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}
