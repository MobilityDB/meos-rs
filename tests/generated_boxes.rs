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

//! The box classes tools/objectgen.py generates from the catalog: a box made of a value, its
//! bounds answered or not, its text, its operations, and the tiles that cover it.

use chrono::{TimeDelta, TimeZone, Utc};
use meos::*;

#[test]
fn a_box_of_a_number_answers_its_bounds() {
    let tbox = TBox::from_int(42);
    assert_eq!(tbox.x_min(), Some(42.0));
    assert_eq!(tbox.x_max(), Some(42.0));
    assert_eq!(tbox.t_min(), None);
    assert_eq!(TBox::from_float(1.5).x_min(), Some(1.5));
}

#[test]
fn a_box_reads_and_writes_its_text() {
    let text = "TBOXFLOAT X([1.5, 2.5])";
    let tbox = TBox::from_text(text).unwrap();
    assert_eq!(tbox.to_string(), text);
    assert_eq!(format!("{tbox:?}"), text);
    assert!(TBox::from_text("TBOX(").is_err());
    let stbox = STBox::from_text("STBOX X((1, 2),(3, 4))").unwrap();
    assert_eq!(stbox.clone(), stbox);
    assert!(stbox.has_x());
    assert_eq!(stbox.x_min(), Some(1.0));
}

#[test]
fn the_operations_of_a_box_answer_as_meos_does() {
    let a = TBox::from_text("TBOXFLOAT X([1, 3])").unwrap();
    let b = TBox::from_text("TBOXFLOAT X([2, 4])").unwrap();
    assert!(a.overlaps(&b));
    assert_eq!(a.intersection(&b), Some(TBox::from_text("TBOXFLOAT X([2, 3])").unwrap()));
    assert_eq!(a.intersection(&TBox::from_text("TBOXFLOAT X([5, 6])").unwrap()), None);
    assert_eq!(a.to_floatspan(), FloatSpan::from_text("[1, 3]").unwrap());
    let s = STBox::from_text("STBOX X((1, 1),(2, 2))").unwrap();
    assert_eq!(s.expand_space(1.0), Some(STBox::from_text("STBOX X((0, 0),(3, 3))").unwrap()));
}

#[test]
fn a_time_box_shifts_and_expands_by_an_interval() {
    let t = Utc.with_ymd_and_hms(2001, 1, 1, 0, 0, 0).unwrap();
    let tbox = TBox::from_text("TBOX T([2001-01-01 00:00:00+00, 2001-01-02 00:00:00+00])").unwrap();
    assert_eq!(tbox.t_min(), Some(t));
    let shifted = tbox.shift_scale_time(TimeDelta::days(1), TimeDelta::days(2));
    assert_eq!(shifted.t_min(), Some(t + TimeDelta::days(1)));
    let expanded = tbox.expand_time(TimeDelta::days(1)).unwrap();
    assert_eq!(expanded.t_min(), Some(t - TimeDelta::days(1)));
}

#[test]
fn the_value_tiles_of_a_box_are_a_vector_of_boxes() {
    let tbox = TBox::from_text("TBOXINT X([1, 10])").unwrap();
    let tiles = tbox.value_tiles_int(5, 0, true);
    // The tiles are aligned on the origin 0: [0, 5), [5, 10) and [10, 15).
    assert_eq!(tiles.len(), 3);
    assert_eq!(tiles[0].x_min(), Some(0.0));
}
