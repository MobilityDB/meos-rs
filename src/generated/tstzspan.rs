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

use super::{ops, DateSpan, STBox, TBox, TsTzSpanSet};
use crate::ParseError;
use chrono::{DateTime, TimeDelta, Utc};
use std::{ffi::c_void, hash::Hash, hash::Hasher, ptr};

/// A TsTzSpan of MEOS: the `Span` it owns, released when dropped.
pub struct TsTzSpan {
    inner: ptr::NonNull<meos_sys::Span>,
}

// SAFETY: one block MEOS allocated, with no reference to the thread that made it.
unsafe impl Send for TsTzSpan {}

impl Drop for TsTzSpan {
    fn drop(&mut self) {
        unsafe { meos_sys::meos_free(self.inner.as_ptr().cast::<c_void>()) }
    }
}

impl TsTzSpan {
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

    /// Return true if a span and a span set are adjacent.
    ///
    /// Over each operand type `ops::Adjacent` is implemented for.
    #[doc(alias = "adjacent_span_timestamptz")]
    #[doc(alias = "adjacent_tstzspan_tbox")]
    #[doc(alias = "adjacent_tstzspan_stbox")]
    #[doc(alias = "adjacent_span_span")]
    #[doc(alias = "adjacent_span_spanset")]
    pub fn adjacent<O: ops::Adjacent<TsTzSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::adjacent_of(self.inner(), other) }
    }

    /// Return true if a span is after a timestamptz.
    ///
    /// Over each operand type `ops::After` is implemented for.
    #[doc(alias = "after_span_timestamptz")]
    #[doc(alias = "after_tstzspan_tbox")]
    #[doc(alias = "after_tstzspan_stbox")]
    #[doc(alias = "right_span_span")]
    #[doc(alias = "right_span_spanset")]
    pub fn after<O: ops::After<TsTzSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::after_of(self.inner(), other) }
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
    pub fn as_text(&self) -> String {
        let mut size_out: usize = 0;
        let result = unsafe { meos_call!(meos_sys::span_out(self.inner(), 15, &raw mut size_out)) };
        unsafe { crate::utils::take_meos_string(result, size_out) }
            .expect("MEOS writes its text as UTF-8")
    }

    /// Return true if a span is before a span set.
    ///
    /// Over each operand type `ops::Before` is implemented for.
    #[doc(alias = "before_span_timestamptz")]
    #[doc(alias = "before_tstzspan_tbox")]
    #[doc(alias = "before_tstzspan_stbox")]
    #[doc(alias = "left_span_span")]
    #[doc(alias = "left_span_spanset")]
    pub fn before<O: ops::Before<TsTzSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::before_of(self.inner(), other) }
    }

    /// Return the bins of a timestamptz span.
    #[doc(alias = "tstzspan_bins")]
    pub fn bins(
        &self,
        duration: TimeDelta,
        torigin: DateTime<Utc>,
        border_inc: impl Into<bool>,
    ) -> Vec<TsTzSpan> {
        let duration = crate::utils::create_interval(duration);
        let mut count: i32 = 0;
        TsTzSpan::from_block(
            unsafe {
                meos_call!(meos_sys::tstzspan_bins(
                    self.inner(),
                    &raw const duration,
                    crate::utils::to_meos_timestamp(&torigin),
                    border_inc.into(),
                    &raw mut count
                ))
            },
            count,
        )
    }

    /// Return true if a span is contained in a span set.
    ///
    /// Over each operand type `ops::Contained` is implemented for.
    #[doc(alias = "contained_tstzspan_tbox")]
    #[doc(alias = "contained_tstzspan_stbox")]
    #[doc(alias = "contained_span_span")]
    #[doc(alias = "contained_span_spanset")]
    pub fn contained<O: ops::Contained<TsTzSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::contained_of(self.inner(), other) }
    }

    /// Return true if a span contains a span set.
    ///
    /// Over each operand type `ops::Contains` is implemented for.
    #[doc(alias = "contains_span_timestamptz")]
    #[doc(alias = "contains_tstzspan_tbox")]
    #[doc(alias = "contains_tstzspan_stbox")]
    #[doc(alias = "contains_span_span")]
    #[doc(alias = "contains_span_spanset")]
    pub fn contains<O: ops::Contains<TsTzSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::contains_of(self.inner(), other) }
    }

    /// Return the distance between a span and a timestamptz as an interval.
    ///
    /// Over each operand type `ops::Distance` is implemented for.
    #[doc(alias = "distance_span_timestamptz")]
    #[doc(alias = "distance_tstzspan_tstzspan")]
    #[doc(alias = "distance_tstzspan_tbox")]
    #[doc(alias = "distance_tstzspan_stbox")]
    pub fn distance<O: ops::Distance<TsTzSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::distance_of(self.inner(), other) }
    }

    /// Return the duration of a timestamptz span as an interval.
    #[doc(alias = "tstzspan_duration")]
    pub fn duration(&self) -> TimeDelta {
        crate::utils::from_owned_interval(unsafe {
            meos_call!(meos_sys::tstzspan_duration(self.inner()))
        })
    }

    /// Return a timestamptz span with its bounds expanded/decreased by an interval.
    #[doc(alias = "tstzspan_expand")]
    pub fn expand(&self, interv: TimeDelta) -> Option<TsTzSpan> {
        let interv = crate::utils::create_interval(interv);
        TsTzSpan::from_nullable(unsafe {
            meos_call!(meos_sys::tstzspan_expand(self.inner(), &raw const interv))
        })
    }

    /// Return a span from its Well-Known Binary (WKB) representation.
    #[doc(alias = "span_from_wkb")]
    pub fn from_binary(wkb: &[u8]) -> Result<TsTzSpan, ParseError> {
        crate::read_with(|| unsafe { meos_sys::span_from_wkb(wkb.as_ptr(), wkb.len()) })
            .map(TsTzSpan::from_inner)
    }

    /// Return a span from its ASCII hex-encoded Well-Known Binary (WKB) representation.
    #[doc(alias = "span_from_hexwkb")]
    pub fn from_hexwkb(hexwkb: &str) -> Result<TsTzSpan, ParseError> {
        crate::read_text(hexwkb, |text| unsafe { meos_sys::span_from_hexwkb(text) })
            .map(TsTzSpan::from_inner)
    }

    /// Return a timestamptz span from its Well-Known Text (WKT) representation.
    #[doc(alias = "tstzspan_in")]
    pub fn from_text(str: &str) -> Result<TsTzSpan, ParseError> {
        crate::read_text(str, |text| unsafe { meos_sys::tstzspan_in(text) })
            .map(TsTzSpan::from_inner)
    }

    /// Convert a timestamptz into a span.
    #[doc(alias = "timestamptz_to_span")]
    pub fn from_timestamptz(t: DateTime<Utc>) -> TsTzSpan {
        TsTzSpan::from_inner(unsafe {
            meos_call!(meos_sys::timestamptz_to_span(
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }

    /// Return the bin that contains a timestamptz.
    #[doc(alias = "tstzspan_get_bin")]
    pub fn get_bin(t: DateTime<Utc>, duration: TimeDelta, torigin: DateTime<Utc>) -> TsTzSpan {
        let duration = crate::utils::create_interval(duration);
        TsTzSpan::from_inner(unsafe {
            meos_call!(meos_sys::tstzspan_get_bin(
                crate::utils::to_meos_timestamp(&t),
                &raw const duration,
                crate::utils::to_meos_timestamp(&torigin)
            ))
        })
    }

    /// Return the 64-bit hash of a span using a seed.
    #[doc(alias = "span_hash_extended")]
    pub fn hash_extended(&self, seed: impl Into<u64>) -> u64 {
        unsafe { meos_call!(meos_sys::span_hash_extended(self.inner(), seed.into())) }
    }

    /// Return the intersection of a span and a set.
    ///
    /// Over each operand type `ops::Intersection` is implemented for.
    #[doc(alias = "intersection_span_timestamptz")]
    #[doc(alias = "intersection_span_set")]
    #[doc(alias = "intersection_span_span")]
    #[doc(alias = "intersection_span_spanset")]
    pub fn intersection<O: ops::Intersection<TsTzSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::intersection_of(self.inner(), other) }
    }

    /// Return true if a span is before a span set.
    ///
    /// Over each operand type `ops::Left` is implemented for.
    #[doc(alias = "left_span_span")]
    #[doc(alias = "left_span_spanset")]
    pub fn left<O: ops::Left<TsTzSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::left_of(self.inner(), other) }
    }

    /// Return the lower bound of a timestamptz span.
    #[doc(alias = "tstzspan_lower")]
    pub fn lower(&self) -> DateTime<Utc> {
        crate::utils::from_meos_timestamp(unsafe {
            meos_call!(meos_sys::tstzspan_lower(self.inner()))
        })
    }

    /// Return true if the lower bound of a span is inclusive.
    #[doc(alias = "span_lower_inc")]
    pub fn lower_inc(&self) -> bool {
        unsafe { meos_call!(meos_sys::span_lower_inc(self.inner())) }
    }

    /// Return a timestamptz span from the bounds.
    #[doc(alias = "tstzspan_make")]
    pub fn make(
        lower: DateTime<Utc>,
        upper: DateTime<Utc>,
        lower_inc: impl Into<bool>,
        upper_inc: impl Into<bool>,
    ) -> TsTzSpan {
        TsTzSpan::from_inner(unsafe {
            meos_call!(meos_sys::tstzspan_make(
                crate::utils::to_meos_timestamp(&lower),
                crate::utils::to_meos_timestamp(&upper),
                lower_inc.into(),
                upper_inc.into()
            ))
        })
    }

    /// Return the difference of a span and a set.
    ///
    /// Over each operand type `ops::Minus` is implemented for.
    #[doc(alias = "minus_span_timestamptz")]
    #[doc(alias = "minus_span_set")]
    #[doc(alias = "minus_span_span")]
    #[doc(alias = "minus_span_spanset")]
    pub fn minus<O: ops::Minus<TsTzSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::minus_of(self.inner(), other) }
    }

    /// Return true if a span does not extend to the left of a span set.
    ///
    /// Over each operand type `ops::Overafter` is implemented for.
    #[doc(alias = "overafter_span_timestamptz")]
    #[doc(alias = "overafter_tstzspan_tbox")]
    #[doc(alias = "overafter_tstzspan_stbox")]
    #[doc(alias = "overright_span_span")]
    #[doc(alias = "overright_span_spanset")]
    pub fn overafter<O: ops::Overafter<TsTzSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overafter_of(self.inner(), other) }
    }

    /// Return true if a span does not extend to the right of a span set.
    ///
    /// Over each operand type `ops::Overbefore` is implemented for.
    #[doc(alias = "overbefore_span_timestamptz")]
    #[doc(alias = "overbefore_tstzspan_tbox")]
    #[doc(alias = "overbefore_tstzspan_stbox")]
    #[doc(alias = "overleft_span_span")]
    #[doc(alias = "overleft_span_spanset")]
    pub fn overbefore<O: ops::Overbefore<TsTzSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overbefore_of(self.inner(), other) }
    }

    /// Return true if a span and a span set overlap.
    ///
    /// Over each operand type `ops::Overlaps` is implemented for.
    #[doc(alias = "overlaps_tstzspan_tbox")]
    #[doc(alias = "overlaps_tstzspan_stbox")]
    #[doc(alias = "overlaps_span_span")]
    #[doc(alias = "overlaps_span_spanset")]
    pub fn overlaps<O: ops::Overlaps<TsTzSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overlaps_of(self.inner(), other) }
    }

    /// Return true if a span does not extend to the right of a span set.
    ///
    /// Over each operand type `ops::Overleft` is implemented for.
    #[doc(alias = "overleft_span_span")]
    #[doc(alias = "overleft_span_spanset")]
    pub fn overleft<O: ops::Overleft<TsTzSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overleft_of(self.inner(), other) }
    }

    /// Return true if a span does not extend to the left of a span set.
    ///
    /// Over each operand type `ops::Overright` is implemented for.
    #[doc(alias = "overright_span_span")]
    #[doc(alias = "overright_span_spanset")]
    pub fn overright<O: ops::Overright<TsTzSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overright_of(self.inner(), other) }
    }

    /// Return true if a span is to the right of a span set.
    ///
    /// Over each operand type `ops::Right` is implemented for.
    #[doc(alias = "right_span_span")]
    #[doc(alias = "right_span_spanset")]
    pub fn right<O: ops::Right<TsTzSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::right_of(self.inner(), other) }
    }

    /// Return true if the box of a timestamptz span and a spatiotemporal box are equal in the common dimensions.
    ///
    /// Over each operand type `ops::Same` is implemented for.
    #[doc(alias = "same_tstzspan_tbox")]
    #[doc(alias = "same_tstzspan_stbox")]
    pub fn same<O: ops::Same<TsTzSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::same_of(self.inner(), other) }
    }

    /// Return a timestamptz span scaled by an interval.
    #[doc(alias = "tstzspan_scale")]
    pub fn scale(&self, duration: TimeDelta) -> TsTzSpan {
        let duration = crate::utils::create_interval(duration);
        TsTzSpan::from_inner(unsafe {
            meos_call!(meos_sys::tstzspan_scale(self.inner(), &raw const duration))
        })
    }

    /// Return a timestamptz span shifted by an interval.
    #[doc(alias = "tstzspan_shift")]
    pub fn shift(&self, shift: TimeDelta) -> TsTzSpan {
        let shift = crate::utils::create_interval(shift);
        TsTzSpan::from_inner(unsafe {
            meos_call!(meos_sys::tstzspan_shift(self.inner(), &raw const shift))
        })
    }

    /// Return a timestamptz span shifted and scaled by two intervals.
    #[doc(alias = "tstzspan_shift_scale")]
    pub fn shift_scale(&self, shift: TimeDelta, duration: TimeDelta) -> TsTzSpan {
        let shift = crate::utils::create_interval(shift);
        let duration = crate::utils::create_interval(duration);
        TsTzSpan::from_inner(unsafe {
            meos_call!(meos_sys::tstzspan_shift_scale(
                self.inner(),
                &raw const shift,
                &raw const duration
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

    /// Convert a timestamptz span into a date span.
    #[doc(alias = "tstzspan_to_datespan")]
    pub fn to_datespan(&self) -> DateSpan {
        DateSpan::from_inner(unsafe { meos_call!(meos_sys::tstzspan_to_datespan(self.inner())) })
    }

    /// Convert a span into a span set.
    #[doc(alias = "span_to_spanset")]
    pub fn to_spanset(&self) -> TsTzSpanSet {
        TsTzSpanSet::from_inner(unsafe { meos_call!(meos_sys::span_to_spanset(self.inner())) })
    }

    /// Convert a timestamptz span into a spatiotemporal box.
    #[doc(alias = "tstzspan_to_stbox")]
    pub fn to_stbox(&self) -> STBox {
        STBox::from_inner(unsafe { meos_call!(meos_sys::tstzspan_to_stbox(self.inner())) })
    }

    /// Convert a number span into a temporal box.
    #[doc(alias = "span_to_tbox")]
    pub fn to_tbox(&self) -> TBox {
        TBox::from_inner(unsafe { meos_call!(meos_sys::span_to_tbox(self.inner())) })
    }

    /// Return a timestamptz span with the precision set to a time bin.
    #[doc(alias = "tstzspan_tprecision")]
    pub fn tprecision(&self, duration: TimeDelta, torigin: DateTime<Utc>) -> TsTzSpan {
        let duration = crate::utils::create_interval(duration);
        TsTzSpan::from_inner(unsafe {
            meos_call!(meos_sys::tstzspan_tprecision(
                self.inner(),
                &raw const duration,
                crate::utils::to_meos_timestamp(&torigin)
            ))
        })
    }

    /// Return the union of a span and a set.
    ///
    /// Over each operand type `ops::Union` is implemented for.
    #[doc(alias = "union_span_timestamptz")]
    #[doc(alias = "union_span_set")]
    #[doc(alias = "union_span_span")]
    #[doc(alias = "union_span_spanset")]
    pub fn union<O: ops::Union<TsTzSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::union_of(self.inner(), other) }
    }

    /// Return the upper bound of a timestamptz span.
    #[doc(alias = "tstzspan_upper")]
    pub fn upper(&self) -> DateTime<Utc> {
        crate::utils::from_meos_timestamp(unsafe {
            meos_call!(meos_sys::tstzspan_upper(self.inner()))
        })
    }

    /// Return true if the upper bound of a span is inclusive.
    #[doc(alias = "span_upper_inc")]
    pub fn upper_inc(&self) -> bool {
        unsafe { meos_call!(meos_sys::span_upper_inc(self.inner())) }
    }
}

impl Clone for TsTzSpan {
    fn clone(&self) -> Self {
        Self::from_inner(unsafe { meos_call!(meos_sys::span_copy(self.inner())) })
    }
}

impl PartialEq for TsTzSpan {
    fn eq(&self, other: &Self) -> bool {
        unsafe { meos_call!(meos_sys::span_eq(self.inner(), other.inner())) }
    }
}

impl Eq for TsTzSpan {}

impl PartialOrd for TsTzSpan {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(Ord::cmp(self, other))
    }
}

impl Ord for TsTzSpan {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe { meos_call!(meos_sys::span_cmp(self.inner(), other.inner())) }.cmp(&0)
    }
}

impl Hash for TsTzSpan {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u32(unsafe { meos_call!(meos_sys::span_hash(self.inner())) });
    }
}

impl std::fmt::Display for TsTzSpan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        crate::utils::write_meos_text(f, |digits, size| unsafe {
            meos_sys::span_out(self.inner(), digits, size)
        })
    }
}

impl std::fmt::Debug for TsTzSpan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}
impl TsTzSpan {
    /// The values of a block of `count` Spans MEOS allocated, each copied out and the block released.
    pub(crate) fn from_block(block: *mut meos_sys::Span, count: i32) -> Vec<Self> {
        let values = (0..usize::try_from(count).unwrap_or(0))
            .map(|i| Self::from_inner(unsafe { meos_call!(meos_sys::span_copy(block.add(i))) }))
            .collect();
        unsafe { meos_sys::meos_free(block.cast::<c_void>()) };
        values
    }
}
