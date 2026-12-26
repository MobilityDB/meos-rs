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

use super::{ops, DateSet, DateSpanSet, TsTzSpan};
use crate::ParseError;
use chrono::{NaiveDate, TimeDelta};
use std::{ffi::c_void, hash::Hash, hash::Hasher, ptr};

/// A DateSpan of MEOS: the `Span` it owns, released when dropped.
pub struct DateSpan {
    inner: ptr::NonNull<meos_sys::Span>,
}

// SAFETY: one block MEOS allocated, with no reference to the thread that made it.
unsafe impl Send for DateSpan {}

impl Drop for DateSpan {
    fn drop(&mut self) {
        unsafe { meos_sys::meos_free(self.inner.as_ptr().cast::<c_void>()) }
    }
}

impl DateSpan {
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

    /// Return the bins of a date span.
    #[doc(alias = "datespan_bins")]
    fn bins(&self, duration: TimeDelta, torigin: NaiveDate, border_inc: impl Into<bool>) -> Vec<DateSpan> = datespan_bins(self.inner(), duration, torigin, Into::<bool>::into(border_inc), &raw mut count) [block count];

    /// Return the duration of a date span as an interval.
    #[doc(alias = "datespan_duration")]
    fn duration(&self) -> TimeDelta = datespan_duration(self.inner());

    /// Return a span from its Well-Known Binary (WKB) representation.
    #[doc(alias = "span_from_wkb")]
    fn from_binary(wkb: &[u8]) -> Result<DateSpan, ParseError> = span_from_wkb(wkb, wkb.len()) [read];

    /// Convert a date into a span.
    #[doc(alias = "date_to_span")]
    fn from_date(d: NaiveDate) -> DateSpan = date_to_span(d);

    /// Return a span from its ASCII hex-encoded Well-Known Binary (WKB) representation.
    #[doc(alias = "span_from_hexwkb")]
    fn from_hexwkb(hexwkb: &str) -> Result<DateSpan, ParseError> = span_from_hexwkb(hexwkb) [read hexwkb];

    /// Return a date span from its Well-Known Text (WKT) representation.
    #[doc(alias = "datespan_in")]
    fn from_text(str: &str) -> Result<DateSpan, ParseError> = datespan_in(str) [read str];

    /// Return the bin that contains a date.
    #[doc(alias = "datespan_get_bin")]
    fn get_bin(d: NaiveDate, duration: TimeDelta, torigin: NaiveDate) -> DateSpan = datespan_get_bin(d, duration, torigin);

    /// Return the 64-bit hash of a span using a seed.
    #[doc(alias = "span_hash_extended")]
    fn hash_extended(&self, seed: impl Into<u64>) -> u64 = span_hash_extended(self.inner(), Into::<u64>::into(seed));

    /// Return the lower bound of a date span.
    #[doc(alias = "datespan_lower")]
    fn lower(&self) -> NaiveDate = datespan_lower(self.inner());

    /// Return true if the lower bound of a span is inclusive.
    #[doc(alias = "span_lower_inc")]
    fn lower_inc(&self) -> bool = span_lower_inc(self.inner());

    /// Return a date span from the bounds.
    #[doc(alias = "datespan_make")]
    fn make(lower: NaiveDate, upper: NaiveDate, lower_inc: impl Into<bool>, upper_inc: impl Into<bool>) -> DateSpan = datespan_make(lower, upper, Into::<bool>::into(lower_inc), Into::<bool>::into(upper_inc));

    /// Return a date span scaled to a width in days.
    #[doc(alias = "datespan_scale")]
    fn scale(&self, width: impl Into<i32>) -> DateSpan = datespan_scale(self.inner(), Into::<i32>::into(width));

    /// Return a date span shifted by a number of days.
    #[doc(alias = "datespan_shift")]
    fn shift(&self, shift: impl Into<i32>) -> DateSpan = datespan_shift(self.inner(), Into::<i32>::into(shift));

    /// Return a date span shifted by a number of days and scaled to a width in days.
    #[doc(alias = "datespan_shift_scale")]
    fn shift_scale(&self, shift: impl Into<i32>, width: impl Into<i32>) -> DateSpan = datespan_shift_scale(self.inner(), Into::<i32>::into(shift), Into::<i32>::into(width));

    /// Return the sort key of a span, the bytes whose unsigned byte order is the order of #span_cmp and whose byte equality is #span_eq.
    #[doc(alias = "span_sortkey")]
    fn sortkey(&self) -> Vec<u8> = span_sortkey(self.inner(), &raw mut size_out) [sized size_out];

    /// Convert a span into a span set.
    #[doc(alias = "span_to_spanset")]
    fn to_spanset(&self) -> DateSpanSet = span_to_spanset(self.inner());

    /// Convert a date span into a timestamptz span.
    #[doc(alias = "datespan_to_tstzspan")]
    fn to_tstzspan(&self) -> TsTzSpan = datespan_to_tstzspan(self.inner());

    /// Return the upper bound of a date span.
    #[doc(alias = "datespan_upper")]
    fn upper(&self) -> NaiveDate = datespan_upper(self.inner());

    /// Return true if the upper bound of a span is inclusive.
    #[doc(alias = "span_upper_inc")]
    fn upper_inc(&self) -> bool = span_upper_inc(self.inner());

    /// Return the dates of a date span that fall on the given days of the week.
    #[doc(alias = "datespan_weekdays")]
    fn weekdays(&self, weekdays: impl Into<i32>) -> Option<DateSet> = datespan_weekdays(self.inner(), Into::<i32>::into(weekdays));
    }

    /// Return true if a span and a date are adjacent.
    ///
    /// Over each operand type `ops::Adjacent` is implemented for.
    #[doc(alias = "adjacent_span_date")]
    #[doc(alias = "adjacent_span_span")]
    #[doc(alias = "adjacent_span_spanset")]
    pub fn adjacent<O: ops::Adjacent<DateSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::adjacent_of(self.inner(), other) }
    }

    /// Return true if a span is after a date.
    ///
    /// Over each operand type `ops::After` is implemented for.
    #[doc(alias = "after_span_date")]
    #[doc(alias = "right_span_span")]
    #[doc(alias = "right_span_spanset")]
    pub fn after<O: ops::After<DateSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::after_of(self.inner(), other) }
    }

    /// Return true if a span is before a date.
    ///
    /// Over each operand type `ops::Before` is implemented for.
    #[doc(alias = "before_span_date")]
    #[doc(alias = "left_span_span")]
    #[doc(alias = "left_span_spanset")]
    pub fn before<O: ops::Before<DateSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::before_of(self.inner(), other) }
    }

    /// Return true if a span is contained in a span set.
    ///
    /// Over each operand type `ops::Contained` is implemented for.
    #[doc(alias = "contained_span_span")]
    #[doc(alias = "contained_span_spanset")]
    pub fn contained<O: ops::Contained<DateSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::contained_of(self.inner(), other) }
    }

    /// Return true if a span contains a date.
    ///
    /// Over each operand type `ops::Contains` is implemented for.
    #[doc(alias = "contains_span_date")]
    #[doc(alias = "contains_span_span")]
    #[doc(alias = "contains_span_spanset")]
    pub fn contains<O: ops::Contains<DateSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::contains_of(self.inner(), other) }
    }

    /// Return the distance between two date spans.
    ///
    /// Over each operand type `ops::Distance` is implemented for.
    #[doc(alias = "distance_datespan_datespan")]
    #[doc(alias = "distance_span_date")]
    pub fn distance<O: ops::Distance<DateSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::distance_of(self.inner(), other) }
    }

    /// Return the intersection of a span and a date.
    ///
    /// Over each operand type `ops::Intersection` is implemented for.
    #[doc(alias = "intersection_span_date")]
    #[doc(alias = "intersection_span_set")]
    #[doc(alias = "intersection_span_span")]
    #[doc(alias = "intersection_span_spanset")]
    pub fn intersection<O: ops::Intersection<DateSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::intersection_of(self.inner(), other) }
    }

    /// Return true if a span is before a span set.
    ///
    /// Over each operand type `ops::Left` is implemented for.
    #[doc(alias = "left_span_span")]
    #[doc(alias = "left_span_spanset")]
    pub fn left<O: ops::Left<DateSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::left_of(self.inner(), other) }
    }

    /// Return the difference of a span and a date.
    ///
    /// Over each operand type `ops::Minus` is implemented for.
    #[doc(alias = "minus_span_date")]
    #[doc(alias = "minus_span_set")]
    #[doc(alias = "minus_span_span")]
    #[doc(alias = "minus_span_spanset")]
    pub fn minus<O: ops::Minus<DateSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::minus_of(self.inner(), other) }
    }

    /// Return true if a span does not extend to the left of a span set.
    ///
    /// Over each operand type `ops::Overafter` is implemented for.
    #[doc(alias = "overafter_span_date")]
    #[doc(alias = "overright_span_span")]
    #[doc(alias = "overright_span_spanset")]
    pub fn overafter<O: ops::Overafter<DateSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overafter_of(self.inner(), other) }
    }

    /// Return true if a span does not extend to the right of a span set.
    ///
    /// Over each operand type `ops::Overbefore` is implemented for.
    #[doc(alias = "overbefore_span_date")]
    #[doc(alias = "overleft_span_span")]
    #[doc(alias = "overleft_span_spanset")]
    pub fn overbefore<O: ops::Overbefore<DateSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overbefore_of(self.inner(), other) }
    }

    /// Return true if a span and a span set overlap.
    ///
    /// Over each operand type `ops::Overlaps` is implemented for.
    #[doc(alias = "overlaps_span_span")]
    #[doc(alias = "overlaps_span_spanset")]
    pub fn overlaps<O: ops::Overlaps<DateSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overlaps_of(self.inner(), other) }
    }

    /// Return true if a span does not extend to the right of a span set.
    ///
    /// Over each operand type `ops::Overleft` is implemented for.
    #[doc(alias = "overleft_span_span")]
    #[doc(alias = "overleft_span_spanset")]
    pub fn overleft<O: ops::Overleft<DateSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overleft_of(self.inner(), other) }
    }

    /// Return true if a span does not extend to the left of a span set.
    ///
    /// Over each operand type `ops::Overright` is implemented for.
    #[doc(alias = "overright_span_span")]
    #[doc(alias = "overright_span_spanset")]
    pub fn overright<O: ops::Overright<DateSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overright_of(self.inner(), other) }
    }

    /// Return true if a span is to the right of a span set.
    ///
    /// Over each operand type `ops::Right` is implemented for.
    #[doc(alias = "right_span_span")]
    #[doc(alias = "right_span_spanset")]
    pub fn right<O: ops::Right<DateSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::right_of(self.inner(), other) }
    }

    /// Return the union of a span and a date.
    ///
    /// Over each operand type `ops::Union` is implemented for.
    #[doc(alias = "union_span_date")]
    #[doc(alias = "union_span_set")]
    #[doc(alias = "union_span_span")]
    #[doc(alias = "union_span_spanset")]
    pub fn union<O: ops::Union<DateSpan>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::union_of(self.inner(), other) }
    }
}

impl crate::call::FromPtr for DateSpan {
    type C = meos_sys::Span;
    fn from_ptr(ptr: *mut meos_sys::Span) -> Self {
        Self::from_inner(ptr)
    }
}

impl Clone for DateSpan {
    fn clone(&self) -> Self {
        Self::from_inner(unsafe { meos_call!(meos_sys::span_copy(self.inner())) })
    }
}

impl PartialEq for DateSpan {
    fn eq(&self, other: &Self) -> bool {
        unsafe { meos_call!(meos_sys::span_eq(self.inner(), other.inner())) }
    }
}

impl Eq for DateSpan {}

impl PartialOrd for DateSpan {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(Ord::cmp(self, other))
    }
}

impl Ord for DateSpan {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe { meos_call!(meos_sys::span_cmp(self.inner(), other.inner())) }.cmp(&0)
    }
}

impl Hash for DateSpan {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u32(unsafe { meos_call!(meos_sys::span_hash(self.inner())) });
    }
}

impl std::fmt::Display for DateSpan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        crate::utils::write_meos_text(f, |digits, size| unsafe {
            meos_sys::span_out(self.inner(), digits, size)
        })
    }
}

impl std::fmt::Debug for DateSpan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}
impl DateSpan {
    /// The values of a block of `count` Spans MEOS allocated, each copied out and the block released.
    pub(crate) fn from_block(block: *mut meos_sys::Span, count: i32) -> Vec<Self> {
        let values = (0..usize::try_from(count).unwrap_or(0))
            .map(|i| Self::from_inner(unsafe { meos_call!(meos_sys::span_copy(block.add(i))) }))
            .collect();
        unsafe { meos_sys::meos_free(block.cast::<c_void>()) };
        values
    }
}

impl crate::call::FromBlock for DateSpan {
    type C = meos_sys::Span;
    fn read_block(block: *mut meos_sys::Span, count: i32) -> Vec<Self> {
        Self::from_block(block, count)
    }
}
