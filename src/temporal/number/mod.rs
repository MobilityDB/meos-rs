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

    use crate::{OrderedTemporal, TBool, TFloat, TInt, Temporal};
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
}
