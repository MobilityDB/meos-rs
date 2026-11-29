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

pub mod tfloat;
pub mod tint;
pub mod tnumber;

#[cfg(test)]
#[serial_test::serial]
mod tests {
    use crate::{meos_initialize, meos_initialize_timezone};

    use super::*;

    #[test]
    fn instant_tint() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let string = "1@2018-01-01 08:00:00+00";
        let result: tint::TInt = string.parse().unwrap();
        assert_eq!(
            format!("{result:?}"),
            format!("Instant({})", string.to_owned())
        );
    }

    #[test]
    fn sequence_tint() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let string = "[1@2018-01-01 08:00:00+00]";
        let result: tint::TInt = string.parse().unwrap();
        assert_eq!(
            format!("{result:?}"),
            format!("Sequence({})", string.to_owned())
        );
    }

    #[test]
    fn sequence_set_tint() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let string = "{[1@2018-01-01 08:00:00+00]}";
        let result: tint::TInt = string.parse().unwrap();
        assert_eq!(
            format!("{result:?}"),
            format!("SequenceSet({})", string.to_owned())
        );
    }

    #[test]
    fn instant_tfloat() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let string = "1@2018-01-01 08:00:00+00";
        let result: tfloat::TFloat = string.parse().unwrap();
        assert_eq!(
            format!("{result:?}"),
            format!("Instant({})", string.to_owned())
        );
    }

    #[test]
    fn sequence_tfloat() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let string = "[1@2018-01-01 08:00:00+00]";
        let result: tfloat::TFloat = string.parse().unwrap();
        assert_eq!(
            format!("{result:?}"),
            format!("Sequence({})", string.to_owned())
        );
    }

    #[test]
    fn sequence_set_tfloat() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let string = "{[1@2018-01-01 08:00:00+00]}";
        let result: tfloat::TFloat = string.parse().unwrap();
        assert_eq!(
            format!("{result:?}"),
            format!("SequenceSet({})", string.to_owned())
        );
    }

    use crate::{
        FloatSpan, FloatSpanSet, OrderedTemporal, TBool, TFloat, TFloatInstant, TInstant, TInt,
        TInterpolation, TNumber, Temporal, TsTzSpan, TsTzSpanSet,
    };
    use chrono::{TimeDelta, TimeZone, Utc};

    fn day(day: u32) -> chrono::DateTime<Utc> {
        Utc.with_ymd_and_hms(2001, 1, day, 0, 0, 0).unwrap()
    }

    #[test]
    fn the_values_of_a_temporal_number_are_read_once() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let tint: TInt = "{1@2001-01-01, 3@2001-01-02, 1@2001-01-03}"
            .parse()
            .unwrap();
        let mut values = tint.values();
        values.sort_unstable();
        assert_eq!(values, [1, 3]);
        let tfloat: TFloat = "{1.5@2001-01-01, 2.5@2001-01-02}".parse().unwrap();
        let mut values = tfloat.values();
        values.sort_by(f64::total_cmp);
        assert_eq!(values, [1.5, 2.5]);
        assert_eq!(tint.ever_less_than_value(2), Some(true));
        assert_eq!(tint.always_greater_than_value(0), Some(true));
        assert_eq!(tint.ever_equal_than_value(3), Some(true));
        let above_two: TBool = "{f@2001-01-01, t@2001-01-02, f@2001-01-03}"
            .parse()
            .unwrap();
        assert_eq!(tint.temporal_greater_than_value(&2), above_two);
    }

    #[test]
    fn a_temporal_float_lists_its_instants_timestamps_and_segments() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let tfloat: TFloat = "[1@2001-01-01, 3@2001-01-02, 2@2001-01-03]"
            .parse()
            .unwrap();
        let instants = tfloat.instants();
        assert_eq!(instants.len(), 3);
        assert!((instants[1].start_value() - 3.0).abs() < f64::EPSILON);
        assert_eq!(tfloat.timestamps(), [day(1), day(2), day(3)]);
        let segments = tfloat.segments();
        assert_eq!(segments.len(), 2);
        assert!((segments[1].start_value() - 3.0).abs() < f64::EPSILON);
    }

    #[test]
    fn time_split_cuts_a_temporal_float_at_each_bin() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let tfloat: TFloat = "[1@2001-01-01, 3@2001-01-03)".parse().unwrap();
        let pieces = tfloat.time_split(TimeDelta::days(1), day(1));
        assert_eq!(pieces.len(), 2);
        assert!((pieces[0].start_value() - 1.0).abs() < f64::EPSILON);
        assert!((pieces[1].start_value() - 2.0).abs() < f64::EPSILON);
    }

    #[test]
    fn removing_all_of_a_temporal_number_leaves_none() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let tfloat: TFloat = "1@2001-01-01".parse().unwrap();
        let span = || "[2001-01-01, 2001-01-02]".parse::<TsTzSpan>().unwrap();
        let span_set = || "{[2001-01-01, 2001-01-02]}".parse::<TsTzSpanSet>().unwrap();
        assert_eq!(tfloat.minus_value(1.0), None);
        assert_eq!(tfloat.minus_values(&[1.0]), None);
        assert_eq!(tfloat.minus_timestamp(day(1)), None);
        assert_eq!(tfloat.minus_timestamp_set(&[day(1)]), None);
        assert_eq!(tfloat.minus_tstz_span(span()), None);
        assert_eq!(tfloat.minus_tstz_span_set(span_set()), None);
        assert_eq!(tfloat.minus_min(), None);
        assert_eq!(tfloat.minus_max(), None);
        assert_eq!(
            tfloat.minus_span("[0, 2]".parse::<FloatSpan>().unwrap()),
            None
        );
        assert_eq!(
            tfloat.minus_span_set("{[0, 2]}".parse::<FloatSpanSet>().unwrap()),
            None
        );
        assert_eq!(tfloat.delete_at_timestamp(day(1), true), None);
        assert_eq!(tfloat.delete_at_tstz_span(span(), true), None);
        assert_eq!(tfloat.delete_at_tstz_span_set(span_set(), true), None);
        let instant = TFloatInstant::from_value_and_timestamp(1.0, day(1));
        assert_eq!(instant.minus_value(1.0), None);
        let tint: TInt = "1@2001-01-01".parse().unwrap();
        assert_eq!(tint.minus_value(1), None);
    }

    #[test]
    fn restricting_a_temporal_number_to_a_time_or_extreme_it_lacks_gives_none() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let tfloat: TFloat = "[1@2001-01-01, 2@2001-01-02]".parse().unwrap();
        assert_eq!(tfloat.at_timestamp(day(5)), None);
        let later: TsTzSpan = "[2001-01-05, 2001-01-06]".parse().unwrap();
        assert_eq!(tfloat.at_tstz_span(later), None);
        let later: TsTzSpanSet = "{[2001-01-05, 2001-01-06]}".parse().unwrap();
        assert_eq!(tfloat.at_tstz_span_set(later), None);
        let open_start: TFloat = "(1@2001-01-01, 2@2001-01-02]".parse().unwrap();
        assert_eq!(open_start.at_min(), None);
        let open_end: TFloat = "[1@2001-01-01, 2@2001-01-02)".parse().unwrap();
        assert_eq!(open_end.at_max(), None);
    }

    #[test]
    fn restricting_a_continuous_sequence_can_give_a_sequence_set() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let TFloat::Sequence(down_and_up) = "[1@2001-01-01, 2@2001-01-02, 1@2001-01-03]"
            .parse()
            .unwrap()
        else {
            unreachable!("the text is a sequence")
        };
        let minimum: TFloat = "{[1@2001-01-01], [1@2001-01-03]}".parse().unwrap();
        assert_eq!(down_and_up.at_min(), Some(minimum));
        let TFloat::Sequence(rising) = "[1@2001-01-01, 3@2001-01-03]".parse().unwrap() else {
            unreachable!("the text is a sequence")
        };
        let two_spans: TsTzSpanSet = "{[2001-01-01, 2001-01-01 12:00], [2001-01-02, 2001-01-03]}"
            .parse()
            .unwrap();
        let at: TFloat = "{[1@2001-01-01, 1.5@2001-01-01 12:00], [2@2001-01-02, 3@2001-01-03]}"
            .parse()
            .unwrap();
        assert_eq!(rising.at_tstz_span_set(two_spans), Some(at));
        let minus: TFloat =
            "{[1@2001-01-01, 1.5@2001-01-01 12:00), (2.5@2001-01-02 12:00, 3@2001-01-03]}"
                .parse()
                .unwrap();
        assert_eq!(
            rising.minus_span("[1.5, 2.5]".parse::<FloatSpan>().unwrap()),
            Some(minus)
        );
    }

    #[test]
    fn a_temporal_number_restricts_to_values_and_timestamps() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let tfloat: TFloat = "[1@2001-01-01, 2@2001-01-02]".parse().unwrap();
        let at_one: TFloat = "{[1@2001-01-01]}".parse().unwrap();
        assert_eq!(tfloat.at_values(&[1.0]), Some(at_one));
        let minus: TFloat =
            "{[1@2001-01-01, 1.5@2001-01-01 12:00), (1.5@2001-01-01 12:00, 2@2001-01-02]}"
                .parse()
                .unwrap();
        assert_eq!(tfloat.minus_values(&[1.5]), Some(minus));
        let after_start: TFloat = "{(1@2001-01-01, 2@2001-01-02]}".parse().unwrap();
        assert_eq!(tfloat.minus_timestamp_set(&[day(1)]), Some(after_start));
        let tint: TInt = "[1@2001-01-01, 2@2001-01-02]".parse().unwrap();
        let at_one: TInt = "{[1@2001-01-01, 1@2001-01-02)}".parse().unwrap();
        assert_eq!(tint.at_values(&[1]), Some(at_one));
        let at_two: TInt = "{[2@2001-01-02]}".parse().unwrap();
        assert_eq!(tint.minus_values(&[1]), Some(at_two));
    }

    #[test]
    fn temporal_numbers_without_a_common_time_combine_into_none() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let early: TFloat = "[1@2001-01-01, 2@2001-01-02]".parse().unwrap();
        let late: TFloat = "[1@2001-01-05, 2@2001-01-06]".parse().unwrap();
        assert_eq!(early.add(&late), None);
        assert_eq!(early.substract(&late), None);
        assert_eq!(early.multiplicate(&late), None);
        assert_eq!(early.divide(&late), None);
        assert_eq!(early.distance(&late), None);
        assert_eq!(early.nearest_approach_distance(&late), None);
        assert_eq!(early.temporal_equal(&late), None);
        assert_eq!(early.temporal_not_equal(&late), None);
        assert_eq!(early.temporal_greater_than(&late), None);
        assert_eq!(early.temporal_greater_or_equal_than(&late), None);
        assert_eq!(early.temporal_lower_than(&late), None);
        assert_eq!(early.temporal_lower_or_equal_than(&late), None);
        assert_eq!(early.always_equal(&late), None);
        assert_eq!(early.ever_equal(&late), None);
        assert_eq!(early.always_less(&late), None);
        let early: TInt = "[1@2001-01-01, 2@2001-01-02]".parse().unwrap();
        let late: TInt = "[1@2001-01-05, 2@2001-01-06]".parse().unwrap();
        assert_eq!(early.nearest_approach_distance(&late), None);
    }

    #[test]
    fn temporal_numbers_combine_over_their_common_time() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let rising: TFloat = "[1@2001-01-01, 3@2001-01-03]".parse().unwrap();
        let falling: TFloat = "[3@2001-01-02, 1@2001-01-04]".parse().unwrap();
        let sum: TFloat = "[5@2001-01-02, 5@2001-01-03]".parse().unwrap();
        assert_eq!(rising.add(&falling), Some(sum));
        let distance: TFloat = "[1@2001-01-02, 0@2001-01-02 12:00, 1@2001-01-03]"
            .parse()
            .unwrap();
        assert_eq!(rising.distance(&falling), Some(distance));
        assert_eq!(rising.nearest_approach_distance(&falling), Some(0.0));
        let lower: TBool = "[t@2001-01-02, f@2001-01-02 12:00, f@2001-01-03]"
            .parse()
            .unwrap();
        assert_eq!(rising.temporal_lower_than(&falling), Some(lower));
        let tint: TInt = "[1@2001-01-01, 1@2001-01-02]".parse().unwrap();
        assert_eq!(tint.nearest_approach_distance(&tint), Some(0));
    }

    #[test]
    fn a_continuous_sequence_compared_at_a_crossing_gives_a_sequence_set() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let TFloat::Sequence(rising) = "[1@2001-01-01, 3@2001-01-03]".parse().unwrap() else {
            unreachable!("the text is a sequence")
        };
        let TFloat::Sequence(falling) = "[3@2001-01-01, 1@2001-01-03]".parse().unwrap() else {
            unreachable!("the text is a sequence")
        };
        let at_two: TBool = "{[f@2001-01-01, t@2001-01-02], (f@2001-01-02, f@2001-01-03]}"
            .parse()
            .unwrap();
        let equal = rising.temporal_equal_value(&2.0);
        assert!(matches!(equal, TBool::SequenceSet(_)), "{equal:?}");
        assert_eq!(equal, at_two);
        let equal = rising.temporal_equal(&falling).unwrap();
        assert!(matches!(equal, TBool::SequenceSet(_)), "{equal:?}");
        assert_eq!(equal, at_two);
        let at_one: TBool = "{[t@2001-01-01], (f@2001-01-01, f@2001-01-03]}"
            .parse()
            .unwrap();
        let lower = rising.temporal_lower_or_equal_than_value(&1.0);
        assert!(matches!(lower, TBool::SequenceSet(_)), "{lower:?}");
        assert_eq!(lower, at_one);
    }

    #[test]
    fn comparisons_keep_the_subtype_meos_keeps() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let TInt::Sequence(steps) = "[1@2001-01-01, 3@2001-01-02, 1@2001-01-03]"
            .parse()
            .unwrap()
        else {
            unreachable!("the text is a sequence")
        };
        let at_three: TBool = "[f@2001-01-01, t@2001-01-02, f@2001-01-03]"
            .parse()
            .unwrap();
        let equal = steps.temporal_equal_value(&3);
        assert!(matches!(equal, TBool::Sequence(_)), "{equal:?}");
        assert_eq!(equal, at_three);
        let instant = TFloatInstant::from_value_and_timestamp(2.0, day(1));
        let at_two: TBool = "t@2001-01-01".parse().unwrap();
        let equal = instant.temporal_equal_value(&2.0);
        assert!(matches!(equal, TBool::Instant(_)), "{equal:?}");
        assert_eq!(equal, at_two);
    }

    #[test]
    fn the_deltas_of_a_temporal_number_instant_are_none() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let instant: TFloat = "1@2001-01-01".parse().unwrap();
        assert_eq!(instant.delta_value(), None);
        let tfloat: TFloat = "[1@2001-01-01, 3@2001-01-02, 2@2001-01-03]"
            .parse()
            .unwrap();
        let deltas: TFloat = "Interp=Step;[2@2001-01-01, -1@2001-01-02, -1@2001-01-03)"
            .parse()
            .unwrap();
        assert_eq!(tfloat.delta_value(), Some(deltas));
    }

    #[test]
    fn sampling_a_temporal_number_between_two_sampling_times_gives_none() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let within_a_day: TFloat = "[1@2001-01-01 10:00, 2@2001-01-01 11:00]".parse().unwrap();
        let sampled =
            within_a_day.temporal_sample(TimeDelta::days(1), day(1), TInterpolation::Linear);
        assert_eq!(sampled, None);
        let sequence_set: TFloat = "{[1@2001-01-01, 3@2001-01-03]}".parse().unwrap();
        let sampled =
            sequence_set.temporal_sample(TimeDelta::days(1), day(1), TInterpolation::Discrete);
        assert_eq!(
            format!("{sampled:?}"),
            "Some(Sequence({1@2001-01-01 00:00:00+00, 2@2001-01-02 00:00:00+00, \
             3@2001-01-03 00:00:00+00}))"
        );
    }
}
