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

use super::{ops, IntSet, IntSpan, IntSpanSet, TBox, TsTzSet, TsTzSpan, TsTzSpanSet};
use crate::{ParseError, TFloat, TInt, TIntInstant, TIntSequence, TIntSequenceSet, Temporal as _};
use chrono::{DateTime, TimeDelta, Utc};

/// The members the catalog gives TInt, as methods of each Rust type `$t` of the class.
macro_rules! tint_members {
($t:ty) => {
impl $t {
methods! {

/// Restrict a temporal value to the instants after or equal a timestamptz.
#[doc(alias = "temporal_after_timestamptz")]
fn after_timestamptz(&self, t: DateTime<Utc>, strict: impl Into<bool>) -> Option<TInt> = temporal_after_timestamptz(self.inner(), t, Into::<bool>::into(strict));

/// Return the Well-Known Binary (WKB) representation of a temporal value.
#[doc(alias = "temporal_as_wkb")]
fn as_binary(&self, variant: impl Into<u8>) -> Vec<u8> = temporal_as_wkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

/// Return the Well-Known Text (WKT) representation of a temporal value, the output of every temporal type, as #temporal_as_wkb writes its Well-Known Binary.
#[doc(alias = "temporal_out")]
fn as_text(&self) -> String = temporal_out(self.inner(), 15, &raw mut size_out) [sized size_out];

/// Return a temporal value transformed to a temporal instant.
#[doc(alias = "temporal_as_tinstant")]
fn as_tinstant(&self) -> TIntInstant = temporal_as_tinstant(self.inner());

/// Return a temporal value transformed to a temporal sequence.
#[doc(alias = "temporal_as_tsequence")]
fn as_tsequence(&self, interp: &str) -> TIntSequence = temporal_as_tsequence(self.inner(), meos!(@call interptype_from_string(interp)));

/// Return a temporal value transformed to a temporal sequence set.
#[doc(alias = "temporal_as_tsequenceset")]
fn as_tsequenceset(&self) -> TIntSequenceSet = temporal_as_tsequenceset(self.inner(), meos_sys::INTERP_NONE);

/// Return a temporal value restricted to a span of base values.
#[doc(alias = "tnumber_at_span")]
fn at_span(&self, span: &IntSpan) -> Option<TInt> = tnumber_at_span(self.inner(), span.inner());

/// Return a temporal value restricted to an array of spans of base values.
#[doc(alias = "tnumber_at_spanset")]
fn at_spanset(&self, ss: &IntSpanSet) -> Option<TInt> = tnumber_at_spanset(self.inner(), ss.inner());

/// Return a temporal number restricted to a temporal box.
#[doc(alias = "tnumber_at_tbox")]
fn at_tbox(&self, bbox: &TBox) -> Option<TInt> = tnumber_at_tbox(self.inner(), bbox.inner());

/// Return a temporal value restricted to a timestamptz.
#[doc(alias = "temporal_at_timestamptz")]
fn at_timestamptz(&self, t: DateTime<Utc>) -> Option<TInt> = temporal_at_timestamptz(self.inner(), t);

/// Return a temporal value restricted to a timestamptz set.
#[doc(alias = "temporal_at_tstzset")]
fn at_tstzset(&self, s: &TsTzSet) -> Option<TInt> = temporal_at_tstzset(self.inner(), s.inner());

/// Return a temporal value restricted to a timestamptz span.
#[doc(alias = "temporal_at_tstzspan")]
fn at_tstzspan(&self, s: &TsTzSpan) -> Option<TInt> = temporal_at_tstzspan(self.inner(), s.inner());

/// Return a temporal value restricted to a timestamptz span set.
#[doc(alias = "temporal_at_tstzspanset")]
fn at_tstzspanset(&self, ss: &TsTzSpanSet) -> Option<TInt> = temporal_at_tstzspanset(self.inner(), ss.inner());

/// Return the average Hausdorff distance between two temporal values.
#[doc(alias = "temporal_average_hausdorff_distance")]
fn average_hausdorff_distance(&self, temp2: &impl crate::Temporal<Enum = TInt>) -> Option<f64> = temporal_average_hausdorff_distance(self.inner(), temp2.inner(), true) [no_answer];

/// Return the average value of a temporal number.
#[doc(alias = "tnumber_avg_value")]
fn avg_value(&self) -> f64 = tnumber_avg_value(self.inner());

/// Restrict a temporal value to the instants before or equal a timestamptz.
#[doc(alias = "temporal_before_timestamptz")]
fn before_timestamptz(&self, t: DateTime<Utc>, strict: impl Into<bool>) -> Option<TInt> = temporal_before_timestamptz(self.inner(), t, Into::<bool>::into(strict));

/// Delete a timestamp from a temporal value.
#[doc(alias = "temporal_delete_timestamptz")]
fn delete_timestamptz(&self, t: DateTime<Utc>, connect: impl Into<bool>) -> Option<TInt> = temporal_delete_timestamptz(self.inner(), t, Into::<bool>::into(connect));

/// Delete a timestamp set from a temporal value connecting the instants before and after the given timestamp, if any.
#[doc(alias = "temporal_delete_tstzset")]
fn delete_tstzset(&self, s: &TsTzSet, connect: impl Into<bool>) -> Option<TInt> = temporal_delete_tstzset(self.inner(), s.inner(), Into::<bool>::into(connect));

/// Delete a timestamptz span from a temporal value.
#[doc(alias = "temporal_delete_tstzspan")]
fn delete_tstzspan(&self, s: &TsTzSpan, connect: impl Into<bool>) -> Option<TInt> = temporal_delete_tstzspan(self.inner(), s.inner(), Into::<bool>::into(connect));

/// Delete a timestamptz span set from a temporal value.
#[doc(alias = "temporal_delete_tstzspanset")]
fn delete_tstzspanset(&self, ss: &TsTzSpanSet, connect: impl Into<bool>) -> Option<TInt> = temporal_delete_tstzspanset(self.inner(), ss.inner(), Into::<bool>::into(connect));

/// Return the derivative of a temporal value.
#[doc(alias = "temporal_derivative")]
fn derivative(&self) -> Option<TInt> = temporal_derivative(self.inner());

/// Return a temporal float/point simplified using the Douglas-Peucker line simplification algorithm.
#[doc(alias = "temporal_douglas_peucker_simplify")]
fn douglas_peucker_simplify(&self, dist: impl Into<f64>, syncdist: impl Into<bool>) -> TInt = temporal_douglas_peucker_simplify(self.inner(), Into::<f64>::into(dist), Into::<bool>::into(syncdist));

/// Return the Dynamic Time Warp distance between two temporal values.
#[doc(alias = "temporal_dyn_time_warp_distance")]
fn dyn_time_warp_distance(&self, temp2: &impl crate::Temporal<Enum = TInt>) -> Option<f64> = temporal_dyn_time_warp_distance(self.inner(), temp2.inner(), true) [no_answer];

/// Return a copy of the end sequence of a temporal sequence (set).
#[doc(alias = "temporal_end_sequence")]
fn end_sequence(&self) -> TIntSequence = temporal_end_sequence(self.inner());

/// Return the end timestamptz of a temporal value.
#[doc(alias = "temporal_end_timestamptz")]
fn end_timestamptz(&self) -> DateTime<Utc> = temporal_end_timestamptz(self.inner());

/// EKF-based outlier filtering for temporal floats/points.
#[doc(alias = "temporal_extended_kalman_filter")]
fn extended_kalman_filter(&self, gate: impl Into<f64>, q: impl Into<f64>, variance: impl Into<f64>, to_drop: impl Into<bool>) -> TInt = temporal_extended_kalman_filter(self.inner(), Into::<f64>::into(gate), Into::<f64>::into(q), Into::<f64>::into(variance), Into::<bool>::into(to_drop));

/// Return a temporal value from its Well-Known Binary (WKB) representation.
#[doc(alias = "temporal_from_wkb")]
fn from_binary(wkb: &[u8]) -> Result<TInt, ParseError> = temporal_from_wkb(wkb, wkb.len()) [read];

/// Return a temporal integer from its Well-Known Text (WKT) representation.
#[doc(alias = "tint_in")]
fn from_text(str: &str) -> Result<TInt, ParseError> = tint_in(str) [read str];

/// Return the 64-bit hash value of a temporal value using a seed.
#[doc(alias = "temporal_hash_extended")]
fn hash_extended(&self, seed: impl Into<u64>) -> u64 = temporal_hash_extended(self.inner(), Into::<u64>::into(seed));

/// Return the Longest Common SubSequence (LCSS) distance between two temporal values.
#[doc(alias = "temporal_lcss_distance")]
fn lcss_distance(&self, temp2: &impl crate::Temporal<Enum = TInt>, epsilon: impl Into<f64>) -> Option<f64> = temporal_lcss_distance(self.inner(), temp2.inner(), Into::<f64>::into(epsilon), true) [no_answer];

/// Return true if the start instant of a temporal value is inclusive.
#[doc(alias = "temporal_lower_inc")]
fn lower_inc(&self) -> bool = temporal_lower_inc(self.inner());

/// Return a temporal float/point simplified using a single-pass Douglas-Peucker line simplification algorithm.
#[doc(alias = "temporal_max_dist_simplify")]
fn max_dist_simplify(&self, dist: impl Into<f64>, syncdist: impl Into<bool>) -> TInt = temporal_max_dist_simplify(self.inner(), Into::<f64>::into(dist), Into::<bool>::into(syncdist));

/// Return the size in bytes of a temporal value.
#[doc(alias = "temporal_mem_size")]
fn mem_size(&self) -> i32 = temporal_mem_size(self.inner());

/// Merge two temporal values.
#[doc(alias = "temporal_merge")]
fn merge(&self, temp2: &impl crate::Temporal<Enum = TInt>) -> Option<TInt> = temporal_merge(self.inner(), temp2.inner());

/// Return an array of spans obtained by merging the boxes of the consecutive instants or segments of a temporal value, each time the consecutive pair whose union adds the least size to theirs, until a box holds on average a number of them.
#[doc(alias = "temporal_merge_each_n_spans")]
fn merge_each_n_spans(&self, elem_count: impl Into<i32>) -> Vec<TsTzSpan> = temporal_merge_each_n_spans(self.inner(), Into::<i32>::into(elem_count), &raw mut count) [block count];

/// Return an array of temporal boxes obtained by merging the boxes of the consecutive instants or segments of a temporal number, each time the consecutive pair whose union adds the least size to theirs, until a box holds on average a number of them.
#[doc(alias = "tnumber_merge_each_n_tboxes")]
fn merge_each_n_tboxes(&self, elem_count: impl Into<i32>) -> Vec<TBox> = tnumber_merge_each_n_tboxes(self.inner(), Into::<i32>::into(elem_count), &raw mut count) [block count];

/// Return an array of N spans obtained by merging the boxes of the consecutive instants or segments of a temporal value, each time the consecutive pair whose union adds the least size to theirs.
#[doc(alias = "temporal_merge_n_spans")]
fn merge_n_spans(&self, span_count: impl Into<i32>) -> Vec<TsTzSpan> = temporal_merge_n_spans(self.inner(), Into::<i32>::into(span_count), &raw mut count) [block count];

/// Return an array of N temporal boxes obtained by merging the boxes of the consecutive instants or segments of a temporal number, each time the consecutive pair whose union adds the least size to theirs.
#[doc(alias = "tnumber_merge_n_tboxes")]
fn merge_n_tboxes(&self, box_count: impl Into<i32>) -> Vec<TBox> = tnumber_merge_n_tboxes(self.inner(), Into::<i32>::into(box_count), &raw mut count) [block count];

/// Return an array of spans obtained by merging the boxes of the consecutive instants or segments of a temporal value into those a query of the extents of a query box is expected to read least.
#[doc(alias = "temporal_merge_query_spans")]
fn merge_query_spans(&self, query: &TsTzSpan) -> Vec<TsTzSpan> = temporal_merge_query_spans(self.inner(), query.inner(), &raw mut count) [block count];

/// Return an array of temporal boxes obtained by merging the boxes of the consecutive instants or segments of a temporal number into those a query of the extents of a query box is expected to read least.
#[doc(alias = "tnumber_merge_query_tboxes")]
fn merge_query_tboxes(&self, query: &TBox) -> Vec<TBox> = tnumber_merge_query_tboxes(self.inner(), query.inner(), &raw mut count) [block count];

/// Return a temporal float/point sequence simplified ensuring that consecutive values are at least a given distance apart.
#[doc(alias = "temporal_min_dist_simplify")]
fn min_dist_simplify(&self, dist: impl Into<f64>) -> TInt = temporal_min_dist_simplify(self.inner(), Into::<f64>::into(dist));

/// Return a temporal float/point sequence simplified ensuring that consecutive values are at least a certain time interval apart.
#[doc(alias = "temporal_min_time_delta_simplify")]
fn min_time_delta_simplify(&self, mint: TimeDelta) -> TInt = temporal_min_time_delta_simplify(self.inner(), mint);

/// Return a temporal value restricted to the complement of a span set of base values.
#[doc(alias = "tnumber_minus_spanset")]
fn minus_spanset(&self, ss: &IntSpanSet) -> Option<TInt> = tnumber_minus_spanset(self.inner(), ss.inner());

/// Return a temporal number restricted to the complement of a temporal box.
#[doc(alias = "tnumber_minus_tbox")]
fn minus_tbox(&self, bbox: &TBox) -> Option<TInt> = tnumber_minus_tbox(self.inner(), bbox.inner());

/// Return a temporal value restricted to the complement of a timestamptz.
#[doc(alias = "temporal_minus_timestamptz")]
fn minus_timestamptz(&self, t: DateTime<Utc>) -> Option<TInt> = temporal_minus_timestamptz(self.inner(), t);

/// Return a temporal value restricted to the complement of a timestamptz set.
#[doc(alias = "temporal_minus_tstzset")]
fn minus_tstzset(&self, s: &TsTzSet) -> Option<TInt> = temporal_minus_tstzset(self.inner(), s.inner());

/// Return a temporal value restricted to the complement of a timestamptz span.
#[doc(alias = "temporal_minus_tstzspan")]
fn minus_tstzspan(&self, s: &TsTzSpan) -> Option<TInt> = temporal_minus_tstzspan(self.inner(), s.inner());

/// Return a temporal value restricted to the complement of a timestamptz span set.
#[doc(alias = "temporal_minus_tstzspanset")]
fn minus_tstzspanset(&self, ss: &TsTzSpanSet) -> Option<TInt> = temporal_minus_tstzspanset(self.inner(), ss.inner());

/// Return the number of sequences of a temporal sequence (set).
#[doc(alias = "temporal_num_sequences")]
fn num_sequences(&self) -> i32 = temporal_num_sequences(self.inner());

/// Return the occurrence of a temporal value at an origin.
#[doc(alias = "temporal_occurrence")]
fn occurrence(&self, reference: DateTime<Utc>, origin: DateTime<Utc>) -> TInt = temporal_occurrence(self.inner(), reference, origin);

/// Return the origins at which the occurrence of a temporal value meets a period.
#[doc(alias = "temporal_occurrence_origins")]
fn occurrence_origins(&self, reference: DateTime<Utc>, origins: &TsTzSet, s: &TsTzSpan) -> Option<TsTzSet> = temporal_occurrence_origins(self.inner(), reference, origins.inner(), s.inner());

/// Return a temporal value with the instants a reachability walk keeps.
#[doc(alias = "temporal_reachability_filter")]
fn reachability_filter(&self, maxspeed: impl Into<f64>) -> Option<TInt> = temporal_reachability_filter(self.inner(), Into::<f64>::into(maxspeed));

/// Return a temporal value rounded to a given number of decimal places.
#[doc(alias = "temporal_round")]
fn round(&self, maxdd: impl Into<i32>) -> TInt = temporal_round(self.inner(), Into::<i32>::into(maxdd));

/// Return a temporal integer whose value dimension is scaled by a value.
#[doc(alias = "tint_scale_value")]
fn scale_value(&self, width: impl Into<i32>) -> TInt = tint_scale_value(self.inner(), Into::<i32>::into(width));

/// Return the segments that have at most a given duration.
#[doc(alias = "temporal_segment_max_duration")]
fn segment_max_duration(&self, duration: TimeDelta, strict: impl Into<bool>) -> Option<TIntSequenceSet> = temporal_segment_max_duration(self.inner(), duration, Into::<bool>::into(strict));

/// Return the segments that have at least a given duration.
#[doc(alias = "temporal_segment_min_duration")]
fn segment_min_duration(&self, duration: TimeDelta, strict: impl Into<bool>) -> Option<TIntSequenceSet> = temporal_segment_min_duration(self.inner(), duration, Into::<bool>::into(strict));

/// Return a copy of the n-th sequence of a temporal sequence (set).
#[doc(alias = "temporal_sequence_n")]
fn sequence_n(&self, i: impl Into<i32>) -> Option<TIntSequence> = temporal_sequence_n(self.inner(), Into::<i32>::into(i));

/// Return an array of copies of the sequences of a temporal sequence (set).
#[doc(alias = "temporal_sequences")]
fn sequences(&self) -> Vec<TIntSequence> = temporal_sequences(self.inner(), &raw mut count) [array count];

/// Return a temporal value transformed to an interpolation.
#[doc(alias = "temporal_set_interp")]
fn set_interp(&self, interp: &str) -> TInt = temporal_set_interp(self.inner(), meos!(@call interptype_from_string(interp)));

/// Return a temporal integer whose value dimension is shifted by a value.
#[doc(alias = "tint_shift_value")]
fn shift_value(&self, shift: impl Into<i32>) -> TInt = tint_shift_value(self.inner(), Into::<i32>::into(shift));

/// Return the sort key of a temporal value.
#[doc(alias = "temporal_sortkey")]
fn sortkey(&self) -> Vec<u8> = temporal_sortkey(self.inner(), &raw mut size_out) [sized size_out];

/// Return an array of spans from the instants or segments of a temporal value.
#[doc(alias = "temporal_spans")]
fn spans(&self) -> Vec<TsTzSpan> = temporal_spans(self.inner(), &raw mut count) [block count];

/// Return an array of spans obtained by merging consecutive instants or segments of a temporal value.
#[doc(alias = "temporal_split_each_n_spans")]
fn split_each_n_spans(&self, elem_count: impl Into<i32>) -> Vec<TsTzSpan> = temporal_split_each_n_spans(self.inner(), Into::<i32>::into(elem_count), &raw mut count) [block count];

/// Return an array of temporal boxes obtained by merging consecutive instants or segments of a temporal number.
#[doc(alias = "tnumber_split_each_n_tboxes")]
fn split_each_n_tboxes(&self, elem_count: impl Into<i32>) -> Vec<TBox> = tnumber_split_each_n_tboxes(self.inner(), Into::<i32>::into(elem_count), &raw mut count) [block count];

/// Return an array of N spans obtained by merging consecutive instants or segments of a temporal value.
#[doc(alias = "temporal_split_n_spans")]
fn split_n_spans(&self, span_count: impl Into<i32>) -> Vec<TsTzSpan> = temporal_split_n_spans(self.inner(), Into::<i32>::into(span_count), &raw mut count) [block count];

/// Return an array of N temporal boxes obtained by merging consecutive instants or segments of a temporal number.
#[doc(alias = "tnumber_split_n_tboxes")]
fn split_n_tboxes(&self, box_count: impl Into<i32>) -> Vec<TBox> = tnumber_split_n_tboxes(self.inner(), Into::<i32>::into(box_count), &raw mut count) [block count];

/// Return a copy of the start sequence of a temporal sequence (set).
#[doc(alias = "temporal_start_sequence")]
fn start_sequence(&self) -> TIntSequence = temporal_start_sequence(self.inner());

/// Return the start timestamptz of a temporal value.
#[doc(alias = "temporal_start_timestamptz")]
fn start_timestamptz(&self) -> DateTime<Utc> = temporal_start_timestamptz(self.inner());

/// Return an array of temporal boxes from the instants or segments of a temporal number.
#[doc(alias = "tnumber_tboxes")]
fn tboxes(&self) -> Vec<TBox> = tnumber_tboxes(self.inner(), &raw mut count) [block count];

/// Return the time bins of a temporal value.
#[doc(alias = "temporal_time_bins")]
fn time_bins(&self, duration: TimeDelta, torigin: DateTime<Utc>, border_inc: impl Into<bool>) -> Vec<TsTzSpan> = temporal_time_bins(self.inner(), duration, torigin, Into::<bool>::into(border_inc), &raw mut count) [block count];

/// Return the temporal boxes of a temporal number split with respect to a time grid.
#[doc(alias = "tint_time_boxes")]
fn time_boxes(&self, duration: TimeDelta, torigin: DateTime<Utc>, border_inc: impl Into<bool>) -> Vec<TBox> = tint_time_boxes(self.inner(), duration, torigin, Into::<bool>::into(border_inc), &raw mut count) [block count];

/// Return in last argument the n-th distinct timestamptz of a temporal value.
#[doc(alias = "temporal_timestamptz_n")]
fn timestamptz_n(&self, n: impl Into<i32>) -> Option<DateTime<Utc>> = temporal_timestamptz_n(self.inner(), Into::<i32>::into(n), &raw mut result) [found result];

/// Return the value span of a temporal number.
#[doc(alias = "tnumber_to_span")]
fn to_span(&self) -> IntSpan = tnumber_to_span(self.inner());

/// Convert a temporal number into a temporal box.
#[doc(alias = "tnumber_to_tbox")]
fn to_tbox(&self) -> TBox = tnumber_to_tbox(self.inner());

/// Convert a temporal integer into a temporal float.
#[doc(alias = "tint_to_tfloat")]
fn to_tfloat(&self) -> TFloat = tint_to_tfloat(self.inner());

/// Return the bounding period of a temporal value.
#[doc(alias = "temporal_to_tstzspan")]
fn to_tstzspan(&self) -> TsTzSpan = temporal_to_tstzspan(self.inner());

/// Return a temporal value with the precision set to time bins.
#[doc(alias = "temporal_tprecision")]
fn tprecision(&self, duration: TimeDelta, torigin: DateTime<Utc>) -> TFloat = temporal_tprecision(self.inner(), duration, torigin);

/// Return the trend of a temporal number.
#[doc(alias = "tnumber_trend")]
fn trend(&self) -> Option<TInt> = tnumber_trend(self.inner());

/// Return a temporal value sampled according to time bins.
#[doc(alias = "temporal_tsample")]
fn tsample(&self, duration: TimeDelta, torigin: DateTime<Utc>, interp: &str) -> Option<TInt> = temporal_tsample(self.inner(), duration, torigin, meos!(@call interptype_from_string(interp)));

/// Return the time-weighted average of a temporal number.
#[doc(alias = "tnumber_twavg")]
fn tw_avg(&self) -> f64 = tnumber_twavg(self.inner());

/// Return true if the end instant of a temporal value is inclusive.
#[doc(alias = "temporal_upper_inc")]
fn upper_inc(&self) -> bool = temporal_upper_inc(self.inner());

/// Return the bins of an integer span.
#[doc(alias = "tint_value_bins")]
fn value_bins(&self, vsize: impl Into<i32>, vorigin: impl Into<i32>, border_inc: impl Into<bool>) -> Vec<IntSpan> = tint_value_bins(self.inner(), Into::<i32>::into(vsize), Into::<i32>::into(vorigin), Into::<bool>::into(border_inc), &raw mut count) [block count];

/// Return the temporal boxes of a temporal number split with respect to a value grid.
#[doc(alias = "tint_value_boxes")]
fn value_boxes(&self, vsize: impl Into<i32>, vorigin: impl Into<i32>, border_inc: impl Into<bool>) -> Vec<TBox> = tint_value_boxes(self.inner(), Into::<i32>::into(vsize), Into::<i32>::into(vorigin), Into::<bool>::into(border_inc), &raw mut count) [block count];

/// Return the n-th value of a temporal integer.
#[doc(alias = "tint_value_n")]
fn value_n(&self, n: impl Into<i32>) -> Option<i32> = tint_value_n(self.inner(), Into::<i32>::into(n), &raw mut result) [found result];

/// Return the temporal boxes of a temporal number split with respect to a value and a time grid.
#[doc(alias = "tint_value_time_boxes")]
fn value_time_boxes(&self, vsize: impl Into<i32>, duration: TimeDelta, vorigin: impl Into<i32>, torigin: DateTime<Utc>, border_inc: impl Into<bool>) -> Vec<TBox> = tint_value_time_boxes(self.inner(), Into::<i32>::into(vsize), duration, Into::<i32>::into(vorigin), torigin, Into::<bool>::into(border_inc), &raw mut count) [block count];

/// Return the base values of a temporal value as a set.
#[doc(alias = "temporal_valueset")]
fn valueset(&self) -> IntSet = temporal_valueset(self.inner());

/// Return the base values of a temporal number as a span set.
#[doc(alias = "tnumber_valuespans")]
fn valuespans(&self) -> IntSpanSet = tnumber_valuespans(self.inner());
}

/// Return true if a temporal integer is always equal to an integer.
///
/// Over each operand type `ops::AEqual` is implemented for.
#[doc(alias = "always_eq_tint_int")]
#[doc(alias = "always_eq_temporal_temporal")]
pub fn a_equal<O: ops::AEqual<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::a_equal_of(self.inner(), other) }
}

/// Return true if a temporal integer is always less than or equal to an integer.
///
/// Over each operand type `ops::AGreaterEqual` is implemented for.
#[doc(alias = "always_ge_tint_int")]
#[doc(alias = "always_ge_temporal_temporal")]
pub fn a_greater_equal<O: ops::AGreaterEqual<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::a_greater_equal_of(self.inner(), other) }
}

/// Return true if a temporal integer is always less than an integer.
///
/// Over each operand type `ops::AGreaterThan` is implemented for.
#[doc(alias = "always_gt_tint_int")]
#[doc(alias = "always_gt_temporal_temporal")]
pub fn a_greater_than<O: ops::AGreaterThan<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::a_greater_than_of(self.inner(), other) }
}

/// Return true if a temporal integer is always less than or equal to an integer.
///
/// Over each operand type `ops::ALessEqual` is implemented for.
#[doc(alias = "always_le_tint_int")]
#[doc(alias = "always_le_temporal_temporal")]
pub fn a_less_equal<O: ops::ALessEqual<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::a_less_equal_of(self.inner(), other) }
}

/// Return true if a temporal integer is always less than an integer.
///
/// Over each operand type `ops::ALessThan` is implemented for.
#[doc(alias = "always_lt_tint_int")]
#[doc(alias = "always_lt_temporal_temporal")]
pub fn a_less_than<O: ops::ALessThan<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::a_less_than_of(self.inner(), other) }
}

/// Return true if a temporal integer is always different from an integer.
///
/// Over each operand type `ops::ANotEqual` is implemented for.
#[doc(alias = "always_ne_tint_int")]
#[doc(alias = "always_ne_temporal_temporal")]
pub fn a_not_equal<O: ops::ANotEqual<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::a_not_equal_of(self.inner(), other) }
}

/// Return 1 if a temporal number always lies in a temporal box, 0 if not, and -1 on error.
///
/// Over each operand type `ops::AOverlaps` is implemented for.
#[doc(alias = "always_overlaps_tnumber_tbox")]
#[doc(alias = "always_overlaps_temporal_temporal")]
pub fn a_overlaps<O: ops::AOverlaps<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::a_overlaps_of(self.inner(), other) }
}

/// Return true if the bounding box of a temporal number and a temporal box are adjacent.
///
/// Over each operand type `ops::Adjacent` is implemented for.
#[doc(alias = "adjacent_tnumber_numspan")]
#[doc(alias = "adjacent_tnumber_tbox")]
#[doc(alias = "adjacent_tnumber_tnumber")]
#[doc(alias = "adjacent_temporal_tstzspan")]
#[doc(alias = "adjacent_temporal_tstzspanset")]
pub fn adjacent<O: ops::Adjacent<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::adjacent_of(self.inner(), other) }
}

/// Return true if a temporal number is after a temporal box.
///
/// Over each operand type `ops::After` is implemented for.
#[doc(alias = "after_tnumber_tbox")]
#[doc(alias = "after_tnumber_tnumber")]
#[doc(alias = "after_temporal_tstzspan")]
#[doc(alias = "after_temporal_tstzspanset")]
pub fn after<O: ops::After<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::after_of(self.inner(), other) }
}

/// Return true if a temporal integer is always equal to an integer.
///
/// Over each operand type `ops::AlwaysEqual` is implemented for.
#[doc(alias = "always_eq_tint_int")]
#[doc(alias = "always_eq_temporal_temporal")]
pub fn always_equal<O: ops::AlwaysEqual<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::always_equal_of(self.inner(), other) }
}

/// Return true if a temporal integer is always less than or equal to an integer.
///
/// Over each operand type `ops::AlwaysGreaterEqual` is implemented for.
#[doc(alias = "always_ge_tint_int")]
#[doc(alias = "always_ge_temporal_temporal")]
pub fn always_greater_equal<O: ops::AlwaysGreaterEqual<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::always_greater_equal_of(self.inner(), other) }
}

/// Return true if a temporal integer is always less than an integer.
///
/// Over each operand type `ops::AlwaysGreaterThan` is implemented for.
#[doc(alias = "always_gt_tint_int")]
#[doc(alias = "always_gt_temporal_temporal")]
pub fn always_greater_than<O: ops::AlwaysGreaterThan<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::always_greater_than_of(self.inner(), other) }
}

/// Return true if a temporal integer is always less than or equal to an integer.
///
/// Over each operand type `ops::AlwaysLessEqual` is implemented for.
#[doc(alias = "always_le_tint_int")]
#[doc(alias = "always_le_temporal_temporal")]
pub fn always_less_equal<O: ops::AlwaysLessEqual<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::always_less_equal_of(self.inner(), other) }
}

/// Return true if a temporal integer is always less than an integer.
///
/// Over each operand type `ops::AlwaysLessThan` is implemented for.
#[doc(alias = "always_lt_tint_int")]
#[doc(alias = "always_lt_temporal_temporal")]
pub fn always_less_than<O: ops::AlwaysLessThan<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::always_less_than_of(self.inner(), other) }
}

/// Return true if a temporal integer is always different from an integer.
///
/// Over each operand type `ops::AlwaysNotEqual` is implemented for.
#[doc(alias = "always_ne_tint_int")]
#[doc(alias = "always_ne_temporal_temporal")]
pub fn always_not_equal<O: ops::AlwaysNotEqual<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::always_not_equal_of(self.inner(), other) }
}

/// Return 1 if a temporal number always lies in a temporal box, 0 if not, and -1 on error.
///
/// Over each operand type `ops::AlwaysOverlaps` is implemented for.
#[doc(alias = "always_overlaps_tnumber_tbox")]
#[doc(alias = "always_overlaps_temporal_temporal")]
pub fn always_overlaps<O: ops::AlwaysOverlaps<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::always_overlaps_of(self.inner(), other) }
}

/// Return true if a temporal number is before a temporal box.
///
/// Over each operand type `ops::Before` is implemented for.
#[doc(alias = "before_tnumber_tbox")]
#[doc(alias = "before_tnumber_tnumber")]
#[doc(alias = "before_temporal_tstzspan")]
#[doc(alias = "before_temporal_tstzspanset")]
pub fn before<O: ops::Before<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::before_of(self.inner(), other) }
}

/// Return true if the bounding box of a temporal number is contained in a temporal box.
///
/// Over each operand type `ops::Contained` is implemented for.
#[doc(alias = "contained_tnumber_numspan")]
#[doc(alias = "contained_tnumber_tbox")]
#[doc(alias = "contained_tnumber_tnumber")]
#[doc(alias = "contained_temporal_tstzspan")]
#[doc(alias = "contained_temporal_tstzspanset")]
pub fn contained<O: ops::Contained<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::contained_of(self.inner(), other) }
}

/// Return true if a temporal integer is ever equal to an integer.
///
/// Over each operand type `ops::EEqual` is implemented for.
#[doc(alias = "ever_eq_tint_int")]
#[doc(alias = "ever_eq_temporal_temporal")]
pub fn e_equal<O: ops::EEqual<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::e_equal_of(self.inner(), other) }
}

/// Return true if a temporal integer is ever less than or equal to an integer.
///
/// Over each operand type `ops::EGreaterEqual` is implemented for.
#[doc(alias = "ever_ge_tint_int")]
#[doc(alias = "ever_ge_temporal_temporal")]
pub fn e_greater_equal<O: ops::EGreaterEqual<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::e_greater_equal_of(self.inner(), other) }
}

/// Return true if a temporal integer is ever less than an integer.
///
/// Over each operand type `ops::EGreaterThan` is implemented for.
#[doc(alias = "ever_gt_tint_int")]
#[doc(alias = "ever_gt_temporal_temporal")]
pub fn e_greater_than<O: ops::EGreaterThan<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::e_greater_than_of(self.inner(), other) }
}

/// Return true if a temporal integer is ever less than or equal to an integer.
///
/// Over each operand type `ops::ELessEqual` is implemented for.
#[doc(alias = "ever_le_tint_int")]
#[doc(alias = "ever_le_temporal_temporal")]
pub fn e_less_equal<O: ops::ELessEqual<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::e_less_equal_of(self.inner(), other) }
}

/// Return true if a temporal integer is ever less than an integer.
///
/// Over each operand type `ops::ELessThan` is implemented for.
#[doc(alias = "ever_lt_tint_int")]
#[doc(alias = "ever_lt_temporal_temporal")]
pub fn e_less_than<O: ops::ELessThan<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::e_less_than_of(self.inner(), other) }
}

/// Return true if a temporal integer is ever different from an integer.
///
/// Over each operand type `ops::ENotEqual` is implemented for.
#[doc(alias = "ever_ne_tint_int")]
#[doc(alias = "ever_ne_temporal_temporal")]
pub fn e_not_equal<O: ops::ENotEqual<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::e_not_equal_of(self.inner(), other) }
}

/// Return 1 if a temporal number ever lies in a temporal box, 0 if not, and -1 on error.
///
/// Over each operand type `ops::EOverlaps` is implemented for.
#[doc(alias = "ever_overlaps_tnumber_tbox")]
#[doc(alias = "ever_overlaps_temporal_temporal")]
pub fn e_overlaps<O: ops::EOverlaps<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::e_overlaps_of(self.inner(), other) }
}

/// Return true if a temporal integer is ever equal to an integer.
///
/// Over each operand type `ops::EverEqual` is implemented for.
#[doc(alias = "ever_eq_tint_int")]
#[doc(alias = "ever_eq_temporal_temporal")]
pub fn ever_equal<O: ops::EverEqual<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::ever_equal_of(self.inner(), other) }
}

/// Return true if a temporal integer is ever less than or equal to an integer.
///
/// Over each operand type `ops::EverGreaterEqual` is implemented for.
#[doc(alias = "ever_ge_tint_int")]
#[doc(alias = "ever_ge_temporal_temporal")]
pub fn ever_greater_equal<O: ops::EverGreaterEqual<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::ever_greater_equal_of(self.inner(), other) }
}

/// Return true if a temporal integer is ever less than an integer.
///
/// Over each operand type `ops::EverGreaterThan` is implemented for.
#[doc(alias = "ever_gt_tint_int")]
#[doc(alias = "ever_gt_temporal_temporal")]
pub fn ever_greater_than<O: ops::EverGreaterThan<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::ever_greater_than_of(self.inner(), other) }
}

/// Return true if a temporal integer is ever less than or equal to an integer.
///
/// Over each operand type `ops::EverLessEqual` is implemented for.
#[doc(alias = "ever_le_tint_int")]
#[doc(alias = "ever_le_temporal_temporal")]
pub fn ever_less_equal<O: ops::EverLessEqual<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::ever_less_equal_of(self.inner(), other) }
}

/// Return true if a temporal integer is ever less than an integer.
///
/// Over each operand type `ops::EverLessThan` is implemented for.
#[doc(alias = "ever_lt_tint_int")]
#[doc(alias = "ever_lt_temporal_temporal")]
pub fn ever_less_than<O: ops::EverLessThan<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::ever_less_than_of(self.inner(), other) }
}

/// Return true if a temporal integer is ever different from an integer.
///
/// Over each operand type `ops::EverNotEqual` is implemented for.
#[doc(alias = "ever_ne_tint_int")]
#[doc(alias = "ever_ne_temporal_temporal")]
pub fn ever_not_equal<O: ops::EverNotEqual<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::ever_not_equal_of(self.inner(), other) }
}

/// Return 1 if a temporal number ever lies in a temporal box, 0 if not, and -1 on error.
///
/// Over each operand type `ops::EverOverlaps` is implemented for.
#[doc(alias = "ever_overlaps_tnumber_tbox")]
#[doc(alias = "ever_overlaps_temporal_temporal")]
pub fn ever_overlaps<O: ops::EverOverlaps<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::ever_overlaps_of(self.inner(), other) }
}

/// Return true if a temporal number is to the left of a number span.
///
/// Over each operand type `ops::Left` is implemented for.
#[doc(alias = "left_tnumber_numspan")]
#[doc(alias = "left_tnumber_tbox")]
#[doc(alias = "left_tnumber_tnumber")]
pub fn left<O: ops::Left<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::left_of(self.inner(), other) }
}

/// Return the nearest approach distance between a temporal integer and a temporal box.
///
/// Over each operand type `ops::Nad` is implemented for.
#[doc(alias = "nad_tint_int")]
#[doc(alias = "nad_tint_intspan")]
#[doc(alias = "nad_tint_tbox")]
#[doc(alias = "nad_tint_tint")]
pub fn nad<O: ops::Nad<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::nad_of(self.inner(), other) }
}

/// Return true if a temporal number is not before a temporal box.
///
/// Over each operand type `ops::Overafter` is implemented for.
#[doc(alias = "overafter_tnumber_tbox")]
#[doc(alias = "overafter_tnumber_tnumber")]
#[doc(alias = "overafter_temporal_tstzspan")]
#[doc(alias = "overafter_temporal_tstzspanset")]
pub fn overafter<O: ops::Overafter<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::overafter_of(self.inner(), other) }
}

/// Return true if a temporal number is not after a temporal box.
///
/// Over each operand type `ops::Overbefore` is implemented for.
#[doc(alias = "overbefore_tnumber_tbox")]
#[doc(alias = "overbefore_tnumber_tnumber")]
#[doc(alias = "overbefore_temporal_tstzspan")]
#[doc(alias = "overbefore_temporal_tstzspanset")]
pub fn overbefore<O: ops::Overbefore<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::overbefore_of(self.inner(), other) }
}

/// Return true if a temporal number does not extend to the right of a number span.
///
/// Over each operand type `ops::Overleft` is implemented for.
#[doc(alias = "overleft_tnumber_numspan")]
#[doc(alias = "overleft_tnumber_tbox")]
#[doc(alias = "overleft_tnumber_tnumber")]
pub fn overleft<O: ops::Overleft<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::overleft_of(self.inner(), other) }
}

/// Return true if a temporal number does not extend to the left of a number span.
///
/// Over each operand type `ops::Overright` is implemented for.
#[doc(alias = "overright_tnumber_numspan")]
#[doc(alias = "overright_tnumber_tbox")]
#[doc(alias = "overright_tnumber_tnumber")]
pub fn overright<O: ops::Overright<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::overright_of(self.inner(), other) }
}

/// Return true if a temporal number is to the right of a number span.
///
/// Over each operand type `ops::Right` is implemented for.
#[doc(alias = "right_tnumber_numspan")]
#[doc(alias = "right_tnumber_tbox")]
#[doc(alias = "right_tnumber_tnumber")]
pub fn right<O: ops::Right<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::right_of(self.inner(), other) }
}

/// Return true if the bounding box of a temporal number and a temporal box are equal in the common dimensions.
///
/// Over each operand type `ops::Same` is implemented for.
#[doc(alias = "same_tnumber_numspan")]
#[doc(alias = "same_tnumber_tbox")]
#[doc(alias = "same_tnumber_tnumber")]
#[doc(alias = "same_temporal_tstzspan")]
#[doc(alias = "same_temporal_tstzspanset")]
pub fn same<O: ops::Same<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::same_of(self.inner(), other) }
}

/// Return the temporal addition of a temporal integer and an integer.
///
/// Over each operand type `ops::TAdd` is implemented for.
#[doc(alias = "add_tint_int")]
#[doc(alias = "add_tnumber_tnumber")]
pub fn t_add<O: ops::TAdd<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_add_of(self.inner(), other) }
}

/// Return the temporal distance between a temporal integer and an integer.
///
/// Over each operand type `ops::TDistance` is implemented for.
#[doc(alias = "tdistance_tint_int")]
#[doc(alias = "tdistance_tnumber_tnumber")]
pub fn t_distance<O: ops::TDistance<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_distance_of(self.inner(), other) }
}

/// Return the temporal division of a temporal integer and an integer.
///
/// Over each operand type `ops::TDiv` is implemented for.
#[doc(alias = "div_tint_int")]
#[doc(alias = "div_tnumber_tnumber")]
pub fn t_div<O: ops::TDiv<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_div_of(self.inner(), other) }
}

/// Return the temporal equality of a temporal integer and an integer.
///
/// Over each operand type `ops::TEqual` is implemented for.
#[doc(alias = "teq_tint_int")]
#[doc(alias = "teq_temporal_temporal")]
pub fn t_equal<O: ops::TEqual<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_equal_of(self.inner(), other) }
}

/// Return the temporal greater than or equal to of a temporal integer and an integer.
///
/// Over each operand type `ops::TGreaterEqual` is implemented for.
#[doc(alias = "tge_tint_int")]
#[doc(alias = "tge_temporal_temporal")]
pub fn t_greater_equal<O: ops::TGreaterEqual<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_greater_equal_of(self.inner(), other) }
}

/// Return the temporal greater than of a temporal integer and an integer.
///
/// Over each operand type `ops::TGreaterThan` is implemented for.
#[doc(alias = "tgt_tint_int")]
#[doc(alias = "tgt_temporal_temporal")]
pub fn t_greater_than<O: ops::TGreaterThan<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_greater_than_of(self.inner(), other) }
}

/// Return the temporal less than or equal to of a temporal integer and an integer.
///
/// Over each operand type `ops::TLessEqual` is implemented for.
#[doc(alias = "tle_tint_int")]
#[doc(alias = "tle_temporal_temporal")]
pub fn t_less_equal<O: ops::TLessEqual<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_less_equal_of(self.inner(), other) }
}

/// Return the temporal less than of a temporal integer and an integer.
///
/// Over each operand type `ops::TLessThan` is implemented for.
#[doc(alias = "tlt_tint_int")]
#[doc(alias = "tlt_temporal_temporal")]
pub fn t_less_than<O: ops::TLessThan<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_less_than_of(self.inner(), other) }
}

/// Return the temporal multiplication of a temporal integer and an integer.
///
/// Over each operand type `ops::TMul` is implemented for.
#[doc(alias = "mul_tint_int")]
#[doc(alias = "mul_tnumber_tnumber")]
pub fn t_mul<O: ops::TMul<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_mul_of(self.inner(), other) }
}

/// Return the temporal inequality of a temporal integer and an integer.
///
/// Over each operand type `ops::TNotEqual` is implemented for.
#[doc(alias = "tne_tint_int")]
#[doc(alias = "tne_temporal_temporal")]
pub fn t_not_equal<O: ops::TNotEqual<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_not_equal_of(self.inner(), other) }
}

/// Return the temporal subtraction of a temporal integer and an integer.
///
/// Over each operand type `ops::TSub` is implemented for.
#[doc(alias = "sub_tint_int")]
#[doc(alias = "sub_tnumber_tnumber")]
pub fn t_sub<O: ops::TSub<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_sub_of(self.inner(), other) }
}

/// Return the temporal equality of a temporal integer and an integer.
///
/// Over each operand type `ops::TemporalEqual` is implemented for.
#[doc(alias = "teq_tint_int")]
#[doc(alias = "teq_temporal_temporal")]
pub fn temporal_equal<O: ops::TemporalEqual<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::temporal_equal_of(self.inner(), other) }
}

/// Return the temporal greater than or equal to of a temporal integer and an integer.
///
/// Over each operand type `ops::TemporalGreaterEqual` is implemented for.
#[doc(alias = "tge_tint_int")]
#[doc(alias = "tge_temporal_temporal")]
pub fn temporal_greater_equal<O: ops::TemporalGreaterEqual<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::temporal_greater_equal_of(self.inner(), other) }
}

/// Return the temporal greater than of a temporal integer and an integer.
///
/// Over each operand type `ops::TemporalGreaterThan` is implemented for.
#[doc(alias = "tgt_tint_int")]
#[doc(alias = "tgt_temporal_temporal")]
pub fn temporal_greater_than<O: ops::TemporalGreaterThan<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::temporal_greater_than_of(self.inner(), other) }
}

/// Return the temporal less than or equal to of a temporal integer and an integer.
///
/// Over each operand type `ops::TemporalLessEqual` is implemented for.
#[doc(alias = "tle_tint_int")]
#[doc(alias = "tle_temporal_temporal")]
pub fn temporal_less_equal<O: ops::TemporalLessEqual<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::temporal_less_equal_of(self.inner(), other) }
}

/// Return the temporal less than of a temporal integer and an integer.
///
/// Over each operand type `ops::TemporalLessThan` is implemented for.
#[doc(alias = "tlt_tint_int")]
#[doc(alias = "tlt_temporal_temporal")]
pub fn temporal_less_than<O: ops::TemporalLessThan<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::temporal_less_than_of(self.inner(), other) }
}

/// Return the temporal inequality of a temporal integer and an integer.
///
/// Over each operand type `ops::TemporalNotEqual` is implemented for.
#[doc(alias = "tne_tint_int")]
#[doc(alias = "tne_temporal_temporal")]
pub fn temporal_not_equal<O: ops::TemporalNotEqual<TInt>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::temporal_not_equal_of(self.inner(), other) }
}
}
};
}

tint_members!(TInt);
tint_members!(TIntInstant);
tint_members!(TIntSequence);
tint_members!(TIntSequenceSet);

temporal_from_ptr!(TInt; TIntInstant, TIntSequence, TIntSequenceSet);
