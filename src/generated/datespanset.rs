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

use super::{ops, DateSet, DateSpan, TsTzSpanSet};
use crate::ParseError;
use chrono::{NaiveDate, TimeDelta};
use std::{ffi::c_void, hash::Hash, hash::Hasher, ptr};

/// A DateSpanSet of MEOS: the `SpanSet` it owns, released when dropped.
pub struct DateSpanSet {
    inner: ptr::NonNull<meos_sys::SpanSet>,
}

// SAFETY: one block MEOS allocated, with no reference to the thread that made it.
unsafe impl Send for DateSpanSet {}

impl Drop for DateSpanSet {
    fn drop(&mut self) {
        unsafe { meos_sys::meos_free(self.inner.as_ptr().cast::<c_void>()) }
    }
}

impl DateSpanSet {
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

    /// Return true if a span set and a date are adjacent.
    ///
    /// Over each operand type `ops::Adjacent` is implemented for.
    #[doc(alias = "adjacent_spanset_date")]
    #[doc(alias = "adjacent_spanset_span")]
    #[doc(alias = "adjacent_spanset_spanset")]
    pub fn adjacent<O: ops::Adjacent<DateSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::adjacent_of(self.inner(), other) }
    }

    /// Return true if a span set is after a date.
    ///
    /// Over each operand type `ops::After` is implemented for.
    #[doc(alias = "after_spanset_date")]
    #[doc(alias = "right_spanset_span")]
    #[doc(alias = "right_spanset_spanset")]
    pub fn after<O: ops::After<DateSpanSet>>(&self, other: O) -> O::Output {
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

    /// Return true if a span set is before a date.
    ///
    /// Over each operand type `ops::Before` is implemented for.
    #[doc(alias = "before_spanset_date")]
    #[doc(alias = "left_spanset_span")]
    #[doc(alias = "left_spanset_spanset")]
    pub fn before<O: ops::Before<DateSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::before_of(self.inner(), other) }
    }

    /// Return the bins of a date span set.
    #[doc(alias = "datespanset_bins")]
    pub fn bins(
        &self,
        duration: TimeDelta,
        torigin: NaiveDate,
        border_inc: impl Into<bool>,
    ) -> Vec<DateSpan> {
        let duration = crate::utils::create_interval(duration);
        let mut count: i32 = 0;
        DateSpan::from_block(
            unsafe {
                meos_call!(meos_sys::datespanset_bins(
                    self.inner(),
                    &raw const duration,
                    crate::utils::to_meos_date(torigin),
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
    #[doc(alias = "contained_spanset_span")]
    #[doc(alias = "contained_spanset_spanset")]
    pub fn contained<O: ops::Contained<DateSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::contained_of(self.inner(), other) }
    }

    /// Return true if a span set contains a date.
    ///
    /// Over each operand type `ops::Contains` is implemented for.
    #[doc(alias = "contains_spanset_date")]
    #[doc(alias = "contains_spanset_span")]
    #[doc(alias = "contains_spanset_spanset")]
    pub fn contains<O: ops::Contains<DateSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::contains_of(self.inner(), other) }
    }

    /// Return in the last argument the n-th date of a date span set.
    #[doc(alias = "datespanset_date_n")]
    pub fn date_n(&self, n: impl Into<i32>) -> Option<NaiveDate> {
        let mut result: meos_sys::DateADT = 0;
        unsafe {
            meos_call!(meos_sys::datespanset_date_n(
                self.inner(),
                n.into(),
                &raw mut result
            ))
        }
        .then(|| crate::utils::from_meos_date(result))
    }

    /// Return the set of dates of a span set.
    #[doc(alias = "datespanset_dates")]
    pub fn dates(&self) -> DateSet {
        DateSet::from_inner(unsafe { meos_call!(meos_sys::datespanset_dates(self.inner())) })
    }

    /// Return the distance in days between a date span set and a span.
    ///
    /// Over each operand type `ops::Distance` is implemented for.
    #[doc(alias = "distance_datespanset_datespan")]
    #[doc(alias = "distance_datespanset_datespanset")]
    #[doc(alias = "distance_spanset_date")]
    pub fn distance<O: ops::Distance<DateSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::distance_of(self.inner(), other) }
    }

    /// Return the duration of a date span set.
    #[doc(alias = "datespanset_duration")]
    pub fn duration(&self, boundspan: impl Into<bool>) -> TimeDelta {
        crate::utils::from_owned_interval(unsafe {
            meos_call!(meos_sys::datespanset_duration(
                self.inner(),
                boundspan.into()
            ))
        })
    }

    /// Return the end date of a span set.
    #[doc(alias = "datespanset_end_date")]
    pub fn end_date(&self) -> NaiveDate {
        crate::utils::from_meos_date(unsafe {
            meos_call!(meos_sys::datespanset_end_date(self.inner()))
        })
    }

    /// Return a copy of the end span of a span set.
    #[doc(alias = "spanset_end_span")]
    pub fn end_span(&self) -> DateSpan {
        DateSpan::from_inner(unsafe { meos_call!(meos_sys::spanset_end_span(self.inner())) })
    }

    /// Return a span set from its Well-Known Binary (WKB) representation.
    #[doc(alias = "spanset_from_wkb")]
    pub fn from_binary(wkb: &[u8]) -> Result<DateSpanSet, ParseError> {
        crate::read_with(|| unsafe { meos_sys::spanset_from_wkb(wkb.as_ptr(), wkb.len()) })
            .map(DateSpanSet::from_inner)
    }

    /// Convert a date into a span set.
    #[doc(alias = "date_to_spanset")]
    pub fn from_date(d: NaiveDate) -> DateSpanSet {
        DateSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::date_to_spanset(crate::utils::to_meos_date(d)))
        })
    }

    /// Return a span set from its ASCII hex-encoded Well-Known Binary (WKB) representation.
    #[doc(alias = "spanset_from_hexwkb")]
    pub fn from_hexwkb(hexwkb: &str) -> Result<DateSpanSet, ParseError> {
        crate::read_text(hexwkb, |text| unsafe {
            meos_sys::spanset_from_hexwkb(text)
        })
        .map(DateSpanSet::from_inner)
    }

    /// Return a date set from its Well-Known Text (WKT) representation.
    #[doc(alias = "datespanset_in")]
    pub fn from_text(str: &str) -> Result<DateSpanSet, ParseError> {
        crate::read_text(str, |text| unsafe { meos_sys::datespanset_in(text) })
            .map(DateSpanSet::from_inner)
    }

    /// Return the 64-bit hash value of a span set using a seed.
    #[doc(alias = "spanset_hash_extended")]
    pub fn hash_extended(&self, seed: impl Into<u64>) -> u64 {
        unsafe { meos_call!(meos_sys::spanset_hash_extended(self.inner(), seed.into())) }
    }

    /// Return the intersection of a span set and a date.
    ///
    /// Over each operand type `ops::Intersection` is implemented for.
    #[doc(alias = "intersection_spanset_date")]
    #[doc(alias = "intersection_spanset_set")]
    #[doc(alias = "intersection_spanset_span")]
    #[doc(alias = "intersection_spanset_spanset")]
    pub fn intersection<O: ops::Intersection<DateSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::intersection_of(self.inner(), other) }
    }

    /// Return true if a span set is to the left a span.
    ///
    /// Over each operand type `ops::Left` is implemented for.
    #[doc(alias = "left_spanset_span")]
    #[doc(alias = "left_spanset_spanset")]
    pub fn left<O: ops::Left<DateSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::left_of(self.inner(), other) }
    }

    /// Return the lower bound of a date span set.
    #[doc(alias = "datespanset_lower")]
    pub fn lower(&self) -> NaiveDate {
        crate::utils::from_meos_date(unsafe {
            meos_call!(meos_sys::datespanset_lower(self.inner()))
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
    pub fn merge_each_n_spans(&self, elems_per_span: impl Into<i32>) -> Vec<DateSpan> {
        let mut count: i32 = 0;
        DateSpan::from_block(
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
    pub fn merge_n_spans(&self, span_count: impl Into<i32>) -> Vec<DateSpan> {
        let mut count: i32 = 0;
        DateSpan::from_block(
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
    pub fn merge_query_spans(&self, query: &DateSpan) -> Vec<DateSpan> {
        let mut count: i32 = 0;
        DateSpan::from_block(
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

    /// Return the difference of a span set and a date.
    ///
    /// Over each operand type `ops::Minus` is implemented for.
    #[doc(alias = "minus_spanset_date")]
    #[doc(alias = "minus_spanset_set")]
    #[doc(alias = "minus_spanset_span")]
    #[doc(alias = "minus_spanset_spanset")]
    pub fn minus<O: ops::Minus<DateSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::minus_of(self.inner(), other) }
    }

    /// Return the number of dates of a span set.
    #[doc(alias = "datespanset_num_dates")]
    pub fn num_dates(&self) -> i32 {
        unsafe { meos_call!(meos_sys::datespanset_num_dates(self.inner())) }
    }

    /// Return the number of spans of a span set.
    #[doc(alias = "spanset_num_spans")]
    pub fn num_spans(&self) -> i32 {
        unsafe { meos_call!(meos_sys::spanset_num_spans(self.inner())) }
    }

    /// Return true if a span set does not extend to the left of a span.
    ///
    /// Over each operand type `ops::Overafter` is implemented for.
    #[doc(alias = "overafter_spanset_date")]
    #[doc(alias = "overright_spanset_span")]
    #[doc(alias = "overright_spanset_spanset")]
    pub fn overafter<O: ops::Overafter<DateSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overafter_of(self.inner(), other) }
    }

    /// Return true if a span set does not extend to the right of a span.
    ///
    /// Over each operand type `ops::Overbefore` is implemented for.
    #[doc(alias = "overbefore_spanset_date")]
    #[doc(alias = "overleft_spanset_span")]
    #[doc(alias = "overleft_spanset_spanset")]
    pub fn overbefore<O: ops::Overbefore<DateSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overbefore_of(self.inner(), other) }
    }

    /// Return true if a span set and a span overlap.
    ///
    /// Over each operand type `ops::Overlaps` is implemented for.
    #[doc(alias = "overlaps_spanset_span")]
    #[doc(alias = "overlaps_spanset_spanset")]
    pub fn overlaps<O: ops::Overlaps<DateSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overlaps_of(self.inner(), other) }
    }

    /// Return true if a span set does not extend to the right of a span.
    ///
    /// Over each operand type `ops::Overleft` is implemented for.
    #[doc(alias = "overleft_spanset_span")]
    #[doc(alias = "overleft_spanset_spanset")]
    pub fn overleft<O: ops::Overleft<DateSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overleft_of(self.inner(), other) }
    }

    /// Return true if a span set does not extend to the left of a span.
    ///
    /// Over each operand type `ops::Overright` is implemented for.
    #[doc(alias = "overright_spanset_span")]
    #[doc(alias = "overright_spanset_spanset")]
    pub fn overright<O: ops::Overright<DateSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overright_of(self.inner(), other) }
    }

    /// Return true if a span set is to the right of a span.
    ///
    /// Over each operand type `ops::Right` is implemented for.
    #[doc(alias = "right_spanset_span")]
    #[doc(alias = "right_spanset_spanset")]
    pub fn right<O: ops::Right<DateSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::right_of(self.inner(), other) }
    }

    /// Return a date span set scaled to a width in days.
    #[doc(alias = "datespanset_scale")]
    pub fn scale(&self, width: impl Into<i32>) -> DateSpanSet {
        DateSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::datespanset_scale(self.inner(), width.into()))
        })
    }

    /// Return a date span set shifted by a number of days.
    #[doc(alias = "datespanset_shift")]
    pub fn shift(&self, shift: impl Into<i32>) -> DateSpanSet {
        DateSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::datespanset_shift(self.inner(), shift.into()))
        })
    }

    /// Return a date span set shifted by a number of days and scaled to a width in days.
    #[doc(alias = "datespanset_shift_scale")]
    pub fn shift_scale(&self, shift: impl Into<i32>, width: impl Into<i32>) -> DateSpanSet {
        DateSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::datespanset_shift_scale(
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
    pub fn span(&self) -> DateSpan {
        DateSpan::from_inner(unsafe { meos_call!(meos_sys::spanset_span(self.inner())) })
    }

    /// Return a copy of the n-th span of a span set.
    #[doc(alias = "spanset_span_n")]
    pub fn span_n(&self, i: impl Into<i32>) -> Option<DateSpan> {
        DateSpan::from_nullable(unsafe {
            meos_call!(meos_sys::spanset_span_n(self.inner(), i.into()))
        })
    }

    /// Return the array of spans of a spanset.
    #[doc(alias = "spanset_spans")]
    pub fn spans(&self) -> Vec<DateSpan> {
        let mut count: i32 = 0;
        DateSpan::from_block(
            unsafe { meos_call!(meos_sys::spanset_spans(self.inner(), &raw mut count)) },
            count,
        )
    }

    /// Return an array of N spans from a spanset obtained by merging consecutive composing spans.
    #[doc(alias = "spanset_split_each_n_spans")]
    pub fn split_each_n_spans(&self, elems_per_span: impl Into<i32>) -> Vec<DateSpan> {
        let mut count: i32 = 0;
        DateSpan::from_block(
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
    pub fn split_n_spans(&self, span_count: impl Into<i32>) -> Vec<DateSpan> {
        let mut count: i32 = 0;
        DateSpan::from_block(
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

    /// Return the start date of a span set.
    #[doc(alias = "datespanset_start_date")]
    pub fn start_date(&self) -> NaiveDate {
        crate::utils::from_meos_date(unsafe {
            meos_call!(meos_sys::datespanset_start_date(self.inner()))
        })
    }

    /// Return a copy to the the start span of a span set.
    #[doc(alias = "spanset_start_span")]
    pub fn start_span(&self) -> DateSpan {
        DateSpan::from_inner(unsafe { meos_call!(meos_sys::spanset_start_span(self.inner())) })
    }

    /// Convert a date span set into a timestamptz span set.
    #[doc(alias = "datespanset_to_tstzspanset")]
    pub fn to_tstzspanset(&self) -> TsTzSpanSet {
        TsTzSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::datespanset_to_tstzspanset(self.inner()))
        })
    }

    /// Return the union of a span set and a date.
    ///
    /// Over each operand type `ops::Union` is implemented for.
    #[doc(alias = "union_spanset_date")]
    #[doc(alias = "union_spanset_set")]
    #[doc(alias = "union_spanset_span")]
    #[doc(alias = "union_spanset_spanset")]
    pub fn union<O: ops::Union<DateSpanSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::union_of(self.inner(), other) }
    }

    /// Return the upper bound of a date span set.
    #[doc(alias = "datespanset_upper")]
    pub fn upper(&self) -> NaiveDate {
        crate::utils::from_meos_date(unsafe {
            meos_call!(meos_sys::datespanset_upper(self.inner()))
        })
    }

    /// Return true if the upper bound of a span set is inclusive.
    #[doc(alias = "spanset_upper_inc")]
    pub fn upper_inc(&self) -> bool {
        unsafe { meos_call!(meos_sys::spanset_upper_inc(self.inner())) }
    }
}

impl Clone for DateSpanSet {
    fn clone(&self) -> Self {
        Self::from_inner(unsafe { meos_call!(meos_sys::spanset_copy(self.inner())) })
    }
}

impl PartialEq for DateSpanSet {
    fn eq(&self, other: &Self) -> bool {
        unsafe { meos_call!(meos_sys::spanset_eq(self.inner(), other.inner())) }
    }
}

impl Eq for DateSpanSet {}

impl PartialOrd for DateSpanSet {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(Ord::cmp(self, other))
    }
}

impl Ord for DateSpanSet {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe { meos_call!(meos_sys::spanset_cmp(self.inner(), other.inner())) }.cmp(&0)
    }
}

impl Hash for DateSpanSet {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u32(unsafe { meos_call!(meos_sys::spanset_hash(self.inner())) });
    }
}

impl std::fmt::Display for DateSpanSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        crate::utils::write_meos_text(f, |digits, size| unsafe {
            meos_sys::spanset_out(self.inner(), digits, size)
        })
    }
}

impl std::fmt::Debug for DateSpanSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}
