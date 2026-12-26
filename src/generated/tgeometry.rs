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

use super::{ops, STBox, TsTzSet, TsTzSpan, TsTzSpanSet};
use crate::{
    ParseError, TBool, TGeography, TGeomPoint, TGeometry, TGeometryInstant, TGeometrySequence,
    TGeometrySequenceSet, Temporal as _,
};
use chrono::{DateTime, TimeDelta, Utc};

/// The members the catalog gives TGeometry, as methods of each Rust type `$t` of the class.
macro_rules! tgeometry_members {
($t:ty) => {
impl $t {
methods! {

/// Return 1 if two temporal geos are always within a distance, 0 if not, -1 on error or if they do not intersect on time.
#[doc(alias = "adwithin_tgeo_tgeo")]
fn a_dwithin(&self, temp2: &impl crate::Temporal<Enum = TGeometry>, dist: f64, spheroid: bool) -> Option<i32> = adwithin_tgeo_tgeo(self.inner(), temp2.inner(), dist, spheroid) [no_answer];

/// Return the affine transformation of a temporal geo, which translates, rotates and scales it in one step.
#[doc(alias = "tgeo_affine")]
#[allow(clippy::too_many_arguments)]
fn affine(&self, a: impl Into<f64>, b: impl Into<f64>, c: impl Into<f64>, d: impl Into<f64>, e: impl Into<f64>, f: impl Into<f64>, g: impl Into<f64>, h: impl Into<f64>, i: impl Into<f64>, xoff: impl Into<f64>, yoff: impl Into<f64>, zoff: impl Into<f64>) -> TGeometry = tgeo_affine(self.inner(), Into::<f64>::into(a), Into::<f64>::into(b), Into::<f64>::into(c), Into::<f64>::into(d), Into::<f64>::into(e), Into::<f64>::into(f), Into::<f64>::into(g), Into::<f64>::into(h), Into::<f64>::into(i), Into::<f64>::into(xoff), Into::<f64>::into(yoff), Into::<f64>::into(zoff));

/// Restrict a temporal value to the instants after or equal a timestamptz.
#[doc(alias = "temporal_after_timestamptz")]
fn after_timestamptz(&self, t: DateTime<Utc>, strict: impl Into<bool>) -> Option<TGeometry> = temporal_after_timestamptz(self.inner(), t, Into::<bool>::into(strict));

/// Return 1 if two temporal geos are always within a distance, 0 if not, -1 on error or if they do not intersect on time.
///
/// The readable name of `a_dwithin`.
#[doc(alias = "adwithin_tgeo_tgeo")]
fn always_dwithin(&self, temp2: &impl crate::Temporal<Enum = TGeometry>, dist: f64, spheroid: bool) -> Option<i32> = adwithin_tgeo_tgeo(self.inner(), temp2.inner(), dist, spheroid) [no_answer];

/// Return the Well-Known Binary (WKB) representation of a temporal value.
#[doc(alias = "temporal_as_wkb")]
fn as_binary(&self, variant: impl Into<u8>) -> Vec<u8> = temporal_as_wkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

/// Return the Extended Well-Known Binary (EWKB) representation of a spatiotemporal value.
#[doc(alias = "tspatial_as_ewkb")]
fn as_ewkb(&self, variant: impl Into<u8>) -> Vec<u8> = tspatial_as_ewkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

/// Return the ASCII hex-encoded Extended Well-Known Binary (HexEWKB) representation of a spatiotemporal value.
#[doc(alias = "tspatial_as_hexewkb")]
fn as_hexewkb(&self, variant: impl Into<u8>) -> String = tspatial_as_hexewkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

/// Return a temporal value transformed to a temporal instant.
#[doc(alias = "temporal_as_tinstant")]
fn as_tinstant(&self) -> TGeometryInstant = temporal_as_tinstant(self.inner());

/// Return a temporal value transformed to a temporal sequence.
#[doc(alias = "temporal_as_tsequence")]
fn as_tsequence(&self, interp: &str) -> TGeometrySequence = temporal_as_tsequence(self.inner(), meos!(@call interptype_from_string(interp)));

/// Return a temporal value transformed to a temporal sequence set.
#[doc(alias = "temporal_as_tsequenceset")]
fn as_tsequenceset(&self, interp: &str) -> TGeometrySequenceSet = temporal_as_tsequenceset(self.inner(), meos!(@call interptype_from_string(interp)));

/// Return a temporal geo restricted to a geometry.
#[doc(alias = "tgeo_at_geom")]
fn at_geometry(&self, gs: &geos::Geometry) -> Option<TGeometry> = tgeo_at_geom(self.inner(), crate::call::Geometry(gs));

/// Return a temporal value restricted to its maximum base value.
#[doc(alias = "temporal_at_max")]
fn at_max(&self) -> Option<TGeometry> = temporal_at_max(self.inner());

/// Return a temporal value restricted to its minimum base value.
#[doc(alias = "temporal_at_min")]
fn at_min(&self) -> Option<TGeometry> = temporal_at_min(self.inner());

/// Return a temporal value restricted to a timestamptz.
#[doc(alias = "temporal_at_timestamptz")]
fn at_timestamptz(&self, t: DateTime<Utc>) -> Option<TGeometry> = temporal_at_timestamptz(self.inner(), t);

/// Return a temporal value restricted to a timestamptz set.
#[doc(alias = "temporal_at_tstzset")]
fn at_tstzset(&self, s: &TsTzSet) -> Option<TGeometry> = temporal_at_tstzset(self.inner(), s.inner());

/// Return a temporal value restricted to a timestamptz span.
#[doc(alias = "temporal_at_tstzspan")]
fn at_tstzspan(&self, s: &TsTzSpan) -> Option<TGeometry> = temporal_at_tstzspan(self.inner(), s.inner());

/// Return a temporal value restricted to a timestamptz span set.
#[doc(alias = "temporal_at_tstzspanset")]
fn at_tstzspanset(&self, ss: &TsTzSpanSet) -> Option<TGeometry> = temporal_at_tstzspanset(self.inner(), ss.inner());

/// Restrict a temporal value to the instants before or equal a timestamptz.
#[doc(alias = "temporal_before_timestamptz")]
fn before_timestamptz(&self, t: DateTime<Utc>, strict: impl Into<bool>) -> Option<TGeometry> = temporal_before_timestamptz(self.inner(), t, Into::<bool>::into(strict));

/// Delete a timestamp from a temporal value.
#[doc(alias = "temporal_delete_timestamptz")]
fn delete_timestamptz(&self, t: DateTime<Utc>, connect: impl Into<bool>) -> Option<TGeometry> = temporal_delete_timestamptz(self.inner(), t, Into::<bool>::into(connect));

/// Delete a timestamp set from a temporal value connecting the instants before and after the given timestamp, if any.
#[doc(alias = "temporal_delete_tstzset")]
fn delete_tstzset(&self, s: &TsTzSet, connect: impl Into<bool>) -> Option<TGeometry> = temporal_delete_tstzset(self.inner(), s.inner(), Into::<bool>::into(connect));

/// Delete a timestamptz span from a temporal value.
#[doc(alias = "temporal_delete_tstzspan")]
fn delete_tstzspan(&self, s: &TsTzSpan, connect: impl Into<bool>) -> Option<TGeometry> = temporal_delete_tstzspan(self.inner(), s.inner(), Into::<bool>::into(connect));

/// Delete a timestamptz span set from a temporal value.
#[doc(alias = "temporal_delete_tstzspanset")]
fn delete_tstzspanset(&self, ss: &TsTzSpanSet, connect: impl Into<bool>) -> Option<TGeometry> = temporal_delete_tstzspanset(self.inner(), ss.inner(), Into::<bool>::into(connect));

/// Return the derivative of a temporal value.
#[doc(alias = "temporal_derivative")]
fn derivative(&self) -> Option<TGeometry> = temporal_derivative(self.inner());

/// Return a temporal float/point simplified using the Douglas-Peucker line simplification algorithm.
#[doc(alias = "temporal_douglas_peucker_simplify")]
fn douglas_peucker_simplify(&self, dist: impl Into<f64>, syncdist: impl Into<bool>) -> TGeometry = temporal_douglas_peucker_simplify(self.inner(), Into::<f64>::into(dist), Into::<bool>::into(syncdist));

/// Return 1 if two temporal geos are ever within a distance, 0 if not, -1 on error or if they do not intersect on time.
#[doc(alias = "edwithin_tgeo_tgeo")]
fn e_dwithin(&self, temp2: &impl crate::Temporal<Enum = TGeometry>, dist: f64, spheroid: bool) -> Option<i32> = edwithin_tgeo_tgeo(self.inner(), temp2.inner(), dist, spheroid) [no_answer];

/// Return a copy of the end sequence of a temporal sequence (set).
#[doc(alias = "temporal_end_sequence")]
fn end_sequence(&self) -> TGeometrySequence = temporal_end_sequence(self.inner());

/// Return the end timestamptz of a temporal value.
#[doc(alias = "temporal_end_timestamptz")]
fn end_timestamptz(&self) -> DateTime<Utc> = temporal_end_timestamptz(self.inner());

/// Return 1 if two temporal geos are ever within a distance, 0 if not, -1 on error or if they do not intersect on time.
///
/// The readable name of `e_dwithin`.
#[doc(alias = "edwithin_tgeo_tgeo")]
fn ever_dwithin(&self, temp2: &impl crate::Temporal<Enum = TGeometry>, dist: f64, spheroid: bool) -> Option<i32> = edwithin_tgeo_tgeo(self.inner(), temp2.inner(), dist, spheroid) [no_answer];

/// EKF-based outlier filtering for temporal floats/points.
#[doc(alias = "temporal_extended_kalman_filter")]
fn extended_kalman_filter(&self, gate: impl Into<f64>, q: impl Into<f64>, variance: impl Into<f64>, to_drop: impl Into<bool>) -> TGeometry = temporal_extended_kalman_filter(self.inner(), Into::<f64>::into(gate), Into::<f64>::into(q), Into::<f64>::into(variance), Into::<bool>::into(to_drop));

/// Return a temporal geo with no Z, as PostGIS @p ST_Force2D does for a geometry, of the same type and interpolation.
#[doc(alias = "tgeo_force2d")]
fn force2_d(&self) -> TGeometry = tgeo_force2d(self.inner());

/// Return a temporal geo with a Z, as PostGIS @p ST_Force3D does for a geometry, of the same type and interpolation.
#[doc(alias = "tgeo_force3d")]
fn force3_d(&self, zvalue: impl Into<f64>) -> TGeometry = tgeo_force3d(self.inner(), Into::<f64>::into(zvalue));

/// Return a temporal geo discrete sequence from a geometry/geography and a timestamptz set.
#[doc(alias = "tgeoseq_from_base_tstzset")]
fn from_base_tstzset(gs: &geos::Geometry, s: &TsTzSet) -> TGeometrySequence = tgeoseq_from_base_tstzset(crate::call::Geometry(gs), s.inner());

/// Return a temporal geo sequence from a geometry/geography and a timestamptz span.
#[doc(alias = "tgeoseq_from_base_tstzspan")]
fn from_base_tstzspan(gs: &geos::Geometry, s: &TsTzSpan, interp: &str) -> TGeometrySequence = tgeoseq_from_base_tstzspan(crate::call::Geometry(gs), s.inner(), meos!(@call interptype_from_string(interp)));

/// Return a temporal geo sequence set from a point and a timestamptz span set.
#[doc(alias = "tgeoseqset_from_base_tstzspanset")]
fn from_base_tstzspanset(gs: &geos::Geometry, ss: &TsTzSpanSet, interp: &str) -> TGeometrySequenceSet = tgeoseqset_from_base_tstzspanset(crate::call::Geometry(gs), ss.inner(), meos!(@call interptype_from_string(interp)));

/// Return a temporal value from its Well-Known Binary (WKB) representation.
#[doc(alias = "temporal_from_wkb")]
fn from_binary(wkb: &[u8]) -> Result<TGeometry, ParseError> = temporal_from_wkb(wkb, wkb.len()) [read];

/// Return a temporal geometry from its Well-Known Text (WKT) representation.
#[doc(alias = "tgeometry_in")]
fn from_text(str: &str) -> Result<TGeometry, ParseError> = tgeometry_in(str) [read str];

/// Return the 64-bit hash value of a temporal value using a seed.
#[doc(alias = "temporal_hash_extended")]
fn hash_extended(&self, seed: impl Into<u64>) -> u64 = temporal_hash_extended(self.inner(), Into::<u64>::into(seed));

/// Return true if the start instant of a temporal value is inclusive.
#[doc(alias = "temporal_lower_inc")]
fn lower_inc(&self) -> bool = temporal_lower_inc(self.inner());

/// Return a temporal instant geo from a geometry and a timestamptz.
#[doc(alias = "tgeoinst_make")]
fn make(gs: &geos::Geometry, t: DateTime<Utc>) -> TGeometryInstant = tgeoinst_make(crate::call::Geometry(gs), t);

/// Return a temporal float/point simplified using a single-pass Douglas-Peucker line simplification algorithm.
#[doc(alias = "temporal_max_dist_simplify")]
fn max_dist_simplify(&self, dist: impl Into<f64>, syncdist: impl Into<bool>) -> TGeometry = temporal_max_dist_simplify(self.inner(), Into::<f64>::into(dist), Into::<bool>::into(syncdist));

/// Return the size in bytes of a temporal value.
#[doc(alias = "temporal_mem_size")]
fn mem_size(&self) -> i32 = temporal_mem_size(self.inner());

/// Merge two temporal values.
#[doc(alias = "temporal_merge")]
fn merge(&self, temp2: &impl crate::Temporal<Enum = TGeometry>) -> Option<TGeometry> = temporal_merge(self.inner(), temp2.inner());

/// Return an array of spans obtained by merging the boxes of the consecutive instants or segments of a temporal value, each time the consecutive pair whose union adds the least size to theirs, until a box holds on average a number of them.
#[doc(alias = "temporal_merge_each_n_spans")]
fn merge_each_n_spans(&self, elem_count: impl Into<i32>) -> Vec<TsTzSpan> = temporal_merge_each_n_spans(self.inner(), Into::<i32>::into(elem_count), &raw mut count) [block count];

/// Return an array of spatiotemporal boxes obtained by merging the boxes of the consecutive instants or segments of a temporal geo, each time the consecutive pair whose union adds the least size to theirs, until a box holds on average a number of them.
#[doc(alias = "tgeo_merge_each_n_stboxes")]
fn merge_each_n_stboxes(&self, elem_count: impl Into<i32>) -> Vec<STBox> = tgeo_merge_each_n_stboxes(self.inner(), Into::<i32>::into(elem_count), &raw mut count) [block count];

/// Return an array of N spans obtained by merging the boxes of the consecutive instants or segments of a temporal value, each time the consecutive pair whose union adds the least size to theirs.
#[doc(alias = "temporal_merge_n_spans")]
fn merge_n_spans(&self, span_count: impl Into<i32>) -> Vec<TsTzSpan> = temporal_merge_n_spans(self.inner(), Into::<i32>::into(span_count), &raw mut count) [block count];

/// Return an array of N spatiotemporal boxes obtained by merging the boxes of the consecutive instants or segments of a temporal geo, each time the consecutive pair whose union adds the least size to theirs.
#[doc(alias = "tgeo_merge_n_stboxes")]
fn merge_n_stboxes(&self, box_count: impl Into<i32>) -> Vec<STBox> = tgeo_merge_n_stboxes(self.inner(), Into::<i32>::into(box_count), &raw mut count) [block count];

/// Return an array of spans obtained by merging the boxes of the consecutive instants or segments of a temporal value into those a query of the extents of a query box is expected to read least.
#[doc(alias = "temporal_merge_query_spans")]
fn merge_query_spans(&self, query: &TsTzSpan) -> Vec<TsTzSpan> = temporal_merge_query_spans(self.inner(), query.inner(), &raw mut count) [block count];

/// Return an array of spatiotemporal boxes obtained by merging the boxes of the consecutive instants or segments of a temporal geo into those a query of the extents of a query box is expected to read least.
#[doc(alias = "tgeo_merge_query_stboxes")]
fn merge_query_stboxes(&self, query: &STBox) -> Vec<STBox> = tgeo_merge_query_stboxes(self.inner(), query.inner(), &raw mut count) [block count];

/// Return a temporal float/point sequence simplified ensuring that consecutive values are at least a given distance apart.
#[doc(alias = "temporal_min_dist_simplify")]
fn min_dist_simplify(&self, dist: impl Into<f64>) -> TGeometry = temporal_min_dist_simplify(self.inner(), Into::<f64>::into(dist));

/// Return a temporal float/point sequence simplified ensuring that consecutive values are at least a certain time interval apart.
#[doc(alias = "temporal_min_time_delta_simplify")]
fn min_time_delta_simplify(&self, mint: TimeDelta) -> TGeometry = temporal_min_time_delta_simplify(self.inner(), mint);

/// Return a temporal geo restricted to the complement of a geometry.
#[doc(alias = "tgeo_minus_geom")]
fn minus_geometry(&self, gs: &geos::Geometry) -> Option<TGeometry> = tgeo_minus_geom(self.inner(), crate::call::Geometry(gs));

/// Return a temporal value restricted to the complement of its maximum base value.
#[doc(alias = "temporal_minus_max")]
fn minus_max(&self) -> Option<TGeometry> = temporal_minus_max(self.inner());

/// Return a temporal value restricted to the complement of its minimum base value.
#[doc(alias = "temporal_minus_min")]
fn minus_min(&self) -> Option<TGeometry> = temporal_minus_min(self.inner());

/// Return a temporal value restricted to the complement of a timestamptz.
#[doc(alias = "temporal_minus_timestamptz")]
fn minus_timestamptz(&self, t: DateTime<Utc>) -> Option<TGeometry> = temporal_minus_timestamptz(self.inner(), t);

/// Return a temporal value restricted to the complement of a timestamptz set.
#[doc(alias = "temporal_minus_tstzset")]
fn minus_tstzset(&self, s: &TsTzSet) -> Option<TGeometry> = temporal_minus_tstzset(self.inner(), s.inner());

/// Return a temporal value restricted to the complement of a timestamptz span.
#[doc(alias = "temporal_minus_tstzspan")]
fn minus_tstzspan(&self, s: &TsTzSpan) -> Option<TGeometry> = temporal_minus_tstzspan(self.inner(), s.inner());

/// Return a temporal value restricted to the complement of a timestamptz span set.
#[doc(alias = "temporal_minus_tstzspanset")]
fn minus_tstzspanset(&self, ss: &TsTzSpanSet) -> Option<TGeometry> = temporal_minus_tstzspanset(self.inner(), ss.inner());

/// Return the number of sequences of a temporal sequence (set).
#[doc(alias = "temporal_num_sequences")]
fn num_sequences(&self) -> i32 = temporal_num_sequences(self.inner());

/// Return the occurrence of a temporal value at an origin.
#[doc(alias = "temporal_occurrence")]
fn occurrence(&self, reference: DateTime<Utc>, origin: DateTime<Utc>) -> TGeometry = temporal_occurrence(self.inner(), reference, origin);

/// Return the origins at which the occurrence of a temporal value meets a period.
#[doc(alias = "temporal_occurrence_origins")]
fn occurrence_origins(&self, reference: DateTime<Utc>, origins: &TsTzSet, s: &TsTzSpan) -> Option<TsTzSet> = temporal_occurrence_origins(self.inner(), reference, origins.inner(), s.inner());

/// Return a temporal value with the instants a reachability walk keeps.
#[doc(alias = "temporal_reachability_filter")]
fn reachability_filter(&self, maxspeed: impl Into<f64>) -> Option<TGeometry> = temporal_reachability_filter(self.inner(), Into::<f64>::into(maxspeed));

/// Return a temporal geo rotated counter-clockwise around a point.
#[doc(alias = "tgeo_rotate")]
fn rotate(&self, angle: impl Into<f64>, x0: impl Into<f64>, y0: impl Into<f64>) -> TGeometry = tgeo_rotate(self.inner(), Into::<f64>::into(angle), Into::<f64>::into(x0), Into::<f64>::into(y0));

/// Return a temporal geo rotated counter-clockwise around a point geometry.
#[doc(alias = "tgeo_rotate_origin")]
fn rotate_origin(&self, angle: impl Into<f64>, origin: &geos::Geometry) -> TGeometry = tgeo_rotate_origin(self.inner(), Into::<f64>::into(angle), crate::call::Geometry(origin));

/// Return a temporal geo rotated counter-clockwise around the x axis.
#[doc(alias = "tgeo_rotate_x")]
fn rotate_x(&self, angle: impl Into<f64>) -> TGeometry = tgeo_rotate_x(self.inner(), Into::<f64>::into(angle));

/// Return a temporal geo rotated counter-clockwise around the y axis.
#[doc(alias = "tgeo_rotate_y")]
fn rotate_y(&self, angle: impl Into<f64>) -> TGeometry = tgeo_rotate_y(self.inner(), Into::<f64>::into(angle));

/// Return a temporal geo rotated counter-clockwise around the z axis.
#[doc(alias = "tgeo_rotate_z")]
fn rotate_z(&self, angle: impl Into<f64>) -> TGeometry = tgeo_rotate_z(self.inner(), Into::<f64>::into(angle));

/// Scale a temporal geo by the given factors along the x, y, and z axes.
#[doc(alias = "tgeo_scale")]
fn scale(&self, xfactor: impl Into<f64>, yfactor: impl Into<f64>, zfactor: impl Into<f64>) -> TGeometry = tgeo_scale(self.inner(), Into::<f64>::into(xfactor), Into::<f64>::into(yfactor), Into::<f64>::into(zfactor));

/// Return a temporal geo scaled by the factors a point states.
#[doc(alias = "tgeo_scale_geo")]
fn scale_geo(&self, scale: &geos::Geometry) -> Option<TGeometry> = tgeo_scale_geo(self.inner(), crate::call::Geometry(scale));

/// Return a temporal geo scaled by the factors a point states, about a point geometry.
#[doc(alias = "tgeo_scale_geo_origin")]
fn scale_geo_origin(&self, scale: &geos::Geometry, sorigin: &geos::Geometry) -> Option<TGeometry> = tgeo_scale_geo_origin(self.inner(), crate::call::Geometry(scale), crate::call::Geometry(sorigin));

/// Return the segments that have at most a given duration.
#[doc(alias = "temporal_segment_max_duration")]
fn segment_max_duration(&self, duration: TimeDelta, strict: impl Into<bool>) -> Option<TGeometrySequenceSet> = temporal_segment_max_duration(self.inner(), duration, Into::<bool>::into(strict));

/// Return the segments that have at least a given duration.
#[doc(alias = "temporal_segment_min_duration")]
fn segment_min_duration(&self, duration: TimeDelta, strict: impl Into<bool>) -> Option<TGeometrySequenceSet> = temporal_segment_min_duration(self.inner(), duration, Into::<bool>::into(strict));

/// Return a copy of the n-th sequence of a temporal sequence (set).
#[doc(alias = "temporal_sequence_n")]
fn sequence_n(&self, i: impl Into<i32>) -> Option<TGeometrySequence> = temporal_sequence_n(self.inner(), Into::<i32>::into(i));

/// Return an array of copies of the sequences of a temporal sequence (set).
#[doc(alias = "temporal_sequences")]
fn sequences(&self) -> Vec<TGeometrySequence> = temporal_sequences(self.inner(), &raw mut count) [array count];

/// Return a temporal value transformed to an interpolation.
#[doc(alias = "temporal_set_interp")]
fn set_interp(&self, interp: &str) -> TGeometry = temporal_set_interp(self.inner(), meos!(@call interptype_from_string(interp)));

/// Return a spatiotemporal value with the coordinates set to an SRID.
#[doc(alias = "tspatial_set_srid")]
fn set_srid(&self, srid: impl Into<i32>) -> TGeometry = tspatial_set_srid(self.inner(), Into::<i32>::into(srid));

/// Return the sort key of a temporal value.
#[doc(alias = "temporal_sortkey")]
fn sortkey(&self) -> Vec<u8> = temporal_sortkey(self.inner(), &raw mut size_out) [sized size_out];

/// Return the spatiotemporal boxes of a temporal geo split with respect to a space grid.
#[doc(alias = "tgeo_space_boxes")]
fn space_boxes(&self, xsize: impl Into<f64>, ysize: impl Into<f64>, zsize: impl Into<f64>, sorigin: &geos::Geometry, bitmatrix: impl Into<bool>, border_inc: impl Into<bool>) -> Vec<STBox> = tgeo_space_boxes(self.inner(), Into::<f64>::into(xsize), Into::<f64>::into(ysize), Into::<f64>::into(zsize), crate::call::Geometry(sorigin), Into::<bool>::into(bitmatrix), Into::<bool>::into(border_inc), &raw mut count) [block count];

/// Return the spatiotemporal boxes of a temporal point split with respect to a space and a time grid.
#[doc(alias = "tgeo_space_time_boxes")]
#[allow(clippy::too_many_arguments)]
fn space_time_boxes(&self, xsize: impl Into<f64>, ysize: impl Into<f64>, zsize: impl Into<f64>, duration: TimeDelta, sorigin: &geos::Geometry, torigin: DateTime<Utc>, bitmatrix: impl Into<bool>, border_inc: impl Into<bool>) -> Vec<STBox> = tgeo_space_time_boxes(self.inner(), Into::<f64>::into(xsize), Into::<f64>::into(ysize), Into::<f64>::into(zsize), duration, crate::call::Geometry(sorigin), torigin, Into::<bool>::into(bitmatrix), Into::<bool>::into(border_inc), &raw mut count) [block count];

/// Return the space-time volume of a temporal geo that is not a point, the integral of its area over its time.
#[doc(alias = "tgeo_space_time_volume")]
fn space_time_volume(&self) -> Option<f64> = tgeo_space_time_volume(self.inner(), true) [no_answer];

/// Return an array of spans from the instants or segments of a temporal value.
#[doc(alias = "temporal_spans")]
fn spans(&self) -> Vec<TsTzSpan> = temporal_spans(self.inner(), &raw mut count) [block count];

/// Return an array of spans obtained by merging consecutive instants or segments of a temporal value.
#[doc(alias = "temporal_split_each_n_spans")]
fn split_each_n_spans(&self, elem_count: impl Into<i32>) -> Vec<TsTzSpan> = temporal_split_each_n_spans(self.inner(), Into::<i32>::into(elem_count), &raw mut count) [block count];

/// Return an array of spatiotemporal boxes obtained by merging consecutive instants or segments of a temporal geo.
#[doc(alias = "tgeo_split_each_n_stboxes")]
fn split_each_n_stboxes(&self, elem_count: impl Into<i32>) -> Vec<STBox> = tgeo_split_each_n_stboxes(self.inner(), Into::<i32>::into(elem_count), &raw mut count) [block count];

/// Return an array of N spans obtained by merging consecutive instants or segments of a temporal value.
#[doc(alias = "temporal_split_n_spans")]
fn split_n_spans(&self, span_count: impl Into<i32>) -> Vec<TsTzSpan> = temporal_split_n_spans(self.inner(), Into::<i32>::into(span_count), &raw mut count) [block count];

/// Return an array of N spatiotemporal boxes obtained by merging consecutive instants or segments of a temporal geo.
#[doc(alias = "tgeo_split_n_stboxes")]
fn split_n_stboxes(&self, box_count: impl Into<i32>) -> Vec<STBox> = tgeo_split_n_stboxes(self.inner(), Into::<i32>::into(box_count), &raw mut count) [block count];

/// Return a copy of the start sequence of a temporal sequence (set).
#[doc(alias = "temporal_start_sequence")]
fn start_sequence(&self) -> TGeometrySequence = temporal_start_sequence(self.inner());

/// Return the start timestamptz of a temporal value.
#[doc(alias = "temporal_start_timestamptz")]
fn start_timestamptz(&self) -> DateTime<Utc> = temporal_start_timestamptz(self.inner());

/// Return a temporal Boolean that states whether two temporal geos are within a distance.
#[doc(alias = "tdwithin_tgeo_tgeo")]
fn t_dwithin(&self, temp2: &impl crate::Temporal<Enum = TGeometry>, dist: f64, spheroid: bool) -> Option<TBool> = tdwithin_tgeo_tgeo(self.inner(), temp2.inner(), dist, spheroid);

/// Return a temporal Boolean that states whether two temporal geos are within a distance.
///
/// The readable name of `t_dwithin`.
#[doc(alias = "tdwithin_tgeo_tgeo")]
fn temporal_dwithin(&self, temp2: &impl crate::Temporal<Enum = TGeometry>, dist: f64, spheroid: bool) -> Option<TBool> = tdwithin_tgeo_tgeo(self.inner(), temp2.inner(), dist, spheroid);

/// Return the spatiotemporal boxes of a temporal geo split with respect to a time grid.
#[doc(alias = "tgeo_time_boxes")]
fn time_boxes(&self, duration: TimeDelta, torigin: DateTime<Utc>, bitmatrix: impl Into<bool>, border_inc: impl Into<bool>) -> Vec<STBox> = tgeo_time_boxes(self.inner(), duration, torigin, Into::<bool>::into(bitmatrix), Into::<bool>::into(border_inc), &raw mut count) [block count];

/// Return in last argument the n-th distinct timestamptz of a temporal value.
#[doc(alias = "temporal_timestamptz_n")]
fn timestamptz_n(&self, n: impl Into<i32>) -> Option<DateTime<Utc>> = temporal_timestamptz_n(self.inner(), Into::<i32>::into(n), &raw mut result) [found result];

/// Convert a spatiotemporal value into a spatiotemporal box.
#[doc(alias = "tspatial_to_stbox")]
fn to_stbox(&self) -> STBox = tspatial_to_stbox(self.inner());

/// Return a temporal geography from a temporal geometry.
#[doc(alias = "tgeometry_to_tgeography")]
fn to_tgeography(&self) -> TGeography = tgeometry_to_tgeography(self.inner());

/// Return a temporal geometry point from a temporal geometry.
#[doc(alias = "tgeometry_to_tgeompoint")]
fn to_tgeompoint(&self) -> TGeomPoint = tgeometry_to_tgeompoint(self.inner());

/// Return the bounding period of a temporal value.
#[doc(alias = "temporal_to_tstzspan")]
fn to_tstzspan(&self) -> TsTzSpan = temporal_to_tstzspan(self.inner());

/// Return a temporal value with the precision set to time bins.
#[doc(alias = "temporal_tprecision")]
fn tprecision(&self, duration: TimeDelta, torigin: DateTime<Utc>) -> TGeometry = temporal_tprecision(self.inner(), duration, torigin);

/// Return a spatiotemporal value transformed to another SRID using a pipeline.
#[doc(alias = "tspatial_transform_pipeline")]
fn transform_pipeline(&self, pipelinestr: &str, srid: impl Into<i32>, is_forward: impl Into<bool>) -> TGeometry = tspatial_transform_pipeline(self.inner(), pipelinestr, Into::<i32>::into(srid), Into::<bool>::into(is_forward));

/// Return a temporal geo translated by the given offsets.
#[doc(alias = "tgeo_translate")]
fn translate(&self, deltax: impl Into<f64>, deltay: impl Into<f64>, deltaz: impl Into<f64>) -> TGeometry = tgeo_translate(self.inner(), Into::<f64>::into(deltax), Into::<f64>::into(deltay), Into::<f64>::into(deltaz));

/// Return a temporal geo translated and then scaled.
#[doc(alias = "tgeo_transscale")]
fn transscale(&self, deltax: impl Into<f64>, deltay: impl Into<f64>, xfactor: impl Into<f64>, yfactor: impl Into<f64>) -> TGeometry = tgeo_transscale(self.inner(), Into::<f64>::into(deltax), Into::<f64>::into(deltay), Into::<f64>::into(xfactor), Into::<f64>::into(yfactor));

/// Return a temporal value sampled according to time bins.
#[doc(alias = "temporal_tsample")]
fn tsample(&self, duration: TimeDelta, torigin: DateTime<Utc>, interp: &str) -> Option<TGeometry> = temporal_tsample(self.inner(), duration, torigin, meos!(@call interptype_from_string(interp)));

/// Return true if the end instant of a temporal value is inclusive.
#[doc(alias = "temporal_upper_inc")]
fn upper_inc(&self) -> bool = temporal_upper_inc(self.inner());
}

/// Return 1 if a geometry always contains a temporal geo, 0 if not, and -1 on error.
///
/// Over each operand type `ops::AContains` is implemented for.
#[doc(alias = "acontains_tgeo_geo")]
#[doc(alias = "acontains_tgeo_tgeo")]
pub fn a_contains<O: ops::AContains<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::a_contains_of(self.inner(), other) }
}

/// Return 1 if a geometry always covers a temporal geo, 0 if not, and -1 on error.
///
/// Over each operand type `ops::ACovers` is implemented for.
#[doc(alias = "acovers_tgeo_geo")]
#[doc(alias = "acovers_tgeo_tgeo")]
pub fn a_covers<O: ops::ACovers<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::a_covers_of(self.inner(), other) }
}

/// Return 1 if a temporal geometry and a geometry are always disjoint, 0 if not, and -1 on error.
///
/// Over each operand type `ops::ADisjoint` is implemented for.
#[doc(alias = "adisjoint_tgeo_geo")]
#[doc(alias = "adisjoint_tgeo_tgeo")]
pub fn a_disjoint<O: ops::ADisjoint<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::a_disjoint_of(self.inner(), other) }
}

/// Return true if a temporal geo is always equal to a geo.
///
/// Over each operand type `ops::AEqual` is implemented for.
#[doc(alias = "always_eq_tgeo_geo")]
#[doc(alias = "always_eq_tgeo_tgeo")]
pub fn a_equal<O: ops::AEqual<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::a_equal_of(self.inner(), other) }
}

/// Return 1 if a temporal geometry always intersects a temporal geometry, 0 if not, and -1 on error.
///
/// Over each operand type `ops::AIntersects` is implemented for.
#[doc(alias = "aintersects_tgeo_geo")]
#[doc(alias = "aintersects_tgeo_tgeo")]
pub fn a_intersects<O: ops::AIntersects<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::a_intersects_of(self.inner(), other) }
}

/// Return true if a temporal geo is always different from a geo.
///
/// Over each operand type `ops::ANotEqual` is implemented for.
#[doc(alias = "always_ne_tgeo_geo")]
#[doc(alias = "always_ne_tgeo_tgeo")]
pub fn a_not_equal<O: ops::ANotEqual<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::a_not_equal_of(self.inner(), other) }
}

/// Return 1 if a temporal geo always lies in a spatiotemporal box, 0 if not, and -1 on error.
///
/// Over each operand type `ops::AOverlaps` is implemented for.
#[doc(alias = "always_overlaps_tgeo_stbox")]
#[doc(alias = "always_overlaps_tgeo_tgeo")]
pub fn a_overlaps<O: ops::AOverlaps<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::a_overlaps_of(self.inner(), other) }
}

/// Return 1 if a temporal geometry always touches a geometry, 0 if not, and -1 on error.
///
/// Over each operand type `ops::ATouches` is implemented for.
#[doc(alias = "atouches_tgeo_geo")]
#[doc(alias = "atouches_tgeo_tgeo")]
pub fn a_touches<O: ops::ATouches<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::a_touches_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value is above a spatiotemporal box.
///
/// Over each operand type `ops::Above` is implemented for.
#[doc(alias = "above_tspatial_stbox")]
#[doc(alias = "above_tspatial_tspatial")]
pub fn above<O: ops::Above<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::above_of(self.inner(), other) }
}

/// Return true if the spatiotemporal box of a spatiotemporal value and a spatiotemporal box are adjacent.
///
/// Over each operand type `ops::Adjacent` is implemented for.
#[doc(alias = "adjacent_tspatial_stbox")]
#[doc(alias = "adjacent_tspatial_tspatial")]
#[doc(alias = "adjacent_temporal_tstzspan")]
#[doc(alias = "adjacent_temporal_tstzspanset")]
pub fn adjacent<O: ops::Adjacent<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::adjacent_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value is after a spatiotemporal box.
///
/// Over each operand type `ops::After` is implemented for.
#[doc(alias = "after_tspatial_stbox")]
#[doc(alias = "after_tspatial_tspatial")]
#[doc(alias = "after_temporal_tstzspan")]
#[doc(alias = "after_temporal_tstzspanset")]
pub fn after<O: ops::After<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::after_of(self.inner(), other) }
}

/// Return 1 if a geometry always covers a temporal geo, 0 if not, and -1 on error.
///
/// Over each operand type `ops::AlwaysCovers` is implemented for.
#[doc(alias = "acovers_tgeo_geo")]
#[doc(alias = "acovers_tgeo_tgeo")]
pub fn always_covers<O: ops::AlwaysCovers<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::always_covers_of(self.inner(), other) }
}

/// Return 1 if a temporal geometry and a geometry are always disjoint, 0 if not, and -1 on error.
///
/// Over each operand type `ops::AlwaysDisjoint` is implemented for.
#[doc(alias = "adisjoint_tgeo_geo")]
#[doc(alias = "adisjoint_tgeo_tgeo")]
pub fn always_disjoint<O: ops::AlwaysDisjoint<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::always_disjoint_of(self.inner(), other) }
}

/// Return true if a temporal geo is always equal to a geo.
///
/// Over each operand type `ops::AlwaysEqual` is implemented for.
#[doc(alias = "always_eq_tgeo_geo")]
#[doc(alias = "always_eq_tgeo_tgeo")]
pub fn always_equal<O: ops::AlwaysEqual<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::always_equal_of(self.inner(), other) }
}

/// Return true if a temporal geo is always different from a geo.
///
/// Over each operand type `ops::AlwaysNotEqual` is implemented for.
#[doc(alias = "always_ne_tgeo_geo")]
#[doc(alias = "always_ne_tgeo_tgeo")]
pub fn always_not_equal<O: ops::AlwaysNotEqual<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::always_not_equal_of(self.inner(), other) }
}

/// Return 1 if a temporal geo always lies in a spatiotemporal box, 0 if not, and -1 on error.
///
/// Over each operand type `ops::AlwaysOverlaps` is implemented for.
#[doc(alias = "always_overlaps_tgeo_stbox")]
#[doc(alias = "always_overlaps_tgeo_tgeo")]
pub fn always_overlaps<O: ops::AlwaysOverlaps<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::always_overlaps_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value is at the back of a spatiotemporal box.
///
/// Over each operand type `ops::Back` is implemented for.
#[doc(alias = "back_tspatial_stbox")]
#[doc(alias = "back_tspatial_tspatial")]
pub fn back<O: ops::Back<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::back_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value is before a spatiotemporal box.
///
/// Over each operand type `ops::Before` is implemented for.
#[doc(alias = "before_tspatial_stbox")]
#[doc(alias = "before_tspatial_tspatial")]
#[doc(alias = "before_temporal_tstzspan")]
#[doc(alias = "before_temporal_tstzspanset")]
pub fn before<O: ops::Before<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::before_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value is below a spatiotemporal box.
///
/// Over each operand type `ops::Below` is implemented for.
#[doc(alias = "below_tspatial_stbox")]
#[doc(alias = "below_tspatial_tspatial")]
pub fn below<O: ops::Below<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::below_of(self.inner(), other) }
}

/// Return true if the spatiotemporal box of a spatiotemporal value is contained in the spatiotemporal box.
///
/// Over each operand type `ops::Contained` is implemented for.
#[doc(alias = "contained_tspatial_stbox")]
#[doc(alias = "contained_tspatial_tspatial")]
#[doc(alias = "contained_temporal_tstzspan")]
#[doc(alias = "contained_temporal_tstzspanset")]
pub fn contained<O: ops::Contained<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::contained_of(self.inner(), other) }
}

/// Return 1 if a temporal geometry ever contains a geo, 0 if not, and -1 on error.
///
/// Over each operand type `ops::EContains` is implemented for.
#[doc(alias = "econtains_tgeo_geo")]
#[doc(alias = "econtains_tgeo_tgeo")]
pub fn e_contains<O: ops::EContains<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::e_contains_of(self.inner(), other) }
}

/// Return 1 if a temporal geometry ever covers a geo, 0 if not, and -1 on error.
///
/// Over each operand type `ops::ECovers` is implemented for.
#[doc(alias = "ecovers_tgeo_geo")]
#[doc(alias = "ecovers_tgeo_tgeo")]
pub fn e_covers<O: ops::ECovers<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::e_covers_of(self.inner(), other) }
}

/// Return 1 if a temporal geometry and a geometry are ever disjoint, 0 if not, and -1 on error.
///
/// Over each operand type `ops::EDisjoint` is implemented for.
#[doc(alias = "edisjoint_tgeo_geo")]
#[doc(alias = "edisjoint_tgeo_tgeo")]
pub fn e_disjoint<O: ops::EDisjoint<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::e_disjoint_of(self.inner(), other) }
}

/// Return true if a temporal geo is ever equal to a geo.
///
/// Over each operand type `ops::EEqual` is implemented for.
#[doc(alias = "ever_eq_tgeo_geo")]
#[doc(alias = "ever_eq_tgeo_tgeo")]
pub fn e_equal<O: ops::EEqual<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::e_equal_of(self.inner(), other) }
}

/// Return 1 if a temporal geometry ever intersects a temporal geometry, 0 if not, and -1 on error.
///
/// Over each operand type `ops::EIntersects` is implemented for.
#[doc(alias = "eintersects_tgeo_geo")]
#[doc(alias = "eintersects_tgeo_tgeo")]
pub fn e_intersects<O: ops::EIntersects<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::e_intersects_of(self.inner(), other) }
}

/// Return true if a temporal geo is ever different from a geo.
///
/// Over each operand type `ops::ENotEqual` is implemented for.
#[doc(alias = "ever_ne_tgeo_geo")]
#[doc(alias = "ever_ne_tgeo_tgeo")]
pub fn e_not_equal<O: ops::ENotEqual<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::e_not_equal_of(self.inner(), other) }
}

/// Return 1 if a temporal geo ever lies in a spatiotemporal box, 0 if not, and -1 on error.
///
/// Over each operand type `ops::EOverlaps` is implemented for.
#[doc(alias = "ever_overlaps_tgeo_stbox")]
#[doc(alias = "ever_overlaps_tgeo_tgeo")]
pub fn e_overlaps<O: ops::EOverlaps<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::e_overlaps_of(self.inner(), other) }
}

/// Return 1 if a temporal geometry ever touches a geometry, 0 if not, and -1 on error.
///
/// Over each operand type `ops::ETouches` is implemented for.
#[doc(alias = "etouches_tgeo_geo")]
#[doc(alias = "etouches_tgeo_tgeo")]
pub fn e_touches<O: ops::ETouches<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::e_touches_of(self.inner(), other) }
}

/// Return 1 if a temporal geometry and a geometry are ever disjoint, 0 if not, and -1 on error.
///
/// Over each operand type `ops::EverDisjoint` is implemented for.
#[doc(alias = "edisjoint_tgeo_geo")]
#[doc(alias = "edisjoint_tgeo_tgeo")]
pub fn ever_disjoint<O: ops::EverDisjoint<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::ever_disjoint_of(self.inner(), other) }
}

/// Return true if a temporal geo is ever equal to a geo.
///
/// Over each operand type `ops::EverEqual` is implemented for.
#[doc(alias = "ever_eq_tgeo_geo")]
#[doc(alias = "ever_eq_tgeo_tgeo")]
pub fn ever_equal<O: ops::EverEqual<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::ever_equal_of(self.inner(), other) }
}

/// Return true if a temporal geo is ever different from a geo.
///
/// Over each operand type `ops::EverNotEqual` is implemented for.
#[doc(alias = "ever_ne_tgeo_geo")]
#[doc(alias = "ever_ne_tgeo_tgeo")]
pub fn ever_not_equal<O: ops::EverNotEqual<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::ever_not_equal_of(self.inner(), other) }
}

/// Return 1 if a temporal geo ever lies in a spatiotemporal box, 0 if not, and -1 on error.
///
/// Over each operand type `ops::EverOverlaps` is implemented for.
#[doc(alias = "ever_overlaps_tgeo_stbox")]
#[doc(alias = "ever_overlaps_tgeo_tgeo")]
pub fn ever_overlaps<O: ops::EverOverlaps<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::ever_overlaps_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value is in front of a spatiotemporal box.
///
/// Over each operand type `ops::Front` is implemented for.
#[doc(alias = "front_tspatial_stbox")]
#[doc(alias = "front_tspatial_tspatial")]
pub fn front<O: ops::Front<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::front_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value is to the left of a spatiotemporal box.
///
/// Over each operand type `ops::Left` is implemented for.
#[doc(alias = "left_tspatial_stbox")]
#[doc(alias = "left_tspatial_tspatial")]
pub fn left<O: ops::Left<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::left_of(self.inner(), other) }
}

/// Return the nearest approach distance between a temporal geo and a geometry/geography.
///
/// Over each operand type `ops::Nad` is implemented for.
#[doc(alias = "nad_tgeo_geo")]
#[doc(alias = "nad_tgeo_stbox")]
#[doc(alias = "nad_tgeo_tgeo")]
pub fn nad<O: ops::Nad<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::nad_of(self.inner(), other) }
}

/// Return the nearest approach instant between a temporal geo and a geometry/geography.
///
/// Over each operand type `ops::Nai` is implemented for.
#[doc(alias = "nai_tgeo_geo")]
#[doc(alias = "nai_tgeo_tgeo")]
pub fn nai<O: ops::Nai<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::nai_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value does not extend below a spatiotemporal box.
///
/// Over each operand type `ops::Overabove` is implemented for.
#[doc(alias = "overabove_tspatial_stbox")]
#[doc(alias = "overabove_tspatial_tspatial")]
pub fn overabove<O: ops::Overabove<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::overabove_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value is not before a spatiotemporal box.
///
/// Over each operand type `ops::Overafter` is implemented for.
#[doc(alias = "overafter_tspatial_stbox")]
#[doc(alias = "overafter_tspatial_tspatial")]
#[doc(alias = "overafter_temporal_tstzspan")]
#[doc(alias = "overafter_temporal_tstzspanset")]
pub fn overafter<O: ops::Overafter<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::overafter_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value does not extend to the front of a spatiotemporal box.
///
/// Over each operand type `ops::Overback` is implemented for.
#[doc(alias = "overback_tspatial_stbox")]
#[doc(alias = "overback_tspatial_tspatial")]
pub fn overback<O: ops::Overback<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::overback_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value is not after a spatiotemporal box.
///
/// Over each operand type `ops::Overbefore` is implemented for.
#[doc(alias = "overbefore_tspatial_stbox")]
#[doc(alias = "overbefore_tspatial_tspatial")]
#[doc(alias = "overbefore_temporal_tstzspan")]
#[doc(alias = "overbefore_temporal_tstzspanset")]
pub fn overbefore<O: ops::Overbefore<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::overbefore_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value does not extend above a spatiotemporal box.
///
/// Over each operand type `ops::Overbelow` is implemented for.
#[doc(alias = "overbelow_tspatial_stbox")]
#[doc(alias = "overbelow_tspatial_tspatial")]
pub fn overbelow<O: ops::Overbelow<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::overbelow_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value does not extend to the back of a spatiotemporal box.
///
/// Over each operand type `ops::Overfront` is implemented for.
#[doc(alias = "overfront_tspatial_stbox")]
#[doc(alias = "overfront_tspatial_tspatial")]
pub fn overfront<O: ops::Overfront<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::overfront_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value does not extend to the right of a spatiotemporal box.
///
/// Over each operand type `ops::Overleft` is implemented for.
#[doc(alias = "overleft_tspatial_stbox")]
#[doc(alias = "overleft_tspatial_tspatial")]
pub fn overleft<O: ops::Overleft<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::overleft_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value does not extend to the left of a spatiotemporal box.
///
/// Over each operand type `ops::Overright` is implemented for.
#[doc(alias = "overright_tspatial_stbox")]
#[doc(alias = "overright_tspatial_tspatial")]
pub fn overright<O: ops::Overright<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::overright_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value is to the right of a spatiotemporal box.
///
/// Over each operand type `ops::Right` is implemented for.
#[doc(alias = "right_tspatial_stbox")]
#[doc(alias = "right_tspatial_tspatial")]
pub fn right<O: ops::Right<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::right_of(self.inner(), other) }
}

/// Return true if the spatiotemporal box of a spatiotemporal value and a spatiotemporal box are equal in the common dimensions.
///
/// Over each operand type `ops::Same` is implemented for.
#[doc(alias = "same_tspatial_stbox")]
#[doc(alias = "same_tspatial_tspatial")]
#[doc(alias = "same_temporal_tstzspan")]
#[doc(alias = "same_temporal_tstzspanset")]
pub fn same<O: ops::Same<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::same_of(self.inner(), other) }
}

/// Return a temporal Boolean that states whether a temporal geometry contains a geometry.
///
/// Over each operand type `ops::TContains` is implemented for.
#[doc(alias = "tcontains_tgeo_geo")]
#[doc(alias = "tcontains_tgeo_tgeo")]
pub fn t_contains<O: ops::TContains<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_contains_of(self.inner(), other) }
}

/// Return a temporal Boolean that states whether a spatiotemporal value covers another one.
///
/// Over each operand type `ops::TCovers` is implemented for.
#[doc(alias = "tcovers_tgeo_geo")]
#[doc(alias = "tcovers_tgeo_tgeo")]
pub fn t_covers<O: ops::TCovers<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_covers_of(self.inner(), other) }
}

/// Return a temporal Boolean that states whether a temporal geo and a geometry are disjoint.
///
/// Over each operand type `ops::TDisjoint` is implemented for.
#[doc(alias = "tdisjoint_tgeo_geo")]
#[doc(alias = "tdisjoint_tgeo_tgeo")]
pub fn t_disjoint<O: ops::TDisjoint<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_disjoint_of(self.inner(), other) }
}

/// Return the temporal distance between a temporal geo and a geometry/geography.
///
/// Over each operand type `ops::TDistance` is implemented for.
#[doc(alias = "tdistance_tgeo_geo")]
#[doc(alias = "tdistance_tgeo_tgeo")]
pub fn t_distance<O: ops::TDistance<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_distance_of(self.inner(), other) }
}

/// Return the temporal equality of a temporal geo and a geo.
///
/// Over each operand type `ops::TEqual` is implemented for.
#[doc(alias = "teq_tgeo_geo")]
#[doc(alias = "teq_temporal_temporal")]
pub fn t_equal<O: ops::TEqual<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_equal_of(self.inner(), other) }
}

/// Return a temporal Boolean that states whether a temporal geo and a geometry intersect.
///
/// Over each operand type `ops::TIntersects` is implemented for.
#[doc(alias = "tintersects_tgeo_geo")]
#[doc(alias = "tintersects_tgeo_tgeo")]
pub fn t_intersects<O: ops::TIntersects<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_intersects_of(self.inner(), other) }
}

/// Return the temporal inequality of a temporal geo and a geo.
///
/// Over each operand type `ops::TNotEqual` is implemented for.
#[doc(alias = "tne_tgeo_geo")]
#[doc(alias = "tne_temporal_temporal")]
pub fn t_not_equal<O: ops::TNotEqual<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_not_equal_of(self.inner(), other) }
}

/// Return a temporal Boolean that states whether a temporal geo touches a geometry.
///
/// Over each operand type `ops::TTouches` is implemented for.
#[doc(alias = "ttouches_tgeo_tgeo")]
#[doc(alias = "ttouches_tgeo_geo")]
pub fn t_touches<O: ops::TTouches<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_touches_of(self.inner(), other) }
}

/// Return the temporal equality of a temporal geo and a geo.
///
/// Over each operand type `ops::TemporalEqual` is implemented for.
#[doc(alias = "teq_tgeo_geo")]
#[doc(alias = "teq_temporal_temporal")]
pub fn temporal_equal<O: ops::TemporalEqual<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::temporal_equal_of(self.inner(), other) }
}

/// Return a temporal Boolean that states whether a temporal geo and a geometry intersect.
///
/// Over each operand type `ops::TemporalIntersects` is implemented for.
#[doc(alias = "tintersects_tgeo_geo")]
#[doc(alias = "tintersects_tgeo_tgeo")]
pub fn temporal_intersects<O: ops::TemporalIntersects<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::temporal_intersects_of(self.inner(), other) }
}

/// Return the temporal inequality of a temporal geo and a geo.
///
/// Over each operand type `ops::TemporalNotEqual` is implemented for.
#[doc(alias = "tne_tgeo_geo")]
#[doc(alias = "tne_temporal_temporal")]
pub fn temporal_not_equal<O: ops::TemporalNotEqual<TGeometry>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::temporal_not_equal_of(self.inner(), other) }
}
}
};
}

tgeometry_members!(TGeometry);
tgeometry_members!(TGeometryInstant);
tgeometry_members!(TGeometrySequence);
tgeometry_members!(TGeometrySequenceSet);

temporal_from_ptr!(TGeometry; TGeometryInstant, TGeometrySequence, TGeometrySequenceSet);
