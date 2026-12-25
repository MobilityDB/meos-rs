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

use super::{ops, DateSpanSet, STBox, TBox, TsTzSet, TsTzSpan};
use crate::ParseError;
use chrono::{DateTime, TimeDelta, Utc};
use std::{ffi::c_void, hash::Hash, hash::Hasher, ptr};

/// A TsTzSpanSet of MEOS: the `SpanSet` it owns, released when dropped.
pub struct TsTzSpanSet {
    inner: ptr::NonNull<meos_sys::SpanSet>,
}

// SAFETY: one block MEOS allocated, with no reference to the thread that made it.
unsafe impl Send for TsTzSpanSet {}

impl Drop for TsTzSpanSet {
    fn drop(&mut self) {
        unsafe { meos_sys::meos_free(self.inner.as_ptr().cast::<c_void>()) }
    }
}

impl TsTzSpanSet {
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

    /// Return true if a span set and a span are adjacent.
    ///
    /// Over each operand type `ops::Adjacent` is implemented for.
    #[doc(alias = "adjacent_spanset_timestamptz")]
    #[doc(alias = "adjacent_tstzspanset_tbox")]
    #[doc(alias = "adjacent_tstzspanset_stbox")]
    #[doc(alias = "adjacent_spanset_span")]
    #[doc(alias = "adjacent_spanset_spanset")]
    pub fn adjacent<O: ops::Adjacent<TsTzSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::adjacent_of(self.inner(), other) }
    }

    /// Return true if a span set is after a timestamptz.
    ///
    /// Over each operand type `ops::After` is implemented for.
    #[doc(alias = "after_spanset_timestamptz")]
    #[doc(alias = "after_tstzspanset_tbox")]
    #[doc(alias = "after_tstzspanset_stbox")]
    #[doc(alias = "right_spanset_span")]
    #[doc(alias = "right_spanset_spanset")]
    pub fn after<O: ops::After<TsTzSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::after_of(self.inner(), other) }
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
    pub fn as_text(&self) -> String {
        let mut size_out: usize = 0;
        let result =
            unsafe { meos_call!(meos_sys::spanset_out(self.inner(), 15, &raw mut size_out)) };
        unsafe { crate::utils::take_meos_string(result, size_out) }
            .expect("MEOS writes its text as UTF-8")
    }

    /// Return true if a span set is before a timestamptz.
    ///
    /// Over each operand type `ops::Before` is implemented for.
    #[doc(alias = "before_spanset_timestamptz")]
    #[doc(alias = "before_tstzspanset_tbox")]
    #[doc(alias = "before_tstzspanset_stbox")]
    #[doc(alias = "left_spanset_span")]
    #[doc(alias = "left_spanset_spanset")]
    pub fn before<O: ops::Before<TsTzSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::before_of(self.inner(), other) }
    }

    /// Return the bins of a timestamptz span set.
    #[doc(alias = "tstzspanset_bins")]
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
                meos_call!(meos_sys::tstzspanset_bins(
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

    /// Return true if a span set is contained in a span set.
    ///
    /// Over each operand type `ops::Contained` is implemented for.
    #[doc(alias = "contained_tstzspanset_tbox")]
    #[doc(alias = "contained_tstzspanset_stbox")]
    #[doc(alias = "contained_spanset_span")]
    #[doc(alias = "contained_spanset_spanset")]
    pub fn contained<O: ops::Contained<TsTzSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::contained_of(self.inner(), other) }
    }

    /// Return true if a span set contains a span.
    ///
    /// Over each operand type `ops::Contains` is implemented for.
    #[doc(alias = "contains_spanset_timestamptz")]
    #[doc(alias = "contains_tstzspanset_tbox")]
    #[doc(alias = "contains_tstzspanset_stbox")]
    #[doc(alias = "contains_spanset_span")]
    #[doc(alias = "contains_spanset_spanset")]
    pub fn contains<O: ops::Contains<TsTzSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::contains_of(self.inner(), other) }
    }

    /// Return the distance between a span set and a timestamptz.
    ///
    /// Over each operand type `ops::Distance` is implemented for.
    #[doc(alias = "distance_spanset_timestamptz")]
    #[doc(alias = "distance_tstzspanset_tstzspan")]
    #[doc(alias = "distance_tstzspanset_tstzspanset")]
    #[doc(alias = "distance_tstzspanset_tbox")]
    #[doc(alias = "distance_tstzspanset_stbox")]
    pub fn distance<O: ops::Distance<TsTzSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::distance_of(self.inner(), other) }
    }

    /// Return the duration of a timestamptz span set.
    #[doc(alias = "tstzspanset_duration")]
    pub fn duration(&self, boundspan: impl Into<bool>) -> TimeDelta {
        crate::utils::from_owned_interval(unsafe {
            meos_call!(meos_sys::tstzspanset_duration(
                self.inner(),
                boundspan.into()
            ))
        })
    }

    /// Return a copy of the end span of a span set.
    #[doc(alias = "spanset_end_span")]
    pub fn end_span(&self) -> TsTzSpan {
        TsTzSpan::from_inner(unsafe { meos_call!(meos_sys::spanset_end_span(self.inner())) })
    }

    /// Return the end timestamptz of a span set.
    #[doc(alias = "tstzspanset_end_timestamptz")]
    pub fn end_timestamptz(&self) -> DateTime<Utc> {
        crate::utils::from_meos_timestamp(unsafe {
            meos_call!(meos_sys::tstzspanset_end_timestamptz(self.inner()))
        })
    }

    /// Return a span set from its Well-Known Binary (WKB) representation.
    #[doc(alias = "spanset_from_wkb")]
    pub fn from_binary(wkb: &[u8]) -> Result<TsTzSpanSet, ParseError> {
        crate::read_with(|| unsafe { meos_sys::spanset_from_wkb(wkb.as_ptr(), wkb.len()) })
            .map(TsTzSpanSet::from_inner)
    }

    /// Return a span set from its ASCII hex-encoded Well-Known Binary (WKB) representation.
    #[doc(alias = "spanset_from_hexwkb")]
    pub fn from_hexwkb(hexwkb: &str) -> Result<TsTzSpanSet, ParseError> {
        crate::read_text(hexwkb, |text| unsafe {
            meos_sys::spanset_from_hexwkb(text)
        })
        .map(TsTzSpanSet::from_inner)
    }

    /// Return a timestamptz set from its Well-Known Text (WKT) representation.
    #[doc(alias = "tstzspanset_in")]
    pub fn from_text(str: &str) -> Result<TsTzSpanSet, ParseError> {
        crate::read_text(str, |text| unsafe { meos_sys::tstzspanset_in(text) })
            .map(TsTzSpanSet::from_inner)
    }

    /// Convert a timestamptz into a span set.
    #[doc(alias = "timestamptz_to_spanset")]
    pub fn from_timestamptz(t: DateTime<Utc>) -> TsTzSpanSet {
        TsTzSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::timestamptz_to_spanset(
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }

    /// Return the 64-bit hash value of a span set using a seed.
    #[doc(alias = "spanset_hash_extended")]
    pub fn hash_extended(&self, seed: impl Into<u64>) -> u64 {
        unsafe { meos_call!(meos_sys::spanset_hash_extended(self.inner(), seed.into())) }
    }

    /// Return the intersection of a span set and a set.
    ///
    /// Over each operand type `ops::Intersection` is implemented for.
    #[doc(alias = "intersection_spanset_timestamptz")]
    #[doc(alias = "intersection_spanset_set")]
    #[doc(alias = "intersection_spanset_span")]
    #[doc(alias = "intersection_spanset_spanset")]
    pub fn intersection<O: ops::Intersection<TsTzSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::intersection_of(self.inner(), other) }
    }

    /// Return true if a span set is to the left a span.
    ///
    /// Over each operand type `ops::Left` is implemented for.
    #[doc(alias = "left_spanset_span")]
    #[doc(alias = "left_spanset_spanset")]
    pub fn left<O: ops::Left<TsTzSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::left_of(self.inner(), other) }
    }

    /// Return the lower bound of a timestamptz span set.
    #[doc(alias = "tstzspanset_lower")]
    pub fn lower(&self) -> DateTime<Utc> {
        crate::utils::from_meos_timestamp(unsafe {
            meos_call!(meos_sys::tstzspanset_lower(self.inner()))
        })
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
    pub fn merge_each_n_spans(&self, elems_per_span: impl Into<i32>) -> Vec<TsTzSpan> {
        let mut count: i32 = 0;
        TsTzSpan::from_block(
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
    pub fn merge_n_spans(&self, span_count: impl Into<i32>) -> Vec<TsTzSpan> {
        let mut count: i32 = 0;
        TsTzSpan::from_block(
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
    pub fn merge_query_spans(&self, query: &TsTzSpan) -> Vec<TsTzSpan> {
        let mut count: i32 = 0;
        TsTzSpan::from_block(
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

    /// Return the difference of a span set and a set.
    ///
    /// Over each operand type `ops::Minus` is implemented for.
    #[doc(alias = "minus_spanset_timestamptz")]
    #[doc(alias = "minus_spanset_set")]
    #[doc(alias = "minus_spanset_span")]
    #[doc(alias = "minus_spanset_spanset")]
    pub fn minus<O: ops::Minus<TsTzSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::minus_of(self.inner(), other) }
    }

    /// Return the number of spans of a span set.
    #[doc(alias = "spanset_num_spans")]
    pub fn num_spans(&self) -> i32 {
        unsafe { meos_call!(meos_sys::spanset_num_spans(self.inner())) }
    }

    /// Return the number of timestamps of a span set.
    #[doc(alias = "tstzspanset_num_timestamps")]
    pub fn num_timestamps(&self) -> i32 {
        unsafe { meos_call!(meos_sys::tstzspanset_num_timestamps(self.inner())) }
    }

    /// Return true if a span set does not extend to the left of a span.
    ///
    /// Over each operand type `ops::Overafter` is implemented for.
    #[doc(alias = "overafter_spanset_timestamptz")]
    #[doc(alias = "overafter_tstzspanset_tbox")]
    #[doc(alias = "overafter_tstzspanset_stbox")]
    #[doc(alias = "overright_spanset_span")]
    #[doc(alias = "overright_spanset_spanset")]
    pub fn overafter<O: ops::Overafter<TsTzSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overafter_of(self.inner(), other) }
    }

    /// Return true if a span set does not extend to the right of a span.
    ///
    /// Over each operand type `ops::Overbefore` is implemented for.
    #[doc(alias = "overbefore_spanset_timestamptz")]
    #[doc(alias = "overbefore_tstzspanset_tbox")]
    #[doc(alias = "overbefore_tstzspanset_stbox")]
    #[doc(alias = "overleft_spanset_span")]
    #[doc(alias = "overleft_spanset_spanset")]
    pub fn overbefore<O: ops::Overbefore<TsTzSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overbefore_of(self.inner(), other) }
    }

    /// Return true if a span set and a span overlap.
    ///
    /// Over each operand type `ops::Overlaps` is implemented for.
    #[doc(alias = "overlaps_tstzspanset_tbox")]
    #[doc(alias = "overlaps_tstzspanset_stbox")]
    #[doc(alias = "overlaps_spanset_span")]
    #[doc(alias = "overlaps_spanset_spanset")]
    pub fn overlaps<O: ops::Overlaps<TsTzSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overlaps_of(self.inner(), other) }
    }

    /// Return true if a span set does not extend to the right of a span.
    ///
    /// Over each operand type `ops::Overleft` is implemented for.
    #[doc(alias = "overleft_spanset_span")]
    #[doc(alias = "overleft_spanset_spanset")]
    pub fn overleft<O: ops::Overleft<TsTzSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overleft_of(self.inner(), other) }
    }

    /// Return true if a span set does not extend to the left of a span.
    ///
    /// Over each operand type `ops::Overright` is implemented for.
    #[doc(alias = "overright_spanset_span")]
    #[doc(alias = "overright_spanset_spanset")]
    pub fn overright<O: ops::Overright<TsTzSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overright_of(self.inner(), other) }
    }

    /// Return true if a span set is to the right of a span.
    ///
    /// Over each operand type `ops::Right` is implemented for.
    #[doc(alias = "right_spanset_span")]
    #[doc(alias = "right_spanset_spanset")]
    pub fn right<O: ops::Right<TsTzSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::right_of(self.inner(), other) }
    }

    /// Return true if the box of a timestamptz span set and a spatiotemporal box are equal in the common dimensions.
    ///
    /// Over each operand type `ops::Same` is implemented for.
    #[doc(alias = "same_tstzspanset_tbox")]
    #[doc(alias = "same_tstzspanset_stbox")]
    pub fn same<O: ops::Same<TsTzSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::same_of(self.inner(), other) }
    }

    /// Return a timestamptz span set scaled by an interval.
    #[doc(alias = "tstzspanset_scale")]
    pub fn scale(&self, duration: TimeDelta) -> TsTzSpanSet {
        let duration = crate::utils::create_interval(duration);
        TsTzSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::tstzspanset_scale(
                self.inner(),
                &raw const duration
            ))
        })
    }

    /// Return a timestamptz span set shifted by an interval.
    #[doc(alias = "tstzspanset_shift")]
    pub fn shift(&self, shift: TimeDelta) -> TsTzSpanSet {
        let shift = crate::utils::create_interval(shift);
        TsTzSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::tstzspanset_shift(self.inner(), &raw const shift))
        })
    }

    /// Return a timestamptz span set shifted and scaled by two intervals.
    #[doc(alias = "tstzspanset_shift_scale")]
    pub fn shift_scale(&self, shift: TimeDelta, duration: TimeDelta) -> TsTzSpanSet {
        let shift = crate::utils::create_interval(shift);
        let duration = crate::utils::create_interval(duration);
        TsTzSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::tstzspanset_shift_scale(
                self.inner(),
                &raw const shift,
                &raw const duration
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
    pub fn span(&self) -> TsTzSpan {
        TsTzSpan::from_inner(unsafe { meos_call!(meos_sys::spanset_span(self.inner())) })
    }

    /// Return a copy of the n-th span of a span set.
    #[doc(alias = "spanset_span_n")]
    pub fn span_n(&self, i: impl Into<i32>) -> Option<TsTzSpan> {
        TsTzSpan::from_nullable(unsafe {
            meos_call!(meos_sys::spanset_span_n(self.inner(), i.into()))
        })
    }

    /// Return the array of spans of a spanset.
    #[doc(alias = "spanset_spans")]
    pub fn spans(&self) -> Vec<TsTzSpan> {
        let mut count: i32 = 0;
        TsTzSpan::from_block(
            unsafe { meos_call!(meos_sys::spanset_spans(self.inner(), &raw mut count)) },
            count,
        )
    }

    /// Return an array of N spans from a spanset obtained by merging consecutive composing spans.
    #[doc(alias = "spanset_split_each_n_spans")]
    pub fn split_each_n_spans(&self, elems_per_span: impl Into<i32>) -> Vec<TsTzSpan> {
        let mut count: i32 = 0;
        TsTzSpan::from_block(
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
    pub fn split_n_spans(&self, span_count: impl Into<i32>) -> Vec<TsTzSpan> {
        let mut count: i32 = 0;
        TsTzSpan::from_block(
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
    pub fn start_span(&self) -> TsTzSpan {
        TsTzSpan::from_inner(unsafe { meos_call!(meos_sys::spanset_start_span(self.inner())) })
    }

    /// Return the start timestamptz of a span set.
    #[doc(alias = "tstzspanset_start_timestamptz")]
    pub fn start_timestamptz(&self) -> DateTime<Utc> {
        crate::utils::from_meos_timestamp(unsafe {
            meos_call!(meos_sys::tstzspanset_start_timestamptz(self.inner()))
        })
    }

    /// Return the set of timestamps of a span set.
    #[doc(alias = "tstzspanset_timestamps")]
    pub fn timestamps(&self) -> TsTzSet {
        TsTzSet::from_inner(unsafe { meos_call!(meos_sys::tstzspanset_timestamps(self.inner())) })
    }

    /// Return in the last argument the n-th timestamptz of a span set.
    #[doc(alias = "tstzspanset_timestamptz_n")]
    pub fn timestamptz_n(&self, n: impl Into<i32>) -> Option<DateTime<Utc>> {
        let mut result: meos_sys::TimestampTz = 0;
        unsafe {
            meos_call!(meos_sys::tstzspanset_timestamptz_n(
                self.inner(),
                n.into(),
                &raw mut result
            ))
        }
        .then(|| crate::utils::from_meos_timestamp(result))
    }

    /// Convert a timestamptz span set into a date span set.
    #[doc(alias = "tstzspanset_to_datespanset")]
    pub fn to_datespanset(&self) -> DateSpanSet {
        DateSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::tstzspanset_to_datespanset(self.inner()))
        })
    }

    /// Convert a timestamptz span set into a spatiotemporal box.
    #[doc(alias = "tstzspanset_to_stbox")]
    pub fn to_stbox(&self) -> STBox {
        STBox::from_inner(unsafe { meos_call!(meos_sys::tstzspanset_to_stbox(self.inner())) })
    }

    /// Convert a number span set into a temporal box.
    #[doc(alias = "spanset_to_tbox")]
    pub fn to_tbox(&self) -> TBox {
        TBox::from_inner(unsafe { meos_call!(meos_sys::spanset_to_tbox(self.inner())) })
    }

    /// Return a timestamptz span set with the precision set to a time bin.
    #[doc(alias = "tstzspanset_tprecision")]
    pub fn tprecision(&self, duration: TimeDelta, torigin: DateTime<Utc>) -> TsTzSpanSet {
        let duration = crate::utils::create_interval(duration);
        TsTzSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::tstzspanset_tprecision(
                self.inner(),
                &raw const duration,
                crate::utils::to_meos_timestamp(&torigin)
            ))
        })
    }

    /// Return the union of a span set and a set.
    ///
    /// Over each operand type `ops::Union` is implemented for.
    #[doc(alias = "union_spanset_timestamptz")]
    #[doc(alias = "union_spanset_set")]
    #[doc(alias = "union_spanset_span")]
    #[doc(alias = "union_spanset_spanset")]
    pub fn union<O: ops::Union<TsTzSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::union_of(self.inner(), other) }
    }

    /// Return the upper bound of a timestamptz span set.
    #[doc(alias = "tstzspanset_upper")]
    pub fn upper(&self) -> DateTime<Utc> {
        crate::utils::from_meos_timestamp(unsafe {
            meos_call!(meos_sys::tstzspanset_upper(self.inner()))
        })
    }

    /// Return true if the upper bound of a span set is inclusive.
    #[doc(alias = "spanset_upper_inc")]
    pub fn upper_inc(&self) -> bool {
        unsafe { meos_call!(meos_sys::spanset_upper_inc(self.inner())) }
    }
}

impl Clone for TsTzSpanSet {
    fn clone(&self) -> Self {
        Self::from_inner(unsafe { meos_call!(meos_sys::spanset_copy(self.inner())) })
    }
}

impl PartialEq for TsTzSpanSet {
    fn eq(&self, other: &Self) -> bool {
        unsafe { meos_call!(meos_sys::spanset_eq(self.inner(), other.inner())) }
    }
}

impl Eq for TsTzSpanSet {}

impl PartialOrd for TsTzSpanSet {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(Ord::cmp(self, other))
    }
}

impl Ord for TsTzSpanSet {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe { meos_call!(meos_sys::spanset_cmp(self.inner(), other.inner())) }.cmp(&0)
    }
}

impl Hash for TsTzSpanSet {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u32(unsafe { meos_call!(meos_sys::spanset_hash(self.inner())) });
    }
}

impl std::fmt::Display for TsTzSpanSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        crate::utils::write_meos_text(f, |digits, size| unsafe {
            meos_sys::spanset_out(self.inner(), digits, size)
        })
    }
}

impl std::fmt::Debug for TsTzSpanSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}
