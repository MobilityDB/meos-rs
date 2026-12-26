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

use super::{ops, TsTzSet, TsTzSpan, TsTzSpanSet};
use crate::{
    ParseError, TBool, TBoolInstant, TBoolSequence, TBoolSequenceSet, TInt, Temporal as _,
};
use chrono::{DateTime, TimeDelta, Utc};

/// The members the catalog gives TBool, as methods of each Rust type `$t` of the class.
macro_rules! tbool_members {
($t:ty) => {
impl $t {
methods! {

/// Restrict a temporal value to the instants after or equal a timestamptz.
#[doc(alias = "temporal_after_timestamptz")]
fn after_timestamptz(&self, t: DateTime<Utc>, strict: impl Into<bool>) -> Option<TBool> = temporal_after_timestamptz(self.inner(), t, Into::<bool>::into(strict));

/// Return the Well-Known Binary (WKB) representation of a temporal value.
#[doc(alias = "temporal_as_wkb")]
fn as_binary(&self, variant: impl Into<u8>) -> Vec<u8> = temporal_as_wkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

/// Return the Well-Known Text (WKT) representation of a temporal value, the output of every temporal type, as #temporal_as_wkb writes its Well-Known Binary.
#[doc(alias = "temporal_out")]
fn as_text(&self) -> String = temporal_out(self.inner(), 15, &raw mut size_out) [sized size_out];

/// Return a temporal value transformed to a temporal instant.
#[doc(alias = "temporal_as_tinstant")]
fn as_tinstant(&self) -> TBoolInstant = temporal_as_tinstant(self.inner());

/// Return a temporal value transformed to a temporal sequence.
#[doc(alias = "temporal_as_tsequence")]
fn as_tsequence(&self, interp: &str) -> TBoolSequence = temporal_as_tsequence(self.inner(), meos!(@call interptype_from_string(interp)));

/// Return a temporal value transformed to a temporal sequence set.
#[doc(alias = "temporal_as_tsequenceset")]
fn as_tsequenceset(&self) -> TBoolSequenceSet = temporal_as_tsequenceset(self.inner(), meos_sys::INTERP_NONE);

/// Return a temporal value restricted to its maximum base value.
#[doc(alias = "temporal_at_max")]
fn at_max(&self) -> Option<TBool> = temporal_at_max(self.inner());

/// Return a temporal value restricted to its minimum base value.
#[doc(alias = "temporal_at_min")]
fn at_min(&self) -> Option<TBool> = temporal_at_min(self.inner());

/// Return a temporal value restricted to a timestamptz.
#[doc(alias = "temporal_at_timestamptz")]
fn at_timestamptz(&self, t: DateTime<Utc>) -> Option<TBool> = temporal_at_timestamptz(self.inner(), t);

/// Return a temporal value restricted to a timestamptz set.
#[doc(alias = "temporal_at_tstzset")]
fn at_tstzset(&self, s: &TsTzSet) -> Option<TBool> = temporal_at_tstzset(self.inner(), s.inner());

/// Return a temporal value restricted to a timestamptz span.
#[doc(alias = "temporal_at_tstzspan")]
fn at_tstzspan(&self, s: &TsTzSpan) -> Option<TBool> = temporal_at_tstzspan(self.inner(), s.inner());

/// Return a temporal value restricted to a timestamptz span set.
#[doc(alias = "temporal_at_tstzspanset")]
fn at_tstzspanset(&self, ss: &TsTzSpanSet) -> Option<TBool> = temporal_at_tstzspanset(self.inner(), ss.inner());

/// Restrict a temporal value to the instants before or equal a timestamptz.
#[doc(alias = "temporal_before_timestamptz")]
fn before_timestamptz(&self, t: DateTime<Utc>, strict: impl Into<bool>) -> Option<TBool> = temporal_before_timestamptz(self.inner(), t, Into::<bool>::into(strict));

/// Delete a timestamp from a temporal value.
#[doc(alias = "temporal_delete_timestamptz")]
fn delete_timestamptz(&self, t: DateTime<Utc>, connect: impl Into<bool>) -> Option<TBool> = temporal_delete_timestamptz(self.inner(), t, Into::<bool>::into(connect));

/// Delete a timestamp set from a temporal value connecting the instants before and after the given timestamp, if any.
#[doc(alias = "temporal_delete_tstzset")]
fn delete_tstzset(&self, s: &TsTzSet, connect: impl Into<bool>) -> Option<TBool> = temporal_delete_tstzset(self.inner(), s.inner(), Into::<bool>::into(connect));

/// Delete a timestamptz span from a temporal value.
#[doc(alias = "temporal_delete_tstzspan")]
fn delete_tstzspan(&self, s: &TsTzSpan, connect: impl Into<bool>) -> Option<TBool> = temporal_delete_tstzspan(self.inner(), s.inner(), Into::<bool>::into(connect));

/// Delete a timestamptz span set from a temporal value.
#[doc(alias = "temporal_delete_tstzspanset")]
fn delete_tstzspanset(&self, ss: &TsTzSpanSet, connect: impl Into<bool>) -> Option<TBool> = temporal_delete_tstzspanset(self.inner(), ss.inner(), Into::<bool>::into(connect));

/// Return the derivative of a temporal value.
#[doc(alias = "temporal_derivative")]
fn derivative(&self) -> Option<TBool> = temporal_derivative(self.inner());

/// Return a temporal float/point simplified using the Douglas-Peucker line simplification algorithm.
#[doc(alias = "temporal_douglas_peucker_simplify")]
fn douglas_peucker_simplify(&self, dist: impl Into<f64>, syncdist: impl Into<bool>) -> TBool = temporal_douglas_peucker_simplify(self.inner(), Into::<f64>::into(dist), Into::<bool>::into(syncdist));

/// Return a copy of the end sequence of a temporal sequence (set).
#[doc(alias = "temporal_end_sequence")]
fn end_sequence(&self) -> TBoolSequence = temporal_end_sequence(self.inner());

/// Return the end timestamptz of a temporal value.
#[doc(alias = "temporal_end_timestamptz")]
fn end_timestamptz(&self) -> DateTime<Utc> = temporal_end_timestamptz(self.inner());

/// EKF-based outlier filtering for temporal floats/points.
#[doc(alias = "temporal_extended_kalman_filter")]
fn extended_kalman_filter(&self, gate: impl Into<f64>, q: impl Into<f64>, variance: impl Into<f64>, to_drop: impl Into<bool>) -> TBool = temporal_extended_kalman_filter(self.inner(), Into::<f64>::into(gate), Into::<f64>::into(q), Into::<f64>::into(variance), Into::<bool>::into(to_drop));

/// Return a temporal value from its Well-Known Binary (WKB) representation.
#[doc(alias = "temporal_from_wkb")]
fn from_binary(wkb: &[u8]) -> Result<TBool, ParseError> = temporal_from_wkb(wkb, wkb.len()) [read];

/// Return a temporal boolean from its Well-Known Text (WKT) representation.
#[doc(alias = "tbool_in")]
fn from_text(str: &str) -> Result<TBool, ParseError> = tbool_in(str) [read str];

/// Return the 64-bit hash value of a temporal value using a seed.
#[doc(alias = "temporal_hash_extended")]
fn hash_extended(&self, seed: impl Into<u64>) -> u64 = temporal_hash_extended(self.inner(), Into::<u64>::into(seed));

/// Return true if the start instant of a temporal value is inclusive.
#[doc(alias = "temporal_lower_inc")]
fn lower_inc(&self) -> bool = temporal_lower_inc(self.inner());

/// Return a temporal float/point simplified using a single-pass Douglas-Peucker line simplification algorithm.
#[doc(alias = "temporal_max_dist_simplify")]
fn max_dist_simplify(&self, dist: impl Into<f64>, syncdist: impl Into<bool>) -> TBool = temporal_max_dist_simplify(self.inner(), Into::<f64>::into(dist), Into::<bool>::into(syncdist));

/// Return the size in bytes of a temporal value.
#[doc(alias = "temporal_mem_size")]
fn mem_size(&self) -> i32 = temporal_mem_size(self.inner());

/// Merge two temporal values.
#[doc(alias = "temporal_merge")]
fn merge(&self, temp2: &impl crate::Temporal<Enum = TBool>) -> Option<TBool> = temporal_merge(self.inner(), temp2.inner());

/// Return an array of spans obtained by merging the boxes of the consecutive instants or segments of a temporal value, each time the consecutive pair whose union adds the least size to theirs, until a box holds on average a number of them.
#[doc(alias = "temporal_merge_each_n_spans")]
fn merge_each_n_spans(&self, elem_count: impl Into<i32>) -> Vec<TsTzSpan> = temporal_merge_each_n_spans(self.inner(), Into::<i32>::into(elem_count), &raw mut count) [block count];

/// Return an array of N spans obtained by merging the boxes of the consecutive instants or segments of a temporal value, each time the consecutive pair whose union adds the least size to theirs.
#[doc(alias = "temporal_merge_n_spans")]
fn merge_n_spans(&self, span_count: impl Into<i32>) -> Vec<TsTzSpan> = temporal_merge_n_spans(self.inner(), Into::<i32>::into(span_count), &raw mut count) [block count];

/// Return an array of spans obtained by merging the boxes of the consecutive instants or segments of a temporal value into those a query of the extents of a query box is expected to read least.
#[doc(alias = "temporal_merge_query_spans")]
fn merge_query_spans(&self, query: &TsTzSpan) -> Vec<TsTzSpan> = temporal_merge_query_spans(self.inner(), query.inner(), &raw mut count) [block count];

/// Return a temporal float/point sequence simplified ensuring that consecutive values are at least a given distance apart.
#[doc(alias = "temporal_min_dist_simplify")]
fn min_dist_simplify(&self, dist: impl Into<f64>) -> TBool = temporal_min_dist_simplify(self.inner(), Into::<f64>::into(dist));

/// Return a temporal float/point sequence simplified ensuring that consecutive values are at least a certain time interval apart.
#[doc(alias = "temporal_min_time_delta_simplify")]
fn min_time_delta_simplify(&self, mint: TimeDelta) -> TBool = temporal_min_time_delta_simplify(self.inner(), mint);

/// Return a temporal value restricted to the complement of its maximum base value.
#[doc(alias = "temporal_minus_max")]
fn minus_max(&self) -> Option<TBool> = temporal_minus_max(self.inner());

/// Return a temporal value restricted to the complement of its minimum base value.
#[doc(alias = "temporal_minus_min")]
fn minus_min(&self) -> Option<TBool> = temporal_minus_min(self.inner());

/// Return a temporal value restricted to the complement of a timestamptz.
#[doc(alias = "temporal_minus_timestamptz")]
fn minus_timestamptz(&self, t: DateTime<Utc>) -> Option<TBool> = temporal_minus_timestamptz(self.inner(), t);

/// Return a temporal value restricted to the complement of a timestamptz set.
#[doc(alias = "temporal_minus_tstzset")]
fn minus_tstzset(&self, s: &TsTzSet) -> Option<TBool> = temporal_minus_tstzset(self.inner(), s.inner());

/// Return a temporal value restricted to the complement of a timestamptz span.
#[doc(alias = "temporal_minus_tstzspan")]
fn minus_tstzspan(&self, s: &TsTzSpan) -> Option<TBool> = temporal_minus_tstzspan(self.inner(), s.inner());

/// Return a temporal value restricted to the complement of a timestamptz span set.
#[doc(alias = "temporal_minus_tstzspanset")]
fn minus_tstzspanset(&self, ss: &TsTzSpanSet) -> Option<TBool> = temporal_minus_tstzspanset(self.inner(), ss.inner());

/// Return the number of sequences of a temporal sequence (set).
#[doc(alias = "temporal_num_sequences")]
fn num_sequences(&self) -> i32 = temporal_num_sequences(self.inner());

/// Return the occurrence of a temporal value at an origin.
#[doc(alias = "temporal_occurrence")]
fn occurrence(&self, reference: DateTime<Utc>, origin: DateTime<Utc>) -> TBool = temporal_occurrence(self.inner(), reference, origin);

/// Return the origins at which the occurrence of a temporal value meets a period.
#[doc(alias = "temporal_occurrence_origins")]
fn occurrence_origins(&self, reference: DateTime<Utc>, origins: &TsTzSet, s: &TsTzSpan) -> Option<TsTzSet> = temporal_occurrence_origins(self.inner(), reference, origins.inner(), s.inner());

/// Return a temporal value with the instants a reachability walk keeps.
#[doc(alias = "temporal_reachability_filter")]
fn reachability_filter(&self, maxspeed: impl Into<f64>) -> Option<TBool> = temporal_reachability_filter(self.inner(), Into::<f64>::into(maxspeed));

/// Return a temporal value rounded to a given number of decimal places.
#[doc(alias = "temporal_round")]
fn round(&self, maxdd: impl Into<i32>) -> TBool = temporal_round(self.inner(), Into::<i32>::into(maxdd));

/// Return the segments that have at most a given duration.
#[doc(alias = "temporal_segment_max_duration")]
fn segment_max_duration(&self, duration: TimeDelta, strict: impl Into<bool>) -> Option<TBoolSequenceSet> = temporal_segment_max_duration(self.inner(), duration, Into::<bool>::into(strict));

/// Return the segments that have at least a given duration.
#[doc(alias = "temporal_segment_min_duration")]
fn segment_min_duration(&self, duration: TimeDelta, strict: impl Into<bool>) -> Option<TBoolSequenceSet> = temporal_segment_min_duration(self.inner(), duration, Into::<bool>::into(strict));

/// Return a copy of the n-th sequence of a temporal sequence (set).
#[doc(alias = "temporal_sequence_n")]
fn sequence_n(&self, i: impl Into<i32>) -> Option<TBoolSequence> = temporal_sequence_n(self.inner(), Into::<i32>::into(i));

/// Return an array of copies of the sequences of a temporal sequence (set).
#[doc(alias = "temporal_sequences")]
fn sequences(&self) -> Vec<TBoolSequence> = temporal_sequences(self.inner(), &raw mut count) [array count];

/// Return a temporal value transformed to an interpolation.
#[doc(alias = "temporal_set_interp")]
fn set_interp(&self, interp: &str) -> TBool = temporal_set_interp(self.inner(), meos!(@call interptype_from_string(interp)));

/// Return the sort key of a temporal value.
#[doc(alias = "temporal_sortkey")]
fn sortkey(&self) -> Vec<u8> = temporal_sortkey(self.inner(), &raw mut size_out) [sized size_out];

/// Return an array of spans from the instants or segments of a temporal value.
#[doc(alias = "temporal_spans")]
fn spans(&self) -> Vec<TsTzSpan> = temporal_spans(self.inner(), &raw mut count) [block count];

/// Return an array of spans obtained by merging consecutive instants or segments of a temporal value.
#[doc(alias = "temporal_split_each_n_spans")]
fn split_each_n_spans(&self, elem_count: impl Into<i32>) -> Vec<TsTzSpan> = temporal_split_each_n_spans(self.inner(), Into::<i32>::into(elem_count), &raw mut count) [block count];

/// Return an array of N spans obtained by merging consecutive instants or segments of a temporal value.
#[doc(alias = "temporal_split_n_spans")]
fn split_n_spans(&self, span_count: impl Into<i32>) -> Vec<TsTzSpan> = temporal_split_n_spans(self.inner(), Into::<i32>::into(span_count), &raw mut count) [block count];

/// Return a copy of the start sequence of a temporal sequence (set).
#[doc(alias = "temporal_start_sequence")]
fn start_sequence(&self) -> TBoolSequence = temporal_start_sequence(self.inner());

/// Return the start timestamptz of a temporal value.
#[doc(alias = "temporal_start_timestamptz")]
fn start_timestamptz(&self) -> DateTime<Utc> = temporal_start_timestamptz(self.inner());

/// Return the boolean not of a temporal boolean.
#[doc(alias = "tnot_tbool")]
fn t_not(&self) -> TBool = tnot_tbool(self.inner());

/// Return the time bins of a temporal value.
#[doc(alias = "temporal_time_bins")]
fn time_bins(&self, duration: TimeDelta, torigin: DateTime<Utc>, border_inc: impl Into<bool>) -> Vec<TsTzSpan> = temporal_time_bins(self.inner(), duration, torigin, Into::<bool>::into(border_inc), &raw mut count) [block count];

/// Return in last argument the n-th distinct timestamptz of a temporal value.
#[doc(alias = "temporal_timestamptz_n")]
fn timestamptz_n(&self, n: impl Into<i32>) -> Option<DateTime<Utc>> = temporal_timestamptz_n(self.inner(), Into::<i32>::into(n), &raw mut result) [found result];

/// Convert a temporal Boolean into a temporal integer.
#[doc(alias = "tbool_to_tint")]
fn to_tint(&self) -> TInt = tbool_to_tint(self.inner());

/// Return the bounding period of a temporal value.
#[doc(alias = "temporal_to_tstzspan")]
fn to_tstzspan(&self) -> TsTzSpan = temporal_to_tstzspan(self.inner());

/// Return a temporal value sampled according to time bins.
#[doc(alias = "temporal_tsample")]
fn tsample(&self, duration: TimeDelta, torigin: DateTime<Utc>, interp: &str) -> Option<TBool> = temporal_tsample(self.inner(), duration, torigin, meos!(@call interptype_from_string(interp)));

/// Return true if the end instant of a temporal value is inclusive.
#[doc(alias = "temporal_upper_inc")]
fn upper_inc(&self) -> bool = temporal_upper_inc(self.inner());

/// Return the n-th value of a temporal boolean.
#[doc(alias = "tbool_value_n")]
fn value_n(&self, n: impl Into<i32>) -> Option<bool> = tbool_value_n(self.inner(), Into::<i32>::into(n), &raw mut result) [found result];

/// Return the time when the temporal boolean has value true.
#[doc(alias = "tbool_when_true")]
fn when_true(&self) -> Option<TsTzSpanSet> = tbool_when_true(self.inner());
}

/// Return true if a temporal boolean is always equal to a boolean.
///
/// Over each operand type `ops::AEqual` is implemented for.
#[doc(alias = "always_eq_tbool_bool")]
#[doc(alias = "always_eq_temporal_temporal")]
pub fn a_equal<O: ops::AEqual<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::a_equal_of(self.inner(), other) }
}

/// Return true if a temporal boolean is always different from a boolean.
///
/// Over each operand type `ops::ANotEqual` is implemented for.
#[doc(alias = "always_ne_tbool_bool")]
#[doc(alias = "always_ne_temporal_temporal")]
pub fn a_not_equal<O: ops::ANotEqual<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::a_not_equal_of(self.inner(), other) }
}

/// Return 1 if a temporal value is always defined in a timestamptz span set, 0 if not, and -1 on error.
///
/// Over each operand type `ops::AOverlaps` is implemented for.
#[doc(alias = "always_overlaps_temporal_tstzspan")]
#[doc(alias = "always_overlaps_temporal_tstzspanset")]
#[doc(alias = "always_overlaps_temporal_temporal")]
pub fn a_overlaps<O: ops::AOverlaps<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::a_overlaps_of(self.inner(), other) }
}

/// Return true if the time span of a temporal value and a timestamptz span are adjacent.
///
/// Over each operand type `ops::Adjacent` is implemented for.
#[doc(alias = "adjacent_temporal_temporal")]
#[doc(alias = "adjacent_temporal_tstzspan")]
#[doc(alias = "adjacent_temporal_tstzspanset")]
pub fn adjacent<O: ops::Adjacent<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::adjacent_of(self.inner(), other) }
}

/// Return true if a temporal value is after a timestamptz span.
///
/// Over each operand type `ops::After` is implemented for.
#[doc(alias = "after_temporal_temporal")]
#[doc(alias = "after_temporal_tstzspan")]
#[doc(alias = "after_temporal_tstzspanset")]
pub fn after<O: ops::After<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::after_of(self.inner(), other) }
}

/// Return true if a temporal boolean is always equal to a boolean.
///
/// Over each operand type `ops::AlwaysEqual` is implemented for.
#[doc(alias = "always_eq_tbool_bool")]
#[doc(alias = "always_eq_temporal_temporal")]
pub fn always_equal<O: ops::AlwaysEqual<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::always_equal_of(self.inner(), other) }
}

/// Return true if a temporal boolean is always different from a boolean.
///
/// Over each operand type `ops::AlwaysNotEqual` is implemented for.
#[doc(alias = "always_ne_tbool_bool")]
#[doc(alias = "always_ne_temporal_temporal")]
pub fn always_not_equal<O: ops::AlwaysNotEqual<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::always_not_equal_of(self.inner(), other) }
}

/// Return 1 if a temporal value is always defined in a timestamptz span set, 0 if not, and -1 on error.
///
/// Over each operand type `ops::AlwaysOverlaps` is implemented for.
#[doc(alias = "always_overlaps_temporal_tstzspan")]
#[doc(alias = "always_overlaps_temporal_tstzspanset")]
#[doc(alias = "always_overlaps_temporal_temporal")]
pub fn always_overlaps<O: ops::AlwaysOverlaps<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::always_overlaps_of(self.inner(), other) }
}

/// Return true if a temporal value is before a timestamptz span.
///
/// Over each operand type `ops::Before` is implemented for.
#[doc(alias = "before_temporal_temporal")]
#[doc(alias = "before_temporal_tstzspan")]
#[doc(alias = "before_temporal_tstzspanset")]
pub fn before<O: ops::Before<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::before_of(self.inner(), other) }
}

/// Return true if the time span of a temporal value is contained in a timestamptz span.
///
/// Over each operand type `ops::Contained` is implemented for.
#[doc(alias = "contained_temporal_temporal")]
#[doc(alias = "contained_temporal_tstzspan")]
#[doc(alias = "contained_temporal_tstzspanset")]
pub fn contained<O: ops::Contained<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::contained_of(self.inner(), other) }
}

/// Return true if a temporal boolean is ever equal to a boolean.
///
/// Over each operand type `ops::EEqual` is implemented for.
#[doc(alias = "ever_eq_tbool_bool")]
#[doc(alias = "ever_eq_temporal_temporal")]
pub fn e_equal<O: ops::EEqual<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::e_equal_of(self.inner(), other) }
}

/// Return true if a temporal boolean is ever different from a boolean.
///
/// Over each operand type `ops::ENotEqual` is implemented for.
#[doc(alias = "ever_ne_tbool_bool")]
#[doc(alias = "ever_ne_temporal_temporal")]
pub fn e_not_equal<O: ops::ENotEqual<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::e_not_equal_of(self.inner(), other) }
}

/// Return 1 if a temporal value is ever defined in a timestamptz span set, 0 if not, and -1 on error.
///
/// Over each operand type `ops::EOverlaps` is implemented for.
#[doc(alias = "ever_overlaps_temporal_tstzspan")]
#[doc(alias = "ever_overlaps_temporal_tstzspanset")]
#[doc(alias = "ever_overlaps_temporal_temporal")]
pub fn e_overlaps<O: ops::EOverlaps<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::e_overlaps_of(self.inner(), other) }
}

/// Return true if a temporal boolean is ever equal to a boolean.
///
/// Over each operand type `ops::EverEqual` is implemented for.
#[doc(alias = "ever_eq_tbool_bool")]
#[doc(alias = "ever_eq_temporal_temporal")]
pub fn ever_equal<O: ops::EverEqual<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::ever_equal_of(self.inner(), other) }
}

/// Return true if a temporal boolean is ever different from a boolean.
///
/// Over each operand type `ops::EverNotEqual` is implemented for.
#[doc(alias = "ever_ne_tbool_bool")]
#[doc(alias = "ever_ne_temporal_temporal")]
pub fn ever_not_equal<O: ops::EverNotEqual<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::ever_not_equal_of(self.inner(), other) }
}

/// Return 1 if a temporal value is ever defined in a timestamptz span set, 0 if not, and -1 on error.
///
/// Over each operand type `ops::EverOverlaps` is implemented for.
#[doc(alias = "ever_overlaps_temporal_tstzspan")]
#[doc(alias = "ever_overlaps_temporal_tstzspanset")]
#[doc(alias = "ever_overlaps_temporal_temporal")]
pub fn ever_overlaps<O: ops::EverOverlaps<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::ever_overlaps_of(self.inner(), other) }
}

/// Return true if a temporal value is not before a timestamptz span.
///
/// Over each operand type `ops::Overafter` is implemented for.
#[doc(alias = "overafter_temporal_temporal")]
#[doc(alias = "overafter_temporal_tstzspan")]
#[doc(alias = "overafter_temporal_tstzspanset")]
pub fn overafter<O: ops::Overafter<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::overafter_of(self.inner(), other) }
}

/// Return true if a temporal value is not after a timestamptz span.
///
/// Over each operand type `ops::Overbefore` is implemented for.
#[doc(alias = "overbefore_temporal_temporal")]
#[doc(alias = "overbefore_temporal_tstzspan")]
#[doc(alias = "overbefore_temporal_tstzspanset")]
pub fn overbefore<O: ops::Overbefore<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::overbefore_of(self.inner(), other) }
}

/// Return true if the time span of a temporal value and a timestamptz span are equal.
///
/// Over each operand type `ops::Same` is implemented for.
#[doc(alias = "same_temporal_temporal")]
#[doc(alias = "same_temporal_tstzspan")]
#[doc(alias = "same_temporal_tstzspanset")]
pub fn same<O: ops::Same<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::same_of(self.inner(), other) }
}

/// Return the boolean and of a temporal boolean and a boolean.
///
/// Over each operand type `ops::TAnd` is implemented for.
#[doc(alias = "tand_tbool_bool")]
#[doc(alias = "tand_tbool_tbool")]
pub fn t_and<O: ops::TAnd<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_and_of(self.inner(), other) }
}

/// Return the temporal equality of a temporal boolean and a boolean.
///
/// Over each operand type `ops::TEqual` is implemented for.
#[doc(alias = "teq_tbool_bool")]
#[doc(alias = "teq_temporal_temporal")]
pub fn t_equal<O: ops::TEqual<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_equal_of(self.inner(), other) }
}

/// Return the temporal inequality of a temporal boolean and a boolean.
///
/// Over each operand type `ops::TNotEqual` is implemented for.
#[doc(alias = "tne_tbool_bool")]
#[doc(alias = "tne_temporal_temporal")]
pub fn t_not_equal<O: ops::TNotEqual<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_not_equal_of(self.inner(), other) }
}

/// Return the boolean or of a temporal boolean and a boolean.
///
/// Over each operand type `ops::TOr` is implemented for.
#[doc(alias = "tor_tbool_bool")]
#[doc(alias = "tor_tbool_tbool")]
pub fn t_or<O: ops::TOr<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_or_of(self.inner(), other) }
}

/// Return the temporal equality of a temporal boolean and a boolean.
///
/// Over each operand type `ops::TemporalEqual` is implemented for.
#[doc(alias = "teq_tbool_bool")]
#[doc(alias = "teq_temporal_temporal")]
pub fn temporal_equal<O: ops::TemporalEqual<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::temporal_equal_of(self.inner(), other) }
}

/// Return the temporal inequality of a temporal boolean and a boolean.
///
/// Over each operand type `ops::TemporalNotEqual` is implemented for.
#[doc(alias = "tne_tbool_bool")]
#[doc(alias = "tne_temporal_temporal")]
pub fn temporal_not_equal<O: ops::TemporalNotEqual<TBool>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::temporal_not_equal_of(self.inner(), other) }
}
}
};
}

tbool_members!(TBool);
tbool_members!(TBoolInstant);
tbool_members!(TBoolSequence);
tbool_members!(TBoolSequenceSet);

temporal_from_ptr!(TBool; TBoolInstant, TBoolSequence, TBoolSequenceSet);
