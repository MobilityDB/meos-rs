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

use super::{ops, FloatSpan, STBox, TsTzSet, TsTzSpan, TsTzSpanSet};
use crate::{
    ParseError, TBool, TFloat, TGeogPoint, TGeomPoint, TGeomPointInstant, TGeomPointSequence,
    TGeomPointSequenceSet, TGeometry, Temporal as _,
};
use chrono::{DateTime, TimeDelta, Utc};

/// The members the catalog gives TGeomPoint, as methods of each Rust type `$t` of the class.
macro_rules! tgeompoint_members {
($t:ty) => {
impl $t {
methods! {

/// Return 1 if two temporal geos are always within a distance, 0 if not, -1 on error or if they do not intersect on time.
#[doc(alias = "adwithin_tgeo_tgeo")]
fn a_dwithin(&self, temp2: &impl crate::Temporal<Enum = TGeomPoint>, dist: f64, spheroid: bool) -> Option<i32> = adwithin_tgeo_tgeo(self.inner(), temp2.inner(), dist, spheroid) [no_answer];

/// Return 1 if a temporal point always touches a geometry, 0 if not, and -1 on error.
#[doc(alias = "atouches_tpoint_geo")]
fn a_touches(&self, gs: &geos::Geometry) -> Option<bool> = atouches_tpoint_geo(self.inner(), crate::call::Geometry(gs)) [no_answer];

/// Return the affine transformation of a temporal geo, which translates, rotates and scales it in one step.
#[doc(alias = "tgeo_affine")]
#[allow(clippy::too_many_arguments)]
fn affine(&self, a: impl Into<f64>, b: impl Into<f64>, c: impl Into<f64>, d: impl Into<f64>, e: impl Into<f64>, f: impl Into<f64>, g: impl Into<f64>, h: impl Into<f64>, i: impl Into<f64>, xoff: impl Into<f64>, yoff: impl Into<f64>, zoff: impl Into<f64>) -> TGeomPoint = tgeo_affine(self.inner(), Into::<f64>::into(a), Into::<f64>::into(b), Into::<f64>::into(c), Into::<f64>::into(d), Into::<f64>::into(e), Into::<f64>::into(f), Into::<f64>::into(g), Into::<f64>::into(h), Into::<f64>::into(i), Into::<f64>::into(xoff), Into::<f64>::into(yoff), Into::<f64>::into(zoff));

/// Restrict a temporal value to the instants after or equal a timestamptz.
#[doc(alias = "temporal_after_timestamptz")]
fn after_timestamptz(&self, t: DateTime<Utc>, strict: impl Into<bool>) -> Option<TGeomPoint> = temporal_after_timestamptz(self.inner(), t, Into::<bool>::into(strict));

/// Return 1 if two temporal geos are always within a distance, 0 if not, -1 on error or if they do not intersect on time.
///
/// The readable name of `a_dwithin`.
#[doc(alias = "adwithin_tgeo_tgeo")]
fn always_dwithin(&self, temp2: &impl crate::Temporal<Enum = TGeomPoint>, dist: f64, spheroid: bool) -> Option<i32> = adwithin_tgeo_tgeo(self.inner(), temp2.inner(), dist, spheroid) [no_answer];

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
fn as_tinstant(&self) -> TGeomPointInstant = temporal_as_tinstant(self.inner());

/// Return a temporal value transformed to a temporal sequence.
#[doc(alias = "temporal_as_tsequence")]
fn as_tsequence(&self, interp: &str) -> TGeomPointSequence = temporal_as_tsequence(self.inner(), meos!(@call interptype_from_string(interp)));

/// Return a temporal value transformed to a temporal sequence set.
#[doc(alias = "temporal_as_tsequenceset")]
fn as_tsequenceset(&self, interp: &str) -> TGeomPointSequenceSet = temporal_as_tsequenceset(self.inner(), meos!(@call interptype_from_string(interp)));

/// Return a temporal point restricted to an elevation span.
#[doc(alias = "tpoint_at_elevation")]
fn at_elevation(&self, s: &FloatSpan) -> Option<TGeomPoint> = tpoint_at_elevation(self.inner(), s.inner());

/// Return a temporal geo restricted to a geometry.
#[doc(alias = "tgeo_at_geom")]
fn at_geometry(&self, gs: &geos::Geometry) -> Option<TGeomPoint> = tgeo_at_geom(self.inner(), crate::call::Geometry(gs));

/// Return a temporal value restricted to its maximum base value.
#[doc(alias = "temporal_at_max")]
fn at_max(&self) -> Option<TGeomPoint> = temporal_at_max(self.inner());

/// Return a temporal value restricted to its minimum base value.
#[doc(alias = "temporal_at_min")]
fn at_min(&self) -> Option<TGeomPoint> = temporal_at_min(self.inner());

/// Return a temporal value restricted to a timestamptz.
#[doc(alias = "temporal_at_timestamptz")]
fn at_timestamptz(&self, t: DateTime<Utc>) -> Option<TGeomPoint> = temporal_at_timestamptz(self.inner(), t);

/// Return a temporal value restricted to a timestamptz set.
#[doc(alias = "temporal_at_tstzset")]
fn at_tstzset(&self, s: &TsTzSet) -> Option<TGeomPoint> = temporal_at_tstzset(self.inner(), s.inner());

/// Return a temporal value restricted to a timestamptz span.
#[doc(alias = "temporal_at_tstzspan")]
fn at_tstzspan(&self, s: &TsTzSpan) -> Option<TGeomPoint> = temporal_at_tstzspan(self.inner(), s.inner());

/// Return a temporal value restricted to a timestamptz span set.
#[doc(alias = "temporal_at_tstzspanset")]
fn at_tstzspanset(&self, ss: &TsTzSpanSet) -> Option<TGeomPoint> = temporal_at_tstzspanset(self.inner(), ss.inner());

/// Return the average Hausdorff distance between two temporal values.
#[doc(alias = "temporal_average_hausdorff_distance")]
fn average_hausdorff_distance(&self, temp2: &impl crate::Temporal<Enum = TGeomPoint>) -> Option<f64> = temporal_average_hausdorff_distance(self.inner(), temp2.inner(), true) [no_answer];

/// Restrict a temporal value to the instants before or equal a timestamptz.
#[doc(alias = "temporal_before_timestamptz")]
fn before_timestamptz(&self, t: DateTime<Utc>, strict: impl Into<bool>) -> Option<TGeomPoint> = temporal_before_timestamptz(self.inner(), t, Into::<bool>::into(strict));

/// Delete a timestamp from a temporal value.
#[doc(alias = "temporal_delete_timestamptz")]
fn delete_timestamptz(&self, t: DateTime<Utc>, connect: impl Into<bool>) -> Option<TGeomPoint> = temporal_delete_timestamptz(self.inner(), t, Into::<bool>::into(connect));

/// Delete a timestamp set from a temporal value connecting the instants before and after the given timestamp, if any.
#[doc(alias = "temporal_delete_tstzset")]
fn delete_tstzset(&self, s: &TsTzSet, connect: impl Into<bool>) -> Option<TGeomPoint> = temporal_delete_tstzset(self.inner(), s.inner(), Into::<bool>::into(connect));

/// Delete a timestamptz span from a temporal value.
#[doc(alias = "temporal_delete_tstzspan")]
fn delete_tstzspan(&self, s: &TsTzSpan, connect: impl Into<bool>) -> Option<TGeomPoint> = temporal_delete_tstzspan(self.inner(), s.inner(), Into::<bool>::into(connect));

/// Delete a timestamptz span set from a temporal value.
#[doc(alias = "temporal_delete_tstzspanset")]
fn delete_tstzspanset(&self, ss: &TsTzSpanSet, connect: impl Into<bool>) -> Option<TGeomPoint> = temporal_delete_tstzspanset(self.inner(), ss.inner(), Into::<bool>::into(connect));

/// Return the derivative of a temporal value.
#[doc(alias = "temporal_derivative")]
fn derivative(&self) -> Option<TGeomPoint> = temporal_derivative(self.inner());

/// Return the direction of a temporal point.
#[doc(alias = "tpoint_direction")]
fn direction(&self) -> Option<f64> = tpoint_direction(self.inner(), &raw mut result) [found result];

/// Return a temporal float/point simplified using the Douglas-Peucker line simplification algorithm.
#[doc(alias = "temporal_douglas_peucker_simplify")]
fn douglas_peucker_simplify(&self, dist: impl Into<f64>, syncdist: impl Into<bool>) -> TGeomPoint = temporal_douglas_peucker_simplify(self.inner(), Into::<f64>::into(dist), Into::<bool>::into(syncdist));

/// Return the Dynamic Time Warp distance between two temporal values.
#[doc(alias = "temporal_dyn_time_warp_distance")]
fn dyn_time_warp_distance(&self, temp2: &impl crate::Temporal<Enum = TGeomPoint>) -> Option<f64> = temporal_dyn_time_warp_distance(self.inner(), temp2.inner(), true) [no_answer];

/// Return 1 if two temporal geos are ever within a distance, 0 if not, -1 on error or if they do not intersect on time.
#[doc(alias = "edwithin_tgeo_tgeo")]
fn e_dwithin(&self, temp2: &impl crate::Temporal<Enum = TGeomPoint>, dist: f64, spheroid: bool) -> Option<i32> = edwithin_tgeo_tgeo(self.inner(), temp2.inner(), dist, spheroid) [no_answer];

/// Return 1 if a temporal point ever touches a geometry, 0 if not, and -1 on error.
#[doc(alias = "etouches_tpoint_geo")]
fn e_touches(&self, gs: &geos::Geometry) -> Option<bool> = etouches_tpoint_geo(self.inner(), crate::call::Geometry(gs)) [no_answer];

/// Return a copy of the end sequence of a temporal sequence (set).
#[doc(alias = "temporal_end_sequence")]
fn end_sequence(&self) -> TGeomPointSequence = temporal_end_sequence(self.inner());

/// Return the end timestamptz of a temporal value.
#[doc(alias = "temporal_end_timestamptz")]
fn end_timestamptz(&self) -> DateTime<Utc> = temporal_end_timestamptz(self.inner());

/// Return 1 if two temporal geos are ever within a distance, 0 if not, -1 on error or if they do not intersect on time.
///
/// The readable name of `e_dwithin`.
#[doc(alias = "edwithin_tgeo_tgeo")]
fn ever_dwithin(&self, temp2: &impl crate::Temporal<Enum = TGeomPoint>, dist: f64, spheroid: bool) -> Option<i32> = edwithin_tgeo_tgeo(self.inner(), temp2.inner(), dist, spheroid) [no_answer];

/// EKF-based outlier filtering for temporal floats/points.
#[doc(alias = "temporal_extended_kalman_filter")]
fn extended_kalman_filter(&self, gate: impl Into<f64>, q: impl Into<f64>, variance: impl Into<f64>, to_drop: impl Into<bool>) -> TGeomPoint = temporal_extended_kalman_filter(self.inner(), Into::<f64>::into(gate), Into::<f64>::into(q), Into::<f64>::into(variance), Into::<bool>::into(to_drop));

/// Return a temporal geo with no Z, as PostGIS @p ST_Force2D does for a geometry, of the same type and interpolation.
#[doc(alias = "tgeo_force2d")]
fn force2_d(&self) -> TGeomPoint = tgeo_force2d(self.inner());

/// Return a temporal geo with a Z, as PostGIS @p ST_Force3D does for a geometry, of the same type and interpolation.
#[doc(alias = "tgeo_force3d")]
fn force3_d(&self, zvalue: impl Into<f64>) -> TGeomPoint = tgeo_force3d(self.inner(), Into::<f64>::into(zvalue));

/// Return a temporal geometry point discrete sequence from a point and a timestamptz set.
#[doc(alias = "tpointseq_from_base_tstzset")]
fn from_base_tstzset(gs: &geos::Geometry, s: &TsTzSet) -> TGeomPointSequence = tpointseq_from_base_tstzset(crate::call::Geometry(gs), s.inner());

/// Return a temporal point sequence from a point and a timestamptz span.
#[doc(alias = "tpointseq_from_base_tstzspan")]
fn from_base_tstzspan(gs: &geos::Geometry, s: &TsTzSpan, interp: &str) -> TGeomPointSequence = tpointseq_from_base_tstzspan(crate::call::Geometry(gs), s.inner(), meos!(@call interptype_from_string(interp)));

/// Return a temporal point sequence set from a point and a timestamptz span set.
#[doc(alias = "tpointseqset_from_base_tstzspanset")]
fn from_base_tstzspanset(gs: &geos::Geometry, ss: &TsTzSpanSet, interp: &str) -> TGeomPointSequenceSet = tpointseqset_from_base_tstzspanset(crate::call::Geometry(gs), ss.inner(), meos!(@call interptype_from_string(interp)));

/// Return a temporal value from its Well-Known Binary (WKB) representation.
#[doc(alias = "temporal_from_wkb")]
fn from_binary(wkb: &[u8]) -> Result<TGeomPoint, ParseError> = temporal_from_wkb(wkb, wkb.len()) [read];

/// Return a geometry/geography with M measure encoding timestamps transformed to a temporal point.
#[doc(alias = "geomeas_to_tpoint")]
fn from_geomeas(gs: &geos::Geometry) -> TGeomPoint = geomeas_to_tpoint(crate::call::Geometry(gs));

/// Return a temporal geometry point from its Well-Known Text (WKT) representation.
#[doc(alias = "tgeompoint_in")]
fn from_text(str: &str) -> Result<TGeomPoint, ParseError> = tgeompoint_in(str) [read str];

/// Return the X coordinates of a temporal point as a temporal float.
#[doc(alias = "tpoint_get_x")]
fn get_x(&self) -> TFloat = tpoint_get_x(self.inner());

/// Return the Y coordinates of a temporal point as a temporal float.
#[doc(alias = "tpoint_get_y")]
fn get_y(&self) -> TFloat = tpoint_get_y(self.inner());

/// Return the Z coordinates of a temporal point as a temporal float.
#[doc(alias = "tpoint_get_z")]
fn get_z(&self) -> TFloat = tpoint_get_z(self.inner());

/// Return the 64-bit hash value of a temporal value using a seed.
#[doc(alias = "temporal_hash_extended")]
fn hash_extended(&self, seed: impl Into<u64>) -> u64 = temporal_hash_extended(self.inner(), Into::<u64>::into(seed));

/// Return the Longest Common SubSequence (LCSS) distance between two temporal values.
#[doc(alias = "temporal_lcss_distance")]
fn lcss_distance(&self, temp2: &impl crate::Temporal<Enum = TGeomPoint>, epsilon: impl Into<f64>) -> Option<f64> = temporal_lcss_distance(self.inner(), temp2.inner(), Into::<f64>::into(epsilon), true) [no_answer];

/// Return true if the start instant of a temporal value is inclusive.
#[doc(alias = "temporal_lower_inc")]
fn lower_inc(&self) -> bool = temporal_lower_inc(self.inner());

/// Return a temporal point instant from a point and a timestamptz.
#[doc(alias = "tpointinst_make")]
fn make(gs: &geos::Geometry, t: DateTime<Utc>) -> TGeomPointInstant = tpointinst_make(crate::call::Geometry(gs), t);

/// Return a temporal sequence from arrays of coordinates, one per dimension, and timestamps.
#[doc(alias = "tpointseq_make_coords")]
#[allow(clippy::too_many_arguments)]
fn make_coords(xcoords: &[f64], ycoords: &[f64], zcoords: &[f64], times: &[DateTime<Utc>], srid: impl Into<i32>, geodetic: impl Into<bool>, lower_inc: impl Into<bool>, upper_inc: impl Into<bool>, interp: &str, normalize: impl Into<bool>) -> TGeomPointSequence = tpointseq_make_coords(xcoords, ycoords, zcoords, times, times.len(), Into::<i32>::into(srid), Into::<bool>::into(geodetic), Into::<bool>::into(lower_inc), Into::<bool>::into(upper_inc), meos!(@call interptype_from_string(interp)), Into::<bool>::into(normalize));

/// Return a temporal float/point simplified using a single-pass Douglas-Peucker line simplification algorithm.
#[doc(alias = "temporal_max_dist_simplify")]
fn max_dist_simplify(&self, dist: impl Into<f64>, syncdist: impl Into<bool>) -> TGeomPoint = temporal_max_dist_simplify(self.inner(), Into::<f64>::into(dist), Into::<bool>::into(syncdist));

/// Return the size in bytes of a temporal value.
#[doc(alias = "temporal_mem_size")]
fn mem_size(&self) -> i32 = temporal_mem_size(self.inner());

/// Merge two temporal values.
#[doc(alias = "temporal_merge")]
fn merge(&self, temp2: &impl crate::Temporal<Enum = TGeomPoint>) -> Option<TGeomPoint> = temporal_merge(self.inner(), temp2.inner());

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
fn min_dist_simplify(&self, dist: impl Into<f64>) -> TGeomPoint = temporal_min_dist_simplify(self.inner(), Into::<f64>::into(dist));

/// Return a temporal float/point sequence simplified ensuring that consecutive values are at least a certain time interval apart.
#[doc(alias = "temporal_min_time_delta_simplify")]
fn min_time_delta_simplify(&self, mint: TimeDelta) -> TGeomPoint = temporal_min_time_delta_simplify(self.inner(), mint);

/// Return a temporal point restricted to the complement of an elevation span.
#[doc(alias = "tpoint_minus_elevation")]
fn minus_elevation(&self, s: &FloatSpan) -> Option<TGeomPoint> = tpoint_minus_elevation(self.inner(), s.inner());

/// Return a temporal geo restricted to the complement of a geometry.
#[doc(alias = "tgeo_minus_geom")]
fn minus_geometry(&self, gs: &geos::Geometry) -> Option<TGeomPoint> = tgeo_minus_geom(self.inner(), crate::call::Geometry(gs));

/// Return a temporal value restricted to the complement of its maximum base value.
#[doc(alias = "temporal_minus_max")]
fn minus_max(&self) -> Option<TGeomPoint> = temporal_minus_max(self.inner());

/// Return a temporal value restricted to the complement of its minimum base value.
#[doc(alias = "temporal_minus_min")]
fn minus_min(&self) -> Option<TGeomPoint> = temporal_minus_min(self.inner());

/// Return a temporal value restricted to the complement of a timestamptz.
#[doc(alias = "temporal_minus_timestamptz")]
fn minus_timestamptz(&self, t: DateTime<Utc>) -> Option<TGeomPoint> = temporal_minus_timestamptz(self.inner(), t);

/// Return a temporal value restricted to the complement of a timestamptz set.
#[doc(alias = "temporal_minus_tstzset")]
fn minus_tstzset(&self, s: &TsTzSet) -> Option<TGeomPoint> = temporal_minus_tstzset(self.inner(), s.inner());

/// Return a temporal value restricted to the complement of a timestamptz span.
#[doc(alias = "temporal_minus_tstzspan")]
fn minus_tstzspan(&self, s: &TsTzSpan) -> Option<TGeomPoint> = temporal_minus_tstzspan(self.inner(), s.inner());

/// Return a temporal value restricted to the complement of a timestamptz span set.
#[doc(alias = "temporal_minus_tstzspanset")]
fn minus_tstzspanset(&self, ss: &TsTzSpanSet) -> Option<TGeomPoint> = temporal_minus_tstzspanset(self.inner(), ss.inner());

/// Return the number of sequences of a temporal sequence (set).
#[doc(alias = "temporal_num_sequences")]
fn num_sequences(&self) -> i32 = temporal_num_sequences(self.inner());

/// Return the occurrence of a temporal value at an origin.
#[doc(alias = "temporal_occurrence")]
fn occurrence(&self, reference: DateTime<Utc>, origin: DateTime<Utc>) -> TGeomPoint = temporal_occurrence(self.inner(), reference, origin);

/// Return the origins at which the occurrence of a temporal value meets a period.
#[doc(alias = "temporal_occurrence_origins")]
fn occurrence_origins(&self, reference: DateTime<Utc>, origins: &TsTzSet, s: &TsTzSpan) -> Option<TsTzSet> = temporal_occurrence_origins(self.inner(), reference, origins.inner(), s.inner());

/// Return a temporal value with the instants a reachability walk keeps.
#[doc(alias = "temporal_reachability_filter")]
fn reachability_filter(&self, maxspeed: impl Into<f64>) -> Option<TGeomPoint> = temporal_reachability_filter(self.inner(), Into::<f64>::into(maxspeed));

/// Return a temporal geo rotated counter-clockwise around a point.
#[doc(alias = "tgeo_rotate")]
fn rotate(&self, angle: impl Into<f64>, x0: impl Into<f64>, y0: impl Into<f64>) -> TGeomPoint = tgeo_rotate(self.inner(), Into::<f64>::into(angle), Into::<f64>::into(x0), Into::<f64>::into(y0));

/// Return a temporal geo rotated counter-clockwise around a point geometry.
#[doc(alias = "tgeo_rotate_origin")]
fn rotate_origin(&self, angle: impl Into<f64>, origin: &geos::Geometry) -> TGeomPoint = tgeo_rotate_origin(self.inner(), Into::<f64>::into(angle), crate::call::Geometry(origin));

/// Return a temporal geo rotated counter-clockwise around the x axis.
#[doc(alias = "tgeo_rotate_x")]
fn rotate_x(&self, angle: impl Into<f64>) -> TGeomPoint = tgeo_rotate_x(self.inner(), Into::<f64>::into(angle));

/// Return a temporal geo rotated counter-clockwise around the y axis.
#[doc(alias = "tgeo_rotate_y")]
fn rotate_y(&self, angle: impl Into<f64>) -> TGeomPoint = tgeo_rotate_y(self.inner(), Into::<f64>::into(angle));

/// Return a temporal geo rotated counter-clockwise around the z axis.
#[doc(alias = "tgeo_rotate_z")]
fn rotate_z(&self, angle: impl Into<f64>) -> TGeomPoint = tgeo_rotate_z(self.inner(), Into::<f64>::into(angle));

/// Scale a temporal geo by the given factors along the x, y, and z axes.
#[doc(alias = "tgeo_scale")]
fn scale(&self, xfactor: impl Into<f64>, yfactor: impl Into<f64>, zfactor: impl Into<f64>) -> TGeomPoint = tgeo_scale(self.inner(), Into::<f64>::into(xfactor), Into::<f64>::into(yfactor), Into::<f64>::into(zfactor));

/// Return a temporal geo scaled by the factors a point states.
#[doc(alias = "tgeo_scale_geo")]
fn scale_geo(&self, scale: &geos::Geometry) -> Option<TGeomPoint> = tgeo_scale_geo(self.inner(), crate::call::Geometry(scale));

/// Return a temporal geo scaled by the factors a point states, about a point geometry.
#[doc(alias = "tgeo_scale_geo_origin")]
fn scale_geo_origin(&self, scale: &geos::Geometry, sorigin: &geos::Geometry) -> Option<TGeomPoint> = tgeo_scale_geo_origin(self.inner(), crate::call::Geometry(scale), crate::call::Geometry(sorigin));

/// Return the segments that have at most a given duration.
#[doc(alias = "temporal_segment_max_duration")]
fn segment_max_duration(&self, duration: TimeDelta, strict: impl Into<bool>) -> Option<TGeomPointSequenceSet> = temporal_segment_max_duration(self.inner(), duration, Into::<bool>::into(strict));

/// Return the segments that have at least a given duration.
#[doc(alias = "temporal_segment_min_duration")]
fn segment_min_duration(&self, duration: TimeDelta, strict: impl Into<bool>) -> Option<TGeomPointSequenceSet> = temporal_segment_min_duration(self.inner(), duration, Into::<bool>::into(strict));

/// Return a copy of the n-th sequence of a temporal sequence (set).
#[doc(alias = "temporal_sequence_n")]
fn sequence_n(&self, i: impl Into<i32>) -> Option<TGeomPointSequence> = temporal_sequence_n(self.inner(), Into::<i32>::into(i));

/// Return an array of copies of the sequences of a temporal sequence (set).
#[doc(alias = "temporal_sequences")]
fn sequences(&self) -> Vec<TGeomPointSequence> = temporal_sequences(self.inner(), &raw mut count) [array count];

/// Return a temporal value transformed to an interpolation.
#[doc(alias = "temporal_set_interp")]
fn set_interp(&self, interp: &str) -> TGeomPoint = temporal_set_interp(self.inner(), meos!(@call interptype_from_string(interp)));

/// Return a spatiotemporal value with the coordinates set to an SRID.
#[doc(alias = "tspatial_set_srid")]
fn set_srid(&self, srid: impl Into<i32>) -> TGeomPoint = tspatial_set_srid(self.inner(), Into::<i32>::into(srid));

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
fn space_time_volume(&self, spheroid: impl Into<bool>) -> Option<f64> = tgeo_space_time_volume(self.inner(), Into::<bool>::into(spheroid)) [no_answer];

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
fn start_sequence(&self) -> TGeomPointSequence = temporal_start_sequence(self.inner());

/// Return the start timestamptz of a temporal value.
#[doc(alias = "temporal_start_timestamptz")]
fn start_timestamptz(&self) -> DateTime<Utc> = temporal_start_timestamptz(self.inner());

/// Return the temporal distance between two temporal geos.
#[doc(alias = "tdistance_tgeo_tgeo")]
fn t_distance(&self, temp2: &impl crate::Temporal<Enum = TGeomPoint>) -> Option<TFloat> = tdistance_tgeo_tgeo(self.inner(), temp2.inner(), true);

/// Return a temporal Boolean that states whether two temporal geos are within a distance.
#[doc(alias = "tdwithin_tgeo_tgeo")]
fn t_dwithin(&self, temp2: &impl crate::Temporal<Enum = TGeomPoint>, dist: f64, spheroid: bool) -> Option<TBool> = tdwithin_tgeo_tgeo(self.inner(), temp2.inner(), dist, spheroid);

/// Return a temporal Boolean that states whether a temporal geo touches a geometry.
#[doc(alias = "ttouches_tgeo_geo")]
fn t_touches(&self, gs: &geos::Geometry) -> Option<TBool> = ttouches_tgeo_geo(self.inner(), crate::call::Geometry(gs));

/// Return a temporal Boolean that states whether two temporal geos are within a distance.
///
/// The readable name of `t_dwithin`.
#[doc(alias = "tdwithin_tgeo_tgeo")]
fn temporal_dwithin(&self, temp2: &impl crate::Temporal<Enum = TGeomPoint>, dist: f64, spheroid: bool) -> Option<TBool> = tdwithin_tgeo_tgeo(self.inner(), temp2.inner(), dist, spheroid);

/// Return the spatiotemporal boxes of a temporal geo split with respect to a time grid.
#[doc(alias = "tgeo_time_boxes")]
fn time_boxes(&self, duration: TimeDelta, torigin: DateTime<Utc>, bitmatrix: impl Into<bool>, border_inc: impl Into<bool>) -> Vec<STBox> = tgeo_time_boxes(self.inner(), duration, torigin, Into::<bool>::into(bitmatrix), Into::<bool>::into(border_inc), &raw mut count) [block count];

/// Return in last argument the n-th distinct timestamptz of a temporal value.
#[doc(alias = "temporal_timestamptz_n")]
fn timestamptz_n(&self, n: impl Into<i32>) -> Option<DateTime<Utc>> = temporal_timestamptz_n(self.inner(), Into::<i32>::into(n), &raw mut result) [found result];

/// Return a geometry/geography with M measure from a temporal point, the M coordinates encoding its time in Unix time, that is, the number of seconds since '1970-01-01'.
#[doc(alias = "tpoint_to_geomeas")]
fn to_geomeas(&self, segmentize: impl Into<bool>) -> Result<geos::Geometry, geos::Error> = tpoint_to_geomeas(self.inner(), Into::<bool>::into(segmentize));

/// Convert a spatiotemporal value into a spatiotemporal box.
#[doc(alias = "tspatial_to_stbox")]
fn to_stbox(&self) -> STBox = tspatial_to_stbox(self.inner());

/// Return a temporal geography point from a temporal geometry point.
#[doc(alias = "tgeompoint_to_tgeogpoint")]
fn to_tgeogpoint(&self) -> TGeogPoint = tgeompoint_to_tgeogpoint(self.inner());

/// Return a temporal geometry from a temporal geometry point.
#[doc(alias = "tgeompoint_to_tgeometry")]
fn to_tgeometry(&self) -> TGeometry = tgeompoint_to_tgeometry(self.inner());

/// Return the bounding period of a temporal value.
#[doc(alias = "temporal_to_tstzspan")]
fn to_tstzspan(&self) -> TsTzSpan = temporal_to_tstzspan(self.inner());

/// Return a temporal value with the precision set to time bins.
#[doc(alias = "temporal_tprecision")]
fn tprecision(&self, duration: TimeDelta, torigin: DateTime<Utc>) -> TGeomPoint = temporal_tprecision(self.inner(), duration, torigin);

/// Return a spatiotemporal value transformed to another SRID using a pipeline.
#[doc(alias = "tspatial_transform_pipeline")]
fn transform_pipeline(&self, pipelinestr: &str, srid: impl Into<i32>, is_forward: impl Into<bool>) -> TGeomPoint = tspatial_transform_pipeline(self.inner(), pipelinestr, Into::<i32>::into(srid), Into::<bool>::into(is_forward));

/// Return a temporal geo translated by the given offsets.
#[doc(alias = "tgeo_translate")]
fn translate(&self, deltax: impl Into<f64>, deltay: impl Into<f64>, deltaz: impl Into<f64>) -> TGeomPoint = tgeo_translate(self.inner(), Into::<f64>::into(deltax), Into::<f64>::into(deltay), Into::<f64>::into(deltaz));

/// Return a temporal geo translated and then scaled.
#[doc(alias = "tgeo_transscale")]
fn transscale(&self, deltax: impl Into<f64>, deltay: impl Into<f64>, xfactor: impl Into<f64>, yfactor: impl Into<f64>) -> TGeomPoint = tgeo_transscale(self.inner(), Into::<f64>::into(deltax), Into::<f64>::into(deltay), Into::<f64>::into(xfactor), Into::<f64>::into(yfactor));

/// Return a temporal value sampled according to time bins.
#[doc(alias = "temporal_tsample")]
fn tsample(&self, duration: TimeDelta, torigin: DateTime<Utc>, interp: &str) -> Option<TGeomPoint> = temporal_tsample(self.inner(), duration, torigin, meos!(@call interptype_from_string(interp)));

/// Return the time-weighed centroid of a temporal geometry point.
#[doc(alias = "tpoint_twcentroid")]
fn tw_centroid(&self) -> Result<geos::Geometry, geos::Error> = tpoint_twcentroid(self.inner());

/// Return true if the end instant of a temporal value is inclusive.
#[doc(alias = "temporal_upper_inc")]
fn upper_inc(&self) -> bool = temporal_upper_inc(self.inner());
}

/// Return 1 if a temporal geometry and a geometry are always disjoint, 0 if not, and -1 on error.
///
/// Over each operand type `ops::ADisjoint` is implemented for.
#[doc(alias = "adisjoint_tgeo_geo")]
#[doc(alias = "adisjoint_tgeo_tgeo")]
pub fn a_disjoint<O: ops::ADisjoint<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::a_disjoint_of(self.inner(), other) }
}

/// Return true if a temporal geo is always equal to a geo.
///
/// Over each operand type `ops::AEqual` is implemented for.
#[doc(alias = "always_eq_tgeo_geo")]
#[doc(alias = "always_eq_tgeo_tgeo")]
pub fn a_equal<O: ops::AEqual<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::a_equal_of(self.inner(), other) }
}

/// Return 1 if a temporal geometry always intersects a temporal geometry, 0 if not, and -1 on error.
///
/// Over each operand type `ops::AIntersects` is implemented for.
#[doc(alias = "aintersects_tgeo_geo")]
#[doc(alias = "aintersects_tgeo_tgeo")]
pub fn a_intersects<O: ops::AIntersects<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::a_intersects_of(self.inner(), other) }
}

/// Return true if a temporal geo is always different from a geo.
///
/// Over each operand type `ops::ANotEqual` is implemented for.
#[doc(alias = "always_ne_tgeo_geo")]
#[doc(alias = "always_ne_tgeo_tgeo")]
pub fn a_not_equal<O: ops::ANotEqual<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::a_not_equal_of(self.inner(), other) }
}

/// Return 1 if a temporal geo always lies in a spatiotemporal box, 0 if not, and -1 on error.
///
/// Over each operand type `ops::AOverlaps` is implemented for.
#[doc(alias = "always_overlaps_tgeo_stbox")]
#[doc(alias = "always_overlaps_tgeo_tgeo")]
pub fn a_overlaps<O: ops::AOverlaps<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::a_overlaps_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value is above a spatiotemporal box.
///
/// Over each operand type `ops::Above` is implemented for.
#[doc(alias = "above_tspatial_stbox")]
#[doc(alias = "above_tspatial_tspatial")]
pub fn above<O: ops::Above<TGeomPoint>>(&self, other: O) -> O::Output {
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
pub fn adjacent<O: ops::Adjacent<TGeomPoint>>(&self, other: O) -> O::Output {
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
pub fn after<O: ops::After<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::after_of(self.inner(), other) }
}

/// Return 1 if a temporal geometry and a geometry are always disjoint, 0 if not, and -1 on error.
///
/// Over each operand type `ops::AlwaysDisjoint` is implemented for.
#[doc(alias = "adisjoint_tgeo_geo")]
#[doc(alias = "adisjoint_tgeo_tgeo")]
pub fn always_disjoint<O: ops::AlwaysDisjoint<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::always_disjoint_of(self.inner(), other) }
}

/// Return true if a temporal geo is always equal to a geo.
///
/// Over each operand type `ops::AlwaysEqual` is implemented for.
#[doc(alias = "always_eq_tgeo_geo")]
#[doc(alias = "always_eq_tgeo_tgeo")]
pub fn always_equal<O: ops::AlwaysEqual<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::always_equal_of(self.inner(), other) }
}

/// Return true if a temporal geo is always different from a geo.
///
/// Over each operand type `ops::AlwaysNotEqual` is implemented for.
#[doc(alias = "always_ne_tgeo_geo")]
#[doc(alias = "always_ne_tgeo_tgeo")]
pub fn always_not_equal<O: ops::AlwaysNotEqual<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::always_not_equal_of(self.inner(), other) }
}

/// Return 1 if a temporal geo always lies in a spatiotemporal box, 0 if not, and -1 on error.
///
/// Over each operand type `ops::AlwaysOverlaps` is implemented for.
#[doc(alias = "always_overlaps_tgeo_stbox")]
#[doc(alias = "always_overlaps_tgeo_tgeo")]
pub fn always_overlaps<O: ops::AlwaysOverlaps<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::always_overlaps_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value is at the back of a spatiotemporal box.
///
/// Over each operand type `ops::Back` is implemented for.
#[doc(alias = "back_tspatial_stbox")]
#[doc(alias = "back_tspatial_tspatial")]
pub fn back<O: ops::Back<TGeomPoint>>(&self, other: O) -> O::Output {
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
pub fn before<O: ops::Before<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::before_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value is below a spatiotemporal box.
///
/// Over each operand type `ops::Below` is implemented for.
#[doc(alias = "below_tspatial_stbox")]
#[doc(alias = "below_tspatial_tspatial")]
pub fn below<O: ops::Below<TGeomPoint>>(&self, other: O) -> O::Output {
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
pub fn contained<O: ops::Contained<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::contained_of(self.inner(), other) }
}

/// Return 1 if a temporal geometry and a geometry are ever disjoint, 0 if not, and -1 on error.
///
/// Over each operand type `ops::EDisjoint` is implemented for.
#[doc(alias = "edisjoint_tgeo_geo")]
#[doc(alias = "edisjoint_tgeo_tgeo")]
pub fn e_disjoint<O: ops::EDisjoint<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::e_disjoint_of(self.inner(), other) }
}

/// Return true if a temporal geo is ever equal to a geo.
///
/// Over each operand type `ops::EEqual` is implemented for.
#[doc(alias = "ever_eq_tgeo_geo")]
#[doc(alias = "ever_eq_tgeo_tgeo")]
pub fn e_equal<O: ops::EEqual<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::e_equal_of(self.inner(), other) }
}

/// Return 1 if a temporal geometry ever intersects a temporal geometry, 0 if not, and -1 on error.
///
/// Over each operand type `ops::EIntersects` is implemented for.
#[doc(alias = "eintersects_tgeo_geo")]
#[doc(alias = "eintersects_tgeo_tgeo")]
pub fn e_intersects<O: ops::EIntersects<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::e_intersects_of(self.inner(), other) }
}

/// Return true if a temporal geo is ever different from a geo.
///
/// Over each operand type `ops::ENotEqual` is implemented for.
#[doc(alias = "ever_ne_tgeo_geo")]
#[doc(alias = "ever_ne_tgeo_tgeo")]
pub fn e_not_equal<O: ops::ENotEqual<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::e_not_equal_of(self.inner(), other) }
}

/// Return 1 if a temporal geo ever lies in a spatiotemporal box, 0 if not, and -1 on error.
///
/// Over each operand type `ops::EOverlaps` is implemented for.
#[doc(alias = "ever_overlaps_tgeo_stbox")]
#[doc(alias = "ever_overlaps_tgeo_tgeo")]
pub fn e_overlaps<O: ops::EOverlaps<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::e_overlaps_of(self.inner(), other) }
}

/// Return 1 if a temporal geometry and a geometry are ever disjoint, 0 if not, and -1 on error.
///
/// Over each operand type `ops::EverDisjoint` is implemented for.
#[doc(alias = "edisjoint_tgeo_geo")]
#[doc(alias = "edisjoint_tgeo_tgeo")]
pub fn ever_disjoint<O: ops::EverDisjoint<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::ever_disjoint_of(self.inner(), other) }
}

/// Return true if a temporal geo is ever equal to a geo.
///
/// Over each operand type `ops::EverEqual` is implemented for.
#[doc(alias = "ever_eq_tgeo_geo")]
#[doc(alias = "ever_eq_tgeo_tgeo")]
pub fn ever_equal<O: ops::EverEqual<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::ever_equal_of(self.inner(), other) }
}

/// Return true if a temporal geo is ever different from a geo.
///
/// Over each operand type `ops::EverNotEqual` is implemented for.
#[doc(alias = "ever_ne_tgeo_geo")]
#[doc(alias = "ever_ne_tgeo_tgeo")]
pub fn ever_not_equal<O: ops::EverNotEqual<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::ever_not_equal_of(self.inner(), other) }
}

/// Return 1 if a temporal geo ever lies in a spatiotemporal box, 0 if not, and -1 on error.
///
/// Over each operand type `ops::EverOverlaps` is implemented for.
#[doc(alias = "ever_overlaps_tgeo_stbox")]
#[doc(alias = "ever_overlaps_tgeo_tgeo")]
pub fn ever_overlaps<O: ops::EverOverlaps<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::ever_overlaps_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value is in front of a spatiotemporal box.
///
/// Over each operand type `ops::Front` is implemented for.
#[doc(alias = "front_tspatial_stbox")]
#[doc(alias = "front_tspatial_tspatial")]
pub fn front<O: ops::Front<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::front_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value is to the left of a spatiotemporal box.
///
/// Over each operand type `ops::Left` is implemented for.
#[doc(alias = "left_tspatial_stbox")]
#[doc(alias = "left_tspatial_tspatial")]
pub fn left<O: ops::Left<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::left_of(self.inner(), other) }
}

/// Return the nearest approach distance between a temporal geo and a geometry/geography.
///
/// Over each operand type `ops::Nad` is implemented for.
#[doc(alias = "nad_tgeo_geo")]
#[doc(alias = "nad_tgeo_stbox")]
#[doc(alias = "nad_tgeo_tgeo")]
pub fn nad<O: ops::Nad<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::nad_of(self.inner(), other) }
}

/// Return the nearest approach instant between a temporal geo and a geometry/geography.
///
/// Over each operand type `ops::Nai` is implemented for.
#[doc(alias = "nai_tgeo_geo")]
#[doc(alias = "nai_tgeo_tgeo")]
pub fn nai<O: ops::Nai<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::nai_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value does not extend below a spatiotemporal box.
///
/// Over each operand type `ops::Overabove` is implemented for.
#[doc(alias = "overabove_tspatial_stbox")]
#[doc(alias = "overabove_tspatial_tspatial")]
pub fn overabove<O: ops::Overabove<TGeomPoint>>(&self, other: O) -> O::Output {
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
pub fn overafter<O: ops::Overafter<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::overafter_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value does not extend to the front of a spatiotemporal box.
///
/// Over each operand type `ops::Overback` is implemented for.
#[doc(alias = "overback_tspatial_stbox")]
#[doc(alias = "overback_tspatial_tspatial")]
pub fn overback<O: ops::Overback<TGeomPoint>>(&self, other: O) -> O::Output {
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
pub fn overbefore<O: ops::Overbefore<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::overbefore_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value does not extend above a spatiotemporal box.
///
/// Over each operand type `ops::Overbelow` is implemented for.
#[doc(alias = "overbelow_tspatial_stbox")]
#[doc(alias = "overbelow_tspatial_tspatial")]
pub fn overbelow<O: ops::Overbelow<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::overbelow_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value does not extend to the back of a spatiotemporal box.
///
/// Over each operand type `ops::Overfront` is implemented for.
#[doc(alias = "overfront_tspatial_stbox")]
#[doc(alias = "overfront_tspatial_tspatial")]
pub fn overfront<O: ops::Overfront<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::overfront_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value does not extend to the right of a spatiotemporal box.
///
/// Over each operand type `ops::Overleft` is implemented for.
#[doc(alias = "overleft_tspatial_stbox")]
#[doc(alias = "overleft_tspatial_tspatial")]
pub fn overleft<O: ops::Overleft<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::overleft_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value does not extend to the left of a spatiotemporal box.
///
/// Over each operand type `ops::Overright` is implemented for.
#[doc(alias = "overright_tspatial_stbox")]
#[doc(alias = "overright_tspatial_tspatial")]
pub fn overright<O: ops::Overright<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::overright_of(self.inner(), other) }
}

/// Return true if a spatiotemporal value is to the right of a spatiotemporal box.
///
/// Over each operand type `ops::Right` is implemented for.
#[doc(alias = "right_tspatial_stbox")]
#[doc(alias = "right_tspatial_tspatial")]
pub fn right<O: ops::Right<TGeomPoint>>(&self, other: O) -> O::Output {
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
pub fn same<O: ops::Same<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::same_of(self.inner(), other) }
}

/// Return a temporal Boolean that states whether a temporal geo and a geometry are disjoint.
///
/// Over each operand type `ops::TDisjoint` is implemented for.
#[doc(alias = "tdisjoint_tgeo_geo")]
#[doc(alias = "tdisjoint_tgeo_tgeo")]
pub fn t_disjoint<O: ops::TDisjoint<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_disjoint_of(self.inner(), other) }
}

/// Return the temporal equality of a temporal geo and a geo.
///
/// Over each operand type `ops::TEqual` is implemented for.
#[doc(alias = "teq_tgeo_geo")]
#[doc(alias = "teq_temporal_temporal")]
pub fn t_equal<O: ops::TEqual<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_equal_of(self.inner(), other) }
}

/// Return a temporal Boolean that states whether a temporal geo and a geometry intersect.
///
/// Over each operand type `ops::TIntersects` is implemented for.
#[doc(alias = "tintersects_tgeo_geo")]
#[doc(alias = "tintersects_tgeo_tgeo")]
pub fn t_intersects<O: ops::TIntersects<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_intersects_of(self.inner(), other) }
}

/// Return the temporal inequality of a temporal geo and a geo.
///
/// Over each operand type `ops::TNotEqual` is implemented for.
#[doc(alias = "tne_tgeo_geo")]
#[doc(alias = "tne_temporal_temporal")]
pub fn t_not_equal<O: ops::TNotEqual<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::t_not_equal_of(self.inner(), other) }
}

/// Return the temporal equality of a temporal geo and a geo.
///
/// Over each operand type `ops::TemporalEqual` is implemented for.
#[doc(alias = "teq_tgeo_geo")]
#[doc(alias = "teq_temporal_temporal")]
pub fn temporal_equal<O: ops::TemporalEqual<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::temporal_equal_of(self.inner(), other) }
}

/// Return a temporal Boolean that states whether a temporal geo and a geometry intersect.
///
/// Over each operand type `ops::TemporalIntersects` is implemented for.
#[doc(alias = "tintersects_tgeo_geo")]
#[doc(alias = "tintersects_tgeo_tgeo")]
pub fn temporal_intersects<O: ops::TemporalIntersects<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::temporal_intersects_of(self.inner(), other) }
}

/// Return the temporal inequality of a temporal geo and a geo.
///
/// Over each operand type `ops::TemporalNotEqual` is implemented for.
#[doc(alias = "tne_tgeo_geo")]
#[doc(alias = "tne_temporal_temporal")]
pub fn temporal_not_equal<O: ops::TemporalNotEqual<TGeomPoint>>(&self, other: O) -> O::Output {
// SAFETY: the pointer is the receiver's own value, alive for the call.
unsafe { O::temporal_not_equal_of(self.inner(), other) }
}
}
};
}

tgeompoint_members!(TGeomPoint);
tgeompoint_members!(TGeomPointInstant);
tgeompoint_members!(TGeomPointSequence);
tgeompoint_members!(TGeomPointSequenceSet);

temporal_from_ptr!(TGeomPoint; TGeomPointInstant, TGeomPointSequence, TGeomPointSequenceSet);
