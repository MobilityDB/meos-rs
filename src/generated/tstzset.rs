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

use super::{ops, DateSet, STBox, TBox, TsTzSpan, TsTzSpanSet};
use crate::ParseError;
use chrono::{DateTime, TimeDelta, Utc};
use std::{ffi::c_void, hash::Hash, hash::Hasher, ptr};

/// A TsTzSet of MEOS: the `Set` it owns, released when dropped.
pub struct TsTzSet {
    inner: ptr::NonNull<meos_sys::Set>,
}

// SAFETY: one block MEOS allocated, with no reference to the thread that made it.
unsafe impl Send for TsTzSet {}

impl Drop for TsTzSet {
    fn drop(&mut self) {
        unsafe { meos_sys::meos_free(self.inner.as_ptr().cast::<c_void>()) }
    }
}

impl TsTzSet {
    /// The `Set` the value owns.
    pub fn inner(&self) -> *const meos_sys::Set {
        self.inner.as_ptr()
    }

    /// The value owning `inner`, a `Set` MEOS allocated.
    ///
    /// # Panics
    /// On a null pointer.
    pub fn from_inner(inner: *mut meos_sys::Set) -> Self {
        Self {
            inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        }
    }

    /// The value owning `inner`, or `None` where MEOS answers no Set.
    pub fn from_nullable(inner: *mut meos_sys::Set) -> Option<Self> {
        ptr::NonNull::new(inner).map(|inner| Self { inner })
    }

    methods! {

    /// Return the Well-Known Binary (WKB) representation of a set.
    #[doc(alias = "set_as_wkb")]
    fn as_binary(&self, variant: impl Into<u8>) -> Vec<u8> = set_as_wkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

    /// Return the ASCII hex-encoded Well-Known Binary (HexWKB) representation of a set.
    #[doc(alias = "set_as_hexwkb")]
    fn as_hexwkb(&self, variant: impl Into<u8>) -> String = set_as_hexwkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

    /// Return the Well-Known Text (WKT) representation of a set, the output of every set type, as #set_as_wkb writes its Well-Known Binary.
    #[doc(alias = "set_out")]
    fn as_text(&self) -> String = set_out(self.inner(), 15, &raw mut size_out) [sized size_out];

    /// Return true if the first set is contained in the second one.
    #[doc(alias = "contained_set_set")]
    fn contained(&self, s2: &TsTzSet) -> bool = contained_set_set(self.inner(), s2.inner());

    /// Return the end value of a timestamptz set.
    #[doc(alias = "tstzset_end_value")]
    fn end_value(&self) -> DateTime<Utc> = tstzset_end_value(self.inner());

    /// Return a set from its Well-Known Binary (WKB) representation.
    #[doc(alias = "set_from_wkb")]
    fn from_binary(wkb: &[u8]) -> Result<TsTzSet, ParseError> = set_from_wkb(wkb, wkb.len()) [read];

    /// Return a set from its ASCII hex-encoded Well-Known Binary (WKB) representation.
    #[doc(alias = "set_from_hexwkb")]
    fn from_hexwkb(hexwkb: &str) -> Result<TsTzSet, ParseError> = set_from_hexwkb(hexwkb) [read hexwkb];

    /// Return a set from its Well-Known Text (WKT) representation.
    #[doc(alias = "tstzset_in")]
    fn from_text(str: &str) -> Result<TsTzSet, ParseError> = tstzset_in(str) [read str];

    /// Convert a timestamptz into a set.
    #[doc(alias = "timestamptz_to_set")]
    fn from_timestamptz(t: DateTime<Utc>) -> TsTzSet = timestamptz_to_set(t);

    /// Return the 64-bit hash of a set using a seed.
    #[doc(alias = "set_hash_extended")]
    fn hash_extended(&self, seed: impl Into<u64>) -> u64 = set_hash_extended(self.inner(), Into::<u64>::into(seed));

    /// Return true if the first set is to the left of the second one.
    #[doc(alias = "left_set_set")]
    fn left(&self, s2: &TsTzSet) -> bool = left_set_set(self.inner(), s2.inner());

    /// Return a timestamptz set from an array of values.
    #[doc(alias = "tstzset_make")]
    fn make(values: &[DateTime<Utc>]) -> TsTzSet = tstzset_make(values, values.len());

    /// Return the size in bytes of a set.
    #[doc(alias = "set_mem_size")]
    fn mem_size(&self) -> i32 = set_mem_size(self.inner());

    /// Return an array of spans obtained by merging the boxes of the consecutive elements of a set, each time the consecutive pair whose union adds the least size to theirs, until a box holds on average a number of them.
    #[doc(alias = "set_merge_each_n_spans")]
    fn merge_each_n_spans(&self, elems_per_span: impl Into<i32>) -> Vec<TsTzSpan> = set_merge_each_n_spans(self.inner(), Into::<i32>::into(elems_per_span), &raw mut count) [block count];

    /// Return an array of N spans obtained by merging the boxes of the consecutive elements of a set, each time the consecutive pair whose union adds the least size to theirs.
    #[doc(alias = "set_merge_n_spans")]
    fn merge_n_spans(&self, span_count: impl Into<i32>) -> Vec<TsTzSpan> = set_merge_n_spans(self.inner(), Into::<i32>::into(span_count), &raw mut count) [block count];

    /// Return an array of spans obtained by merging the boxes of the consecutive elements of a set into those a query of the width of a query span is expected to read least.
    #[doc(alias = "set_merge_query_spans")]
    fn merge_query_spans(&self, query: &TsTzSpan) -> Vec<TsTzSpan> = set_merge_query_spans(self.inner(), query.inner(), &raw mut count) [block count];

    /// Return the number of values of a set.
    #[doc(alias = "set_num_values")]
    fn num_values(&self) -> i32 = set_num_values(self.inner());

    /// Return true if two sets overlap.
    #[doc(alias = "overlaps_set_set")]
    fn overlaps(&self, s2: &TsTzSet) -> bool = overlaps_set_set(self.inner(), s2.inner());

    /// Return true if the first set does not extend to the right of the second one.
    #[doc(alias = "overleft_set_set")]
    fn overleft(&self, s2: &TsTzSet) -> bool = overleft_set_set(self.inner(), s2.inner());

    /// Return true if the first set does not extend to the left of the second one.
    #[doc(alias = "overright_set_set")]
    fn overright(&self, s2: &TsTzSet) -> bool = overright_set_set(self.inner(), s2.inner());

    /// Return true if the first set is to the right of the second one.
    #[doc(alias = "right_set_set")]
    fn right(&self, s2: &TsTzSet) -> bool = right_set_set(self.inner(), s2.inner());

    /// Return a set with the precision of the values set to a number of decimal places.
    #[doc(alias = "set_round")]
    fn round(&self, maxdd: impl Into<i32>) -> TsTzSet = set_round(self.inner(), Into::<i32>::into(maxdd));

    /// Return a timestamptz set scaled by an interval.
    #[doc(alias = "tstzset_scale")]
    fn scale(&self, duration: TimeDelta) -> TsTzSet = tstzset_scale(self.inner(), duration);

    /// Return a timestamptz set shifted by an interval.
    #[doc(alias = "tstzset_shift")]
    fn shift(&self, shift: TimeDelta) -> TsTzSet = tstzset_shift(self.inner(), shift);

    /// Return a timestamptz set shifted and scaled by two intervals.
    #[doc(alias = "tstzset_shift_scale")]
    fn shift_scale(&self, shift: TimeDelta, duration: TimeDelta) -> TsTzSet = tstzset_shift_scale(self.inner(), shift, duration);

    /// Return the sort key of a set, the bytes whose unsigned byte order is the order of #set_cmp and whose byte equality is #set_eq.
    #[doc(alias = "set_sortkey")]
    fn sortkey(&self) -> Vec<u8> = set_sortkey(self.inner(), &raw mut size_out) [sized size_out];

    /// Return an array of spans from the values of a set.
    #[doc(alias = "set_spans")]
    fn spans(&self) -> Vec<TsTzSpan> = set_spans(self.inner(), &raw mut count) [block count];

    /// Return an array of spans from a set obtained by merging consecutive elements.
    #[doc(alias = "set_split_each_n_spans")]
    fn split_each_n_spans(&self, elems_per_span: impl Into<i32>) -> Vec<TsTzSpan> = set_split_each_n_spans(self.inner(), Into::<i32>::into(elems_per_span), &raw mut count) [block count];

    /// Return an array of N spans from the values of a set.
    #[doc(alias = "set_split_n_spans")]
    fn split_n_spans(&self, span_count: impl Into<i32>) -> Vec<TsTzSpan> = set_split_n_spans(self.inner(), Into::<i32>::into(span_count), &raw mut count) [block count];

    /// Return the start value of a timestamptz set.
    #[doc(alias = "tstzset_start_value")]
    fn start_value(&self) -> DateTime<Utc> = tstzset_start_value(self.inner());

    /// Convert a timestamptz set into a date set.
    #[doc(alias = "tstzset_to_dateset")]
    fn to_dateset(&self) -> DateSet = tstzset_to_dateset(self.inner());

    /// Convert a set into a span.
    #[doc(alias = "set_to_span")]
    fn to_span(&self) -> TsTzSpan = set_to_span(self.inner());

    /// Convert a set into a span set.
    #[doc(alias = "set_to_spanset")]
    fn to_spanset(&self) -> TsTzSpanSet = set_to_spanset(self.inner());

    /// Convert a timestamptz set into a spatiotemporal box.
    #[doc(alias = "tstzset_to_stbox")]
    fn to_stbox(&self) -> STBox = tstzset_to_stbox(self.inner());

    /// Convert a number or a timestamptz set into a temporal box.
    #[doc(alias = "set_to_tbox")]
    fn to_tbox(&self) -> TBox = set_to_tbox(self.inner());

    /// Return a timestamptz set with the precision set to a time bin.
    #[doc(alias = "tstzset_tprecision")]
    fn tprecision(&self, duration: TimeDelta, torigin: DateTime<Utc>) -> TsTzSet = tstzset_tprecision(self.inner(), duration, torigin);

    /// Return in the last argument the n-th value of a timestamptz set.
    #[doc(alias = "tstzset_value_n")]
    fn value_n(&self, n: impl Into<i32>) -> Option<DateTime<Utc>> = tstzset_value_n(self.inner(), Into::<i32>::into(n), &raw mut result) [found result];

    /// Return the array of values of a timestamptz set.
    #[doc(alias = "tstzset_values")]
    fn values(&self) -> Vec<DateTime<Utc>> = tstzset_values(self.inner(), &raw mut count) [array count];
    }

    /// Return true if a set is after a timestamptz.
    ///
    /// Over each operand type `ops::After` is implemented for.
    #[doc(alias = "after_set_timestamptz")]
    #[doc(alias = "right_set_set")]
    pub fn after<O: ops::After<TsTzSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::after_of(self.inner(), other) }
    }

    /// Return true if a set is before a timestamptz.
    ///
    /// Over each operand type `ops::Before` is implemented for.
    #[doc(alias = "before_set_timestamptz")]
    #[doc(alias = "left_set_set")]
    pub fn before<O: ops::Before<TsTzSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::before_of(self.inner(), other) }
    }

    /// Return true if a set contains a timestamptz.
    ///
    /// Over each operand type `ops::Contains` is implemented for.
    #[doc(alias = "contains_set_timestamptz")]
    #[doc(alias = "contains_set_set")]
    pub fn contains<O: ops::Contains<TsTzSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::contains_of(self.inner(), other) }
    }

    /// Return the distance between a set and a timestamptz as an interval.
    ///
    /// Over each operand type `ops::Distance` is implemented for.
    #[doc(alias = "distance_set_timestamptz")]
    #[doc(alias = "distance_tstzset_tstzset")]
    #[doc(alias = "distance_tstzset_tstzspan")]
    #[doc(alias = "distance_tstzset_tstzspanset")]
    pub fn distance<O: ops::Distance<TsTzSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::distance_of(self.inner(), other) }
    }

    /// Return the intersection of a set and a span.
    ///
    /// Over each operand type `ops::Intersection` is implemented for.
    #[doc(alias = "intersection_set_timestamptz")]
    #[doc(alias = "intersection_set_set")]
    #[doc(alias = "intersection_set_span")]
    #[doc(alias = "intersection_set_spanset")]
    pub fn intersection<O: ops::Intersection<TsTzSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::intersection_of(self.inner(), other) }
    }

    /// Return the difference of a set and a span.
    ///
    /// Over each operand type `ops::Minus` is implemented for.
    #[doc(alias = "minus_set_timestamptz")]
    #[doc(alias = "minus_set_set")]
    #[doc(alias = "minus_set_span")]
    #[doc(alias = "minus_set_spanset")]
    pub fn minus<O: ops::Minus<TsTzSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::minus_of(self.inner(), other) }
    }

    /// Return true if a set is not before a timestamptz.
    ///
    /// Over each operand type `ops::Overafter` is implemented for.
    #[doc(alias = "overafter_set_timestamptz")]
    #[doc(alias = "overright_set_set")]
    pub fn overafter<O: ops::Overafter<TsTzSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overafter_of(self.inner(), other) }
    }

    /// Return true if a set is not after a timestamptz.
    ///
    /// Over each operand type `ops::Overbefore` is implemented for.
    #[doc(alias = "overbefore_set_timestamptz")]
    #[doc(alias = "overleft_set_set")]
    pub fn overbefore<O: ops::Overbefore<TsTzSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overbefore_of(self.inner(), other) }
    }

    /// Return the union of a set and a span.
    ///
    /// Over each operand type `ops::Union` is implemented for.
    #[doc(alias = "union_set_timestamptz")]
    #[doc(alias = "union_set_set")]
    #[doc(alias = "union_set_span")]
    #[doc(alias = "union_set_spanset")]
    pub fn union<O: ops::Union<TsTzSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::union_of(self.inner(), other) }
    }
}

impl crate::call::FromPtr for TsTzSet {
    type C = meos_sys::Set;
    fn from_ptr(ptr: *mut meos_sys::Set) -> Self {
        Self::from_inner(ptr)
    }
}

impl Clone for TsTzSet {
    fn clone(&self) -> Self {
        Self::from_inner(unsafe { meos_call!(meos_sys::set_copy(self.inner())) })
    }
}

impl PartialEq for TsTzSet {
    fn eq(&self, other: &Self) -> bool {
        unsafe { meos_call!(meos_sys::set_eq(self.inner(), other.inner())) }
    }
}

impl Eq for TsTzSet {}

impl PartialOrd for TsTzSet {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(Ord::cmp(self, other))
    }
}

impl Ord for TsTzSet {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe { meos_call!(meos_sys::set_cmp(self.inner(), other.inner())) }.cmp(&0)
    }
}

impl Hash for TsTzSet {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u32(unsafe { meos_call!(meos_sys::set_hash(self.inner())) });
    }
}

impl std::fmt::Display for TsTzSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        crate::utils::write_meos_text(f, |digits, size| unsafe {
            meos_sys::set_out(self.inner(), digits, size)
        })
    }
}

impl std::fmt::Debug for TsTzSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}
