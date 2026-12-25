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

use super::{ops, FloatSpanSet, IntSpan, TBox};
use crate::ParseError;
use std::{ffi::c_void, hash::Hash, hash::Hasher, ptr};

/// A FloatSpan of MEOS: the `Span` it owns, released when dropped.
pub struct FloatSpan {
    inner: ptr::NonNull<meos_sys::Span>,
}

// SAFETY: one block MEOS allocated, with no reference to the thread that made it.
unsafe impl Send for FloatSpan {}

impl Drop for FloatSpan {
    fn drop(&mut self) {
        unsafe { meos_sys::meos_free(self.inner.as_ptr().cast::<c_void>()) }
    }
}

impl FloatSpan {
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

    /// Return true if a span and a float are adjacent.
    ///
    /// Over each operand type `ops::Adjacent` is implemented for.
    #[doc(alias = "adjacent_span_float")]
    #[doc(alias = "adjacent_span_span")]
    #[doc(alias = "adjacent_span_spanset")]
    pub fn adjacent<O: ops::Adjacent<FloatSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::adjacent_of(self.inner(), other) }
    }

    /// Return the Well-Known Binary (WKB) representation of a span.
    #[doc(alias = "span_as_wkb")]
    pub fn as_binary(&self, variant: impl Into<u8>) -> Vec<u8> {
        let mut size_out: usize = 0;
        let result = unsafe {
            meos_call!(meos_sys::span_as_wkb(
                self.inner(),
                variant.into(),
                &raw mut size_out
            ))
        };
        unsafe { crate::utils::take_meos_bytes(result, size_out) }
    }

    /// Return the ASCII hex-encoded Well-Known Binary (HexWKB) representation of a span.
    #[doc(alias = "span_as_hexwkb")]
    pub fn as_hexwkb(&self, variant: impl Into<u8>) -> String {
        let mut size_out: usize = 0;
        let result = unsafe {
            meos_call!(meos_sys::span_as_hexwkb(
                self.inner(),
                variant.into(),
                &raw mut size_out
            ))
        };
        unsafe { crate::utils::take_meos_string(result, size_out) }
            .expect("MEOS writes its text as UTF-8")
    }

    /// Return the Well-Known Text (WKT) representation of a span, the output of every span type, as #span_as_wkb writes its Well-Known Binary.
    #[doc(alias = "span_out")]
    pub fn as_text(&self, maxdd: impl Into<i32>) -> String {
        let mut size_out: usize = 0;
        let result = unsafe {
            meos_call!(meos_sys::span_out(
                self.inner(),
                maxdd.into(),
                &raw mut size_out
            ))
        };
        unsafe { crate::utils::take_meos_string(result, size_out) }
            .expect("MEOS writes its text as UTF-8")
    }

    /// Return the bins of a float span.
    #[doc(alias = "floatspan_bins")]
    pub fn bins(
        &self,
        vsize: impl Into<f64>,
        vorigin: impl Into<f64>,
        border_inc: impl Into<bool>,
    ) -> Vec<FloatSpan> {
        let mut count: i32 = 0;
        FloatSpan::from_block(
            unsafe {
                meos_call!(meos_sys::floatspan_bins(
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

    /// Return a float span rounded up to the nearest integer.
    #[doc(alias = "floatspan_ceil")]
    pub fn ceil(&self) -> FloatSpan {
        FloatSpan::from_inner(unsafe { meos_call!(meos_sys::floatspan_ceil(self.inner())) })
    }

    /// Return true if a span is contained in a span set.
    ///
    /// Over each operand type `ops::Contained` is implemented for.
    #[doc(alias = "contained_span_span")]
    #[doc(alias = "contained_span_spanset")]
    pub fn contained<O: ops::Contained<FloatSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::contained_of(self.inner(), other) }
    }

    /// Return true if a span contains a float.
    ///
    /// Over each operand type `ops::Contains` is implemented for.
    #[doc(alias = "contains_span_float")]
    #[doc(alias = "contains_span_span")]
    #[doc(alias = "contains_span_spanset")]
    pub fn contains<O: ops::Contains<FloatSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::contains_of(self.inner(), other) }
    }

    /// Return a float span with the values converted to degrees.
    #[doc(alias = "floatspan_degrees")]
    pub fn degrees(&self, normalize: impl Into<bool>) -> FloatSpan {
        FloatSpan::from_inner(unsafe {
            meos_call!(meos_sys::floatspan_degrees(self.inner(), normalize.into()))
        })
    }

    /// Return the distance between a span and a float.
    ///
    /// Over each operand type `ops::Distance` is implemented for.
    #[doc(alias = "distance_floatspan_floatspan")]
    #[doc(alias = "distance_span_float")]
    pub fn distance<O: ops::Distance<FloatSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::distance_of(self.inner(), other) }
    }

    /// Return a float span with its bounds expanded/decreased by a value.
    #[doc(alias = "floatspan_expand")]
    pub fn expand(&self, value: impl Into<f64>) -> Option<FloatSpan> {
        FloatSpan::from_nullable(unsafe {
            meos_call!(meos_sys::floatspan_expand(self.inner(), value.into()))
        })
    }

    /// Return a float span rounded down to the nearest integer.
    #[doc(alias = "floatspan_floor")]
    pub fn floor(&self) -> FloatSpan {
        FloatSpan::from_inner(unsafe { meos_call!(meos_sys::floatspan_floor(self.inner())) })
    }

    /// Return a span from its Well-Known Binary (WKB) representation.
    #[doc(alias = "span_from_wkb")]
    pub fn from_binary(wkb: &[u8]) -> Result<FloatSpan, ParseError> {
        crate::read_with(|| unsafe { meos_sys::span_from_wkb(wkb.as_ptr(), wkb.len()) })
            .map(FloatSpan::from_inner)
    }

    /// Convert a float into a span.
    #[doc(alias = "float_to_span")]
    pub fn from_float(d: impl Into<f64>) -> FloatSpan {
        FloatSpan::from_inner(unsafe { meos_call!(meos_sys::float_to_span(d.into())) })
    }

    /// Return a span from its ASCII hex-encoded Well-Known Binary (WKB) representation.
    #[doc(alias = "span_from_hexwkb")]
    pub fn from_hexwkb(hexwkb: &str) -> Result<FloatSpan, ParseError> {
        crate::read_text(hexwkb, |text| unsafe { meos_sys::span_from_hexwkb(text) })
            .map(FloatSpan::from_inner)
    }

    /// Return a float span from its Well-Known Text (WKT) representation.
    #[doc(alias = "floatspan_in")]
    pub fn from_text(str: &str) -> Result<FloatSpan, ParseError> {
        crate::read_text(str, |text| unsafe { meos_sys::floatspan_in(text) })
            .map(FloatSpan::from_inner)
    }

    /// Return the bin that contains a float.
    #[doc(alias = "floatspan_get_bin")]
    pub fn get_bin(
        value: impl Into<f64>,
        vsize: impl Into<f64>,
        vorigin: impl Into<f64>,
    ) -> FloatSpan {
        FloatSpan::from_inner(unsafe {
            meos_call!(meos_sys::floatspan_get_bin(
                value.into(),
                vsize.into(),
                vorigin.into()
            ))
        })
    }

    /// Return the 64-bit hash of a span using a seed.
    #[doc(alias = "span_hash_extended")]
    pub fn hash_extended(&self, seed: impl Into<u64>) -> u64 {
        unsafe { meos_call!(meos_sys::span_hash_extended(self.inner(), seed.into())) }
    }

    /// Return the intersection of a span and a float.
    ///
    /// Over each operand type `ops::Intersection` is implemented for.
    #[doc(alias = "intersection_span_float")]
    #[doc(alias = "intersection_span_set")]
    #[doc(alias = "intersection_span_span")]
    #[doc(alias = "intersection_span_spanset")]
    pub fn intersection<O: ops::Intersection<FloatSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::intersection_of(self.inner(), other) }
    }

    /// Return true if a span is before a span set.
    ///
    /// Over each operand type `ops::Left` is implemented for.
    #[doc(alias = "left_span_float")]
    #[doc(alias = "left_span_span")]
    #[doc(alias = "left_span_spanset")]
    pub fn left<O: ops::Left<FloatSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::left_of(self.inner(), other) }
    }

    /// Return the lower bound of a float span.
    #[doc(alias = "floatspan_lower")]
    pub fn lower(&self) -> f64 {
        unsafe { meos_call!(meos_sys::floatspan_lower(self.inner())) }
    }

    /// Return true if the lower bound of a span is inclusive.
    #[doc(alias = "span_lower_inc")]
    pub fn lower_inc(&self) -> bool {
        unsafe { meos_call!(meos_sys::span_lower_inc(self.inner())) }
    }

    /// Return a float span from the bounds.
    #[doc(alias = "floatspan_make")]
    pub fn make(
        lower: impl Into<f64>,
        upper: impl Into<f64>,
        lower_inc: impl Into<bool>,
        upper_inc: impl Into<bool>,
    ) -> FloatSpan {
        FloatSpan::from_inner(unsafe {
            meos_call!(meos_sys::floatspan_make(
                lower.into(),
                upper.into(),
                lower_inc.into(),
                upper_inc.into()
            ))
        })
    }

    /// Return the difference of a span and a float.
    ///
    /// Over each operand type `ops::Minus` is implemented for.
    #[doc(alias = "minus_span_float")]
    #[doc(alias = "minus_span_set")]
    #[doc(alias = "minus_span_span")]
    #[doc(alias = "minus_span_spanset")]
    pub fn minus<O: ops::Minus<FloatSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::minus_of(self.inner(), other) }
    }

    /// Return the nearest approach distance between a float span and a temporal box, the distance of the box of the span to the box.
    #[doc(alias = "nad_floatspan_tbox")]
    pub fn nad(&self, bbox: &TBox) -> f64 {
        unsafe { meos_call!(meos_sys::nad_floatspan_tbox(self.inner(), bbox.inner())) }
    }

    /// Return true if a span and a span set overlap.
    ///
    /// Over each operand type `ops::Overlaps` is implemented for.
    #[doc(alias = "overlaps_span_span")]
    #[doc(alias = "overlaps_span_spanset")]
    pub fn overlaps<O: ops::Overlaps<FloatSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overlaps_of(self.inner(), other) }
    }

    /// Return true if a span does not extend to the right of a float.
    ///
    /// Over each operand type `ops::Overleft` is implemented for.
    #[doc(alias = "overleft_span_float")]
    #[doc(alias = "overleft_span_span")]
    #[doc(alias = "overleft_span_spanset")]
    pub fn overleft<O: ops::Overleft<FloatSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overleft_of(self.inner(), other) }
    }

    /// Return true if a span does not extend to the left of a float.
    ///
    /// Over each operand type `ops::Overright` is implemented for.
    #[doc(alias = "overright_span_float")]
    #[doc(alias = "overright_span_span")]
    #[doc(alias = "overright_span_spanset")]
    pub fn overright<O: ops::Overright<FloatSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overright_of(self.inner(), other) }
    }

    /// Return a float span with the values converted to radians.
    #[doc(alias = "floatspan_radians")]
    pub fn radians(&self) -> FloatSpan {
        FloatSpan::from_inner(unsafe { meos_call!(meos_sys::floatspan_radians(self.inner())) })
    }

    /// Return true if a span is to the right of a float.
    ///
    /// Over each operand type `ops::Right` is implemented for.
    #[doc(alias = "right_span_float")]
    #[doc(alias = "right_span_span")]
    #[doc(alias = "right_span_spanset")]
    pub fn right<O: ops::Right<FloatSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::right_of(self.inner(), other) }
    }

    /// Return a float span with the precision of the bounds set to a number of decimal places.
    #[doc(alias = "floatspan_round")]
    pub fn round(&self, maxdd: impl Into<i32>) -> FloatSpan {
        FloatSpan::from_inner(unsafe {
            meos_call!(meos_sys::floatspan_round(self.inner(), maxdd.into()))
        })
    }

    /// Return a float span scaled to a width.
    #[doc(alias = "floatspan_scale")]
    pub fn scale(&self, width: impl Into<f64>) -> FloatSpan {
        FloatSpan::from_inner(unsafe {
            meos_call!(meos_sys::floatspan_scale(self.inner(), width.into()))
        })
    }

    /// Return a float span shifted by a value.
    #[doc(alias = "floatspan_shift")]
    pub fn shift(&self, shift: impl Into<f64>) -> FloatSpan {
        FloatSpan::from_inner(unsafe {
            meos_call!(meos_sys::floatspan_shift(self.inner(), shift.into()))
        })
    }

    /// Return a float span shifted by a value and scaled to a width.
    #[doc(alias = "floatspan_shift_scale")]
    pub fn shift_scale(&self, shift: impl Into<f64>, width: impl Into<f64>) -> FloatSpan {
        FloatSpan::from_inner(unsafe {
            meos_call!(meos_sys::floatspan_shift_scale(
                self.inner(),
                shift.into(),
                width.into()
            ))
        })
    }

    /// Return the sort key of a span, the bytes whose unsigned byte order is the order of #span_cmp and whose byte equality is #span_eq.
    #[doc(alias = "span_sortkey")]
    pub fn sortkey(&self) -> Vec<u8> {
        let mut size_out: usize = 0;
        let result = unsafe { meos_call!(meos_sys::span_sortkey(self.inner(), &raw mut size_out)) };
        unsafe { crate::utils::take_meos_bytes(result, size_out) }
    }

    /// Convert a float span into an integer span.
    #[doc(alias = "floatspan_to_intspan")]
    pub fn to_intspan(&self) -> IntSpan {
        IntSpan::from_inner(unsafe { meos_call!(meos_sys::floatspan_to_intspan(self.inner())) })
    }

    /// Convert a span into a span set.
    #[doc(alias = "span_to_spanset")]
    pub fn to_spanset(&self) -> FloatSpanSet {
        FloatSpanSet::from_inner(unsafe { meos_call!(meos_sys::span_to_spanset(self.inner())) })
    }

    /// Convert a number span into a temporal box.
    #[doc(alias = "span_to_tbox")]
    pub fn to_tbox(&self) -> TBox {
        TBox::from_inner(unsafe { meos_call!(meos_sys::span_to_tbox(self.inner())) })
    }

    /// Return the union of a span and a float.
    ///
    /// Over each operand type `ops::Union` is implemented for.
    #[doc(alias = "union_span_float")]
    #[doc(alias = "union_span_set")]
    #[doc(alias = "union_span_span")]
    #[doc(alias = "union_span_spanset")]
    pub fn union<O: ops::Union<FloatSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::union_of(self.inner(), other) }
    }

    /// Return the upper bound of a float span.
    #[doc(alias = "floatspan_upper")]
    pub fn upper(&self) -> f64 {
        unsafe { meos_call!(meos_sys::floatspan_upper(self.inner())) }
    }

    /// Return true if the upper bound of a span is inclusive.
    #[doc(alias = "span_upper_inc")]
    pub fn upper_inc(&self) -> bool {
        unsafe { meos_call!(meos_sys::span_upper_inc(self.inner())) }
    }

    /// Return the width of a float span.
    #[doc(alias = "floatspan_width")]
    pub fn width(&self) -> f64 {
        unsafe { meos_call!(meos_sys::floatspan_width(self.inner())) }
    }
}

impl Clone for FloatSpan {
    fn clone(&self) -> Self {
        Self::from_inner(unsafe { meos_call!(meos_sys::span_copy(self.inner())) })
    }
}

impl PartialEq for FloatSpan {
    fn eq(&self, other: &Self) -> bool {
        unsafe { meos_call!(meos_sys::span_eq(self.inner(), other.inner())) }
    }
}

impl Eq for FloatSpan {}

impl PartialOrd for FloatSpan {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(Ord::cmp(self, other))
    }
}

impl Ord for FloatSpan {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe { meos_call!(meos_sys::span_cmp(self.inner(), other.inner())) }.cmp(&0)
    }
}

impl Hash for FloatSpan {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u32(unsafe { meos_call!(meos_sys::span_hash(self.inner())) });
    }
}

impl std::fmt::Display for FloatSpan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        crate::utils::write_meos_text(f, |digits, size| unsafe {
            meos_sys::span_out(self.inner(), digits, size)
        })
    }
}

impl std::fmt::Debug for FloatSpan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}
impl FloatSpan {
    /// The values of a block of `count` Spans MEOS allocated, each copied out and the block released.
    pub(crate) fn from_block(block: *mut meos_sys::Span, count: i32) -> Vec<Self> {
        let values = (0..usize::try_from(count).unwrap_or(0))
            .map(|i| Self::from_inner(unsafe { meos_call!(meos_sys::span_copy(block.add(i))) }))
            .collect();
        unsafe { meos_sys::meos_free(block.cast::<c_void>()) };
        values
    }
}
