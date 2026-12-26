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

//! The span and span-set classes tools/objectgen.py generates from the catalog: an operation of
//! several operand types, an answer MEOS may not give, a text MEOS refuses, the standard traits,
//! a block of spans, and a 0.3.0 trait method beside the generated method of its name.

use std::collections::HashSet;

use chrono::{NaiveDate, TimeDelta};
use meos::*;

fn float_span(text: &str) -> FloatSpan {
    FloatSpan::from_text(text).unwrap()
}

#[test]
fn an_operation_takes_each_operand_type_the_catalog_gives_it() {
    let span = float_span("[1, 3)");
    assert!(span.contains(2.0));
    assert!(span.contains(&2.0));
    assert!(span.contains(&float_span("[1.5, 2.5]")));
    assert!(span.adjacent(&float_span("[3, 4]")));
    let set = FloatSpanSet::from_text("{[3, 4], [6, 7]}").unwrap();
    assert!(span.adjacent(&set));
    assert!((span.distance(5.0) - 2.0).abs() < 1e-12);
}

#[test]
fn an_answer_meos_may_not_give_is_an_option() {
    let span = float_span("[1, 3)");
    assert_eq!(span.intersection(&float_span("[5, 6]")), None);
    assert_eq!(span.intersection(&float_span("[2, 6]")), Some(float_span("[2, 3)")));
}

#[test]
fn a_text_meos_refuses_is_a_parse_error() {
    assert!(FloatSpan::from_text("[1, ").is_err());
    let span = float_span("[1.5, 3.5)");
    assert_eq!(span.as_text(15), "[1.5, 3.5)");
    assert_eq!(span.lower(), 1.5);
    assert!(span.lower_inc());
    assert!(!span.upper_inc());
}

#[test]
fn the_standard_traits_are_the_catalog_members_of_their_name() {
    let a = float_span("[1, 2]");
    let b = float_span("[3, 4]");
    assert_eq!(a.clone(), a);
    assert_ne!(a, b);
    let mut spans = vec![b.clone(), a.clone()];
    spans.sort();
    assert_eq!(spans, vec![a.clone(), b.clone()]);
    let distinct: HashSet<FloatSpan> = [a.clone(), a, b].into_iter().collect();
    assert_eq!(distinct.len(), 2);
}

#[test]
fn a_block_of_spans_is_a_vector_of_owned_spans() {
    let set = IntSpanSet::from_text("{[1, 3), [5, 8)}").unwrap();
    let spans = set.spans();
    assert_eq!(spans.len(), 2);
    assert_eq!(spans[1], IntSpan::from_text("[5, 8)").unwrap());
    assert_eq!(set.num_spans(), 2);
    assert_eq!(set.span_n(1), Some(IntSpan::from_text("[1, 3)").unwrap()));
    assert_eq!(set.span_n(3), None);
}

#[test]
fn a_class_meos_0_3_lacked_is_generated_with_the_others() {
    let span = BigIntSpan::from_text("[10000000000, 10000000005)").unwrap();
    assert_eq!(span.lower(), 10_000_000_000_i64);
    assert_eq!(span.width(), 5);
}

#[test]
fn a_hex_wkb_round_trip_takes_a_wkb_variant() {
    let span = float_span("[1, 3)");
    let hex = span.as_hexwkb(WKBVariant::NDR);
    assert_eq!(FloatSpan::from_hexwkb(&hex).unwrap(), span);
}

#[test]
fn a_time_span_shifts_by_an_interval_and_a_date_span_by_days() {
    let tstz = TsTzSpan::from_text("[2001-01-01, 2001-01-03]").unwrap();
    assert_eq!(
        tstz.shift(TimeDelta::days(1)),
        TsTzSpan::from_text("[2001-01-02, 2001-01-04]").unwrap()
    );
    assert_eq!(tstz.duration(), TimeDelta::days(2));
    let date = DateSpan::from_text("[2001-01-01, 2001-01-03]").unwrap();
    let shifted = date.shift(5);
    // The 0.3.0 trait method of the name answers the same through its trait.
    assert_eq!(shifted, Span::shift(&date, TimeDelta::days(5)));
    assert_eq!(shifted.lower(), NaiveDate::from_ymd_opt(2001, 1, 6).unwrap());
}
