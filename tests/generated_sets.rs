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

//! The set classes tools/objectgen.py generates from the catalog: a set made of values and read
//! back, a value found or not, a text argument and a text answer, and a set beside its span.

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use meos::*;

#[test]
fn a_set_of_integers_is_made_of_its_values_and_reads_them_back() {
    let set = IntSet::make(&[5, 1, 3, 1]);
    assert_eq!(set.values(), vec![1, 3, 5]);
    assert_eq!(set.num_values(), 3);
    assert_eq!(set.start_value(), 1);
    assert_eq!(set.end_value(), 5);
    assert_eq!(set, IntSet::from_text("{1, 3, 5}").unwrap());
    assert_eq!(set.as_text(), "{1, 3, 5}");
}

#[test]
fn a_value_found_or_not_is_an_option() {
    let set = IntSet::from_text("{1, 3, 5}").unwrap();
    assert_eq!(set.value_n(2), Some(3));
    assert_eq!(set.value_n(4), None);
    let texts = TextSet::from_text(r#"{"a", "b"}"#).unwrap();
    assert_eq!(texts.value_n(2), Some("b".to_owned()));
    assert_eq!(texts.value_n(3), None);
}

#[test]
fn a_text_set_takes_and_answers_texts() {
    let set = TextSet::make(&["pear", "apple"]);
    assert_eq!(set.values(), vec!["apple".to_owned(), "pear".to_owned()]);
    assert_eq!(set.start_value(), "apple");
    assert!(set.contains("pear"));
    assert!(!set.contains("plum"));
    assert_eq!(
        set.upper().values(),
        vec!["APPLE".to_owned(), "PEAR".to_owned()]
    );
    assert_eq!(set.union("plum").map(|s| s.num_values()), Some(3));
    assert_eq!(set.minus("pear"), Some(TextSet::make(&["apple"])));
    assert_eq!(TextSet::make(&["pear"]).minus("pear"), None);
}

#[test]
fn a_set_of_instants_and_a_set_of_dates_read_as_chrono_values() {
    let t1: DateTime<Utc> = Utc.with_ymd_and_hms(2001, 1, 1, 0, 0, 0).unwrap();
    let t2: DateTime<Utc> = Utc.with_ymd_and_hms(2001, 1, 2, 0, 0, 0).unwrap();
    let instants = TsTzSet::make(&[t2, t1]);
    assert_eq!(instants.values(), vec![t1, t2]);
    assert!(instants.contains(t1));
    let d = NaiveDate::from_ymd_opt(2001, 1, 1).unwrap();
    let dates = DateSet::make(&[d]);
    assert_eq!(dates.value_n(1), Some(d));
}

#[test]
fn a_set_answers_its_span_and_the_spans_of_its_values() {
    let set = FloatSet::from_text("{1.5, 2.5, 4}").unwrap();
    assert_eq!(set.to_span(), FloatSpan::from_text("[1.5, 4]").unwrap());
    assert_eq!(set.spans().len(), 3);
    assert_eq!(
        BigIntSet::make(&[10_000_000_000]).values(),
        vec![10_000_000_000]
    );
}
