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

//! The members tools/objectgen.py gives the temporal types from the catalog, and the names of
//! meos 0.3.0 that tools/renames.py marks deprecated: each answers what its successor answers,
//! as PyMEOS's tests/released_names_test.py checks the names of PyMEOS 1.3.0. The tests are
//! laid out as those of the box classes, tests/generated_boxes.rs
//! (#a_box_of_a_number_answers_its_bounds).
#![allow(deprecated)]

use chrono::{TimeZone, Utc};
use geos::Geom;
use meos::*;

/// A temporal float of two instants, the value each test reads.
fn tfloat() -> TFloat {
    "[1@2001-01-01 00:00:00+00, 3@2001-01-03 00:00:00+00]".parse().unwrap()
}

/// The same value as its sequence struct.
fn sequence() -> TFloatSequence {
    TFloatSequence::try_from(tfloat()).unwrap()
}

/// A temporal boolean of two instants.
fn tbool() -> TBool {
    "[t@2001-01-01 00:00:00+00, f@2001-01-02 00:00:00+00]".parse().unwrap()
}

/// A temporal point of two instants.
fn tpoint() -> TGeomPoint {
    "[POINT(1 1)@2001-01-01 00:00:00+00, POINT(3 3)@2001-01-03 00:00:00+00]".parse().unwrap()
}

#[test]
fn a_temporal_value_answers_the_members_of_its_family_and_ancestors() {
    let t = tfloat();
    assert_eq!(t.tw_avg(), 2.0);
    assert_eq!(t.start_timestamptz(), Utc.with_ymd_and_hms(2001, 1, 1, 0, 0, 0).unwrap());
    let span: TsTzSpan = "[2001-01-01 00:00:00+00, 2001-01-03 00:00:00+00]".parse().unwrap();
    assert_eq!(t.to_tstzspan(), span);
    let constant: TFloat = "[2@2001-01-01 00:00:00+00, 2@2001-01-03 00:00:00+00]".parse().unwrap();
    let stepwise = constant.set_interp("step");
    assert_eq!(stepwise.interpolation(), TInterpolation::Stepwise);
    // The members are those of each struct of the family too.
    assert_eq!(sequence().tw_avg(), 2.0);
    assert!(sequence().lower_inc());
}

#[test]
fn a_member_answering_an_instant_or_a_sequence_answers_the_struct_of_the_family() {
    let start: TFloatSequence = tfloat().start_sequence();
    assert_eq!(start.num_instants(), 2);
    let at = Utc.with_ymd_and_hms(2001, 1, 1, 0, 0, 0).unwrap();
    let instant: TFloatInstant = TFloatInstant::make(1.5, at);
    assert_eq!(instant.timestamptz(), at);
    assert_eq!(instant.as_tinstant().to_string(), instant.to_string());
    assert_eq!(tfloat().sequences().len(), 1);
}

#[test]
fn a_spatial_member_takes_and_answers_a_geometry() {
    let point = geos::Geometry::new_from_wkt("POINT(2 2)").unwrap();
    assert_eq!(tpoint().e_touches(&point), Some(false));
    let centroid = tpoint().tw_centroid().unwrap();
    assert_eq!(centroid.to_wkt().unwrap(), "POINT (2 2)");
}

#[test]
fn a_renamed_time_member_answers_as_its_successor() {
    let t = tfloat();
    assert_eq!(t.start_timestamp(), t.start_timestamptz());
    assert_eq!(t.end_timestamp(), t.end_timestamptz());
    assert_eq!(t.timespan(), t.to_tstzspan());
    let span: TsTzSpan = "[2001-01-01 12:00:00+00, 2001-01-02 00:00:00+00]".parse().unwrap();
    assert_eq!(t.at_tstz_span(span.clone()), t.at_tstzspan(&span));
    assert_eq!(t.minus_tstz_span(span.clone()), t.minus_tstzspan(&span));
    assert_eq!(t.timestamp_n(1), t.timestamptz_n(1));
}

#[test]
fn a_renamed_comparison_answers_as_its_successor() {
    let t = tfloat();
    assert_eq!(t.temporal_eq_value(&2.0), t.t_equal(2.0));
    assert_eq!(t.temporal_lt(&t), t.t_less_than(&t));
    let later: TFloat = "[5@2001-01-05 00:00:00+00, 6@2001-01-06 00:00:00+00]".parse().unwrap();
    assert_eq!(t.merge_other(&later), t.merge(&later).unwrap());
}

#[test]
fn a_renamed_number_member_answers_as_its_successor() {
    let t = tfloat();
    assert_eq!(t.time_weighted_average(), t.tw_avg());
    assert_eq!(t.nearest_approach_distance(&t), t.nad(&t));
    assert_eq!(sequence().is_lower_inclusive(), sequence().lower_inc());
    let s = sequence();
    assert_eq!(s.simplify_douglas_peucker(0.5, false), s.douglas_peucker_simplify(0.5, false));
    let at = Utc.with_ymd_and_hms(2001, 1, 1, 0, 0, 0).unwrap();
    assert_eq!(TFloatInstant::from_value_and_timestamp(1.5, at), TFloatInstant::make(1.5, at));
}

#[test]
fn a_renamed_boolean_member_answers_as_its_successor() {
    let t = tbool();
    assert_eq!(t.temporal_and(&t), t.t_and(&t));
    assert_eq!(t.temporal_or(&t), t.t_or(&t));
}

#[test]
fn a_renamed_spatial_member_answers_as_its_successor() {
    let t = tpoint();
    assert_eq!(t.stbox(), t.to_stbox());
    assert_eq!(t.x(), t.get_x());
    let stbox: STBox = "STBOX X((0, 0), (4, 4))".parse().unwrap();
    assert_eq!(t.is_contained_in_stbox(&stbox), t.contained(&stbox));
    assert_eq!(t.ever_intersects(&t), t.e_intersects(&t));
}

/// #a_renamed_spatial_member_answers_as_its_successor over the geodetic families, whose
/// members bind the spheroid argument to its SQL default.
#[test]
fn a_renamed_geodetic_member_answers_as_its_successor_on_the_spheroid() {
    let east = geos::Geometry::new_from_wkt("POINT(3 0)").unwrap();
    let point: TGeogPoint = "[POINT(0 0)@2001-01-01, POINT(2 0)@2001-01-02]".parse().unwrap();
    assert_eq!(Some(point.nearest_approach_distance_to_geometry(&east)), point.nad(&east));
    assert_eq!(point.nearest_approach_distance(&point), point.nad(&point));
    assert_eq!(point.distance(&point), point.t_distance(&point));
    let region: TGeography = "[POINT(0 0)@2001-01-01, POINT(2 0)@2001-01-02]".parse().unwrap();
    assert_eq!(Some(region.nearest_approach_distance_to_geometry(&east)), region.nad(&east));
    // One degree of the equator, in meters on the spheroid.
    let distance = region.nad(&east).unwrap();
    assert!((distance - 6_378_137.0 * 1_f64.to_radians()).abs() < 1e-3, "{distance} m");
}

#[test]
fn a_renamed_span_member_answers_as_its_successor() {
    let span: FloatSpan = "[1.5, 2.5]".parse().unwrap();
    assert_eq!(span.distance_to_value(&4.0), span.distance(4.0));
    assert_eq!(span.is_lower_inclusive(), span.lower_inc());
}
