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

use crate::utils::take_meos_string;
use std::{
    fmt::Debug,
    ops::{BitAnd, Range, RangeInclusive},
};

use chrono::{DateTime, TimeDelta, TimeZone, Utc};

use crate::{
    collections::{base::{Collection, Span, impl_collection}},
    errors::ParseError,
    utils::{create_interval, from_meos_timestamp, from_owned_interval, to_meos_timestamp},
    BoundingBox,
};
use crate::generated::TsTzSpan;

impl Collection for TsTzSpan {
    impl_collection!(span, DateTime<Utc>);

    fn contains(&self, content: &DateTime<Utc>) -> bool {
        unsafe { meos_call!(meos_sys::contains_span_timestamptz(self.inner(), to_meos_timestamp(content))) }
    }
}

impl Span for TsTzSpan {
    type SubsetType = TimeDelta;
    fn inner(&self) -> *const meos_sys::Span {
        TsTzSpan::inner(self)
    }

    /// Creates a new `TsTzSpan` from an inner podateer to a `meos_sys::Span`.
    ///
    /// # Arguments
    /// * `inner` - A podateer to the inner `meos_sys::Span`.
    ///
    /// ## Returns
    /// * A new `TsTzSpan` instance.
    fn from_inner(inner: *mut meos_sys::Span) -> Self {
        TsTzSpan::from_inner(inner)
    }

    /// Returns the lower bound of the span.
    ///
    /// ## Returns
    /// * The lower bound as a `DateTime`.
    ///
    /// ## Example
    /// ```
    /// # use meos::meos_initialize;
    /// # meos_initialize();
    /// # use meos::TsTzSpan;
    /// # use meos::Span;
    /// # use chrono::naive::NaiveDate;
    ///
    /// let from_ymd_opt = |y, m, d| NaiveDate::from_ymd_opt(y, m, d)
    ///                                 .unwrap().and_hms_opt(0, 0, 0)
    ///                                 .unwrap().and_utc();
    ///
    /// let span: TsTzSpan = (from_ymd_opt(2023, 1, 1)..from_ymd_opt(2023, 1, 15)).into();
    /// let lower = span.lower();
    /// assert_eq!(lower, from_ymd_opt(2023, 1, 1));
    /// ```
    fn lower(&self) -> Self::Type {
        let timestamp = unsafe { meos_call!(meos_sys::tstzspan_lower(self.inner())) };
        from_meos_timestamp(timestamp)
    }

    /// Returns the upper bound of the span.
    ///
    /// ## Returns
    /// * The upper bound as a `DateTime`.
    ///
    /// ## Example
    /// ```
    /// # use meos::meos_initialize;
    /// # meos_initialize();
    /// # use meos::TsTzSpan;
    /// # use meos::Span;
    /// # use chrono::naive::NaiveDate;
    ///
    /// let from_ymd_opt = |y, m, d| NaiveDate::from_ymd_opt(y, m, d)
    ///                                 .unwrap().and_hms_opt(0, 0, 0)
    ///                                 .unwrap().and_utc();
    ///
    /// let span: TsTzSpan = (from_ymd_opt(2023, 1, 1)..from_ymd_opt(2023, 1, 15)).into();
    /// let upper = span.upper();
    /// assert_eq!(upper, from_ymd_opt(2023, 1, 15));
    /// ```
    fn upper(&self) -> Self::Type {
        let timestamp = unsafe { meos_call!(meos_sys::tstzspan_upper(self.inner())) };
        from_meos_timestamp(timestamp)
    }

    /// Return a new `TsTzSpan` with the lower and upper bounds shifted by `delta`.
    ///
    /// # Arguments
    /// * `delta` - The value to shift by, as a `DateTime`.
    ///
    /// # Returns
    /// A new `TsTzSpan` instance.
    ///
    /// # Example
    /// ```
    /// # use meos::TsTzSpan;
    /// # use meos::Span;
    /// # use meos::meos_initialize;
    /// use chrono::naive::NaiveDate;
    /// use chrono::TimeDelta;
    /// # meos_initialize();
    ///
    /// let from_ymd_opt = |y, m, d| NaiveDate::from_ymd_opt(y, m, d)
    ///                                 .unwrap().and_hms_opt(0, 0, 0)
    ///                                 .unwrap().and_utc();
    ///
    /// let span: TsTzSpan = (from_ymd_opt(2023, 1, 1)..from_ymd_opt(2023, 1, 15)).into();
    /// let shifted_span = span.shift(TimeDelta::weeks(8));
    /// let expected_span: TsTzSpan = (from_ymd_opt(2023, 2, 26)..from_ymd_opt(2023, 3, 12)).into();
    /// assert_eq!(shifted_span, expected_span);
    /// ```
    fn shift(&self, delta: TimeDelta) -> TsTzSpan {
        Span::shift_scale(self, Some(delta), None)
    }

    /// Return a new `TsTzSpan` with the lower and upper bounds scaled so that the width is `width`.
    ///
    /// # Arguments
    /// * `width` - The new width, as a `DateTime`.
    ///
    /// # Returns
    /// A new `TsTzSpan` instance.
    ///
    /// # Example
    /// ```
    /// # use meos::TsTzSpan;
    /// # use meos::Span;
    /// # use meos::meos_initialize;
    /// use chrono::naive::NaiveDate;
    /// use chrono::TimeDelta;
    /// # meos_initialize();
    ///
    /// let from_ymd_opt = |y, m, d| NaiveDate::from_ymd_opt(y, m, d)
    ///                                 .unwrap().and_hms_opt(0, 0, 0)
    ///                                 .unwrap().and_utc();
    ///
    /// let span: TsTzSpan = (from_ymd_opt(2023, 1, 1)..from_ymd_opt(2023, 1, 15)).into();
    /// let scaled_span = span.scale(TimeDelta::weeks(4));
    /// let expected_span: TsTzSpan = (from_ymd_opt(2023, 1, 1)..from_ymd_opt(2023, 1, 29)).into();
    /// assert_eq!(scaled_span, expected_span);
    /// ```
    fn scale(&self, width: TimeDelta) -> TsTzSpan {
        Span::shift_scale(self, None, Some(width))
    }

    /// Return a new `TsTzSpan` with the lower and upper bounds shifted by `delta` and scaled so that the width is `width`.
    ///
    /// # Arguments
    /// * `delta` - The value to shift by, as a `DateTime`.
    /// * `width` - The new width, as a `DateTime`.
    ///
    /// # Returns
    /// A new `TsTzSpan` instance.
    ///
    /// # Example
    /// ```
    /// # use meos::TsTzSpan;
    /// # use meos::Span;
    /// use chrono::naive::NaiveDate;
    /// use chrono::TimeDelta;
    /// # use meos::meos_initialize;
    /// # meos_initialize();
    /// let from_ymd_opt = |y, m, d| NaiveDate::from_ymd_opt(y, m, d)
    ///                                 .unwrap().and_hms_opt(0, 0, 0)
    ///                                 .unwrap().and_utc();
    ///
    /// let span: TsTzSpan = (from_ymd_opt(2023, 1, 1)..from_ymd_opt(2023, 1, 15)).into();
    /// let shifted_scaled_span = Span::shift_scale(&span, Some(TimeDelta::weeks(4)), Some(TimeDelta::weeks(4)));
    /// let expected_span: TsTzSpan = (from_ymd_opt(2023, 1, 29)..from_ymd_opt(2023, 2, 26)).into();
    /// assert_eq!(shifted_scaled_span, expected_span);
    /// ```
    fn shift_scale(&self, delta: Option<TimeDelta>, width: Option<TimeDelta>) -> TsTzSpan {
        let d = {
            if let Some(d) = delta {
                                &raw const *Box::new(create_interval(d))
            } else {
                std::ptr::null()
            }
        };

        let w = {
            if let Some(w) = width {
                                &raw const *Box::new(create_interval(w))
            } else {
                std::ptr::null()
            }
        };

        let modified = unsafe {
            match (delta, width) {
                (Some(_), None) => meos_call!(meos_sys::tstzspan_shift(self.inner(), d)),
                (None, Some(_)) => meos_call!(meos_sys::tstzspan_scale(self.inner(), w)),
                _ => meos_call!(meos_sys::tstzspan_shift_scale(self.inner(), d, w)),
            }
        };
        TsTzSpan::from_inner(modified)
    }
    /// Calculates the distance between this `TsTzSpan` and a specific timestamp (`value`).
    ///
    /// ## Arguments
    /// * `value` - Anvalue `TsTzSpan` to calculate the distance to.
    ///
    /// ## Returns
    /// A `TimeDelta` representing the distance in seconds between the two spans.
    ///
    /// ## Example
    /// ```
    /// # use meos::TsTzSpan;
    /// # use meos::meos_initialize;
    /// use std::str::FromStr;
    /// # use meos::Span;
    /// use chrono::TimeDelta;
    /// # meos_initialize();
    /// let span1 = TsTzSpan::from_str("[2019-09-08 00:00:00+00, 2019-09-10 00:00:00+00]").unwrap();
    /// let span2 = TsTzSpan::from_str("[2019-09-12 00:00:00+00, 2019-09-14 00:00:00+00]").unwrap();
    /// let distance = span1.distance_to_span(&span2);
    /// assert_eq!(distance, TimeDelta::days(2));
    /// ```
    fn distance_to_value(&self, value: &Self::Type) -> TimeDelta {
        unsafe {
            from_owned_interval(meos_call!(meos_sys::distance_span_timestamptz(
                self.inner(),
                to_meos_timestamp(value),
            )))
        }
    }

    /// Calculates the distance between this `TsTzSpan` and another `TsTzSpan`.
    ///
    /// ## Arguments
    /// * `other` - Another `TsTzSpan` to calculate the distance to.
    ///
    /// ## Returns
    /// A `TimeDelta` representing the distance in seconds between the two spans.
    ///
    /// ## Example
    /// ```
    /// # use meos::TsTzSpan;
    /// # use meos::Span;
    /// # use chrono::{TimeDelta, TimeZone, Utc};
    /// # use meos::meos_initialize;
    /// use std::str::FromStr;
    /// # meos_initialize();
    /// let span_set1 = TsTzSpan::from_str("[2019-09-08 00:00:00+00, 2019-09-10 00:00:00+00]").unwrap();
    /// let span_set2 = TsTzSpan::from_str("[2018-08-07 00:00:00+00, 2018-08-17 00:00:00+00]").unwrap();
    /// let distance = span_set1.distance_to_span(&span_set2);
    /// assert_eq!(distance, TimeDelta::days(387));
    /// ```
    fn distance_to_span(&self, other: &Self) -> TimeDelta {
        unsafe {
            from_owned_interval(meos_call!(meos_sys::distance_tstzspan_tstzspan(
                self.inner(),
                other.inner(),
            )))
        }
    }
}

impl BoundingBox for TsTzSpan {}

impl std::str::FromStr for TsTzSpan {
    type Err = ParseError;
    /// Parses a `TsTzSpan` from a string representation.
    ///
    /// ## Arguments
    /// * `string` - A string slice containing the representation.
    ///
    /// ## Returns
    /// * A `TsTzSpan` instance.
    ///
    /// ## Errors
    /// * Returns `ParseSpanError` if the string cannot be parsed.
    ///
    /// ## Example
    /// ```
    /// # use meos::TsTzSpan;
    /// # use meos::Span;
    /// # use std::str::FromStr;
    /// # use meos::{meos_initialize, meos_initialize_timezone};
    /// use chrono::NaiveDate;
    /// # meos_initialize();
    /// # meos_initialize_timezone("UTC");
    /// let from_ymd_opt = |y, m, d| NaiveDate::from_ymd_opt(y, m, d)
    ///                                 .unwrap().and_hms_opt(0, 0, 0)
    ///                                 .unwrap().and_utc();
    ///
    /// let span: TsTzSpan = "(2019-09-08, 2019-09-10)".parse().expect("Failed to parse span");
    /// assert_eq!(span.lower(), from_ymd_opt(2019, 9, 8));
    /// assert_eq!(span.upper(), from_ymd_opt(2019, 9, 10));
    /// ```
    fn from_str(string: &str) -> Result<Self, Self::Err> {
        crate::read_text(string, |text| unsafe { meos_sys::tstzspan_in(text) })
            .map(Self::from_inner)
    }
}

impl<Tz: TimeZone> From<Range<DateTime<Tz>>> for TsTzSpan {
    fn from(Range { start, end }: Range<DateTime<Tz>>) -> Self {
        let inner = unsafe {
            meos_call!(meos_sys::tstzspan_make(
                to_meos_timestamp(&start),
                to_meos_timestamp(&end),
                true,
                false,
            ))
        };
        Self::from_inner(inner)
    }
}

impl<Tz: TimeZone> From<RangeInclusive<DateTime<Tz>>> for TsTzSpan {
    fn from(range: RangeInclusive<DateTime<Tz>>) -> Self {
        let inner = unsafe {
            meos_call!(meos_sys::tstzspan_make(
                to_meos_timestamp(range.start()),
                to_meos_timestamp(range.end()),
                true,
                true,
            ))
        };
        Self::from_inner(inner)
    }
}

impl std::fmt::Display for TsTzSpan {
    /// Writes the value as MEOS writes it, which `FromStr` reads, its floats with 15 decimal
    /// digits or the precision of the format, as `{:.3}` states.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        crate::utils::write_meos_text(f, |digits, size| unsafe {
            meos_sys::span_out(self.inner(), digits, size)
        })
    }
}

impl Debug for TsTzSpan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut size = 0;
        let out_str = unsafe { meos_call!(meos_sys::span_out(self.inner(), 0, &raw mut size)) };
        let string = unsafe { take_meos_string(out_str, size) }.ok_or(std::fmt::Error)?;
        f.write_str(&string)
    }
}

// Implement BitAnd for dateersection with TsTzSpan
impl BitAnd for TsTzSpan {
    type Output = Option<TsTzSpan>;
    /// Computes the dateersection of two `TsTzSpan` instances.
    ///
    /// # Arguments
    /// * `other` - Another `TsTzSpan` instance.
    ///
    /// ## Returns
    /// * An `Option<TsTzSpan>` containing the dateersection, or `None` if there is no dateersection.
    ///
    /// ## Example
    /// ```
    /// # use meos::meos_initialize;
    /// # meos_initialize();
    /// # use meos::TsTzSpan;
    /// # use meos::Span;
    /// # use std::str::FromStr;
    /// use chrono::naive::NaiveDate;
    ///
    /// let from_ymd_opt = |y, m, d| NaiveDate::from_ymd_opt(y, m, d)
    ///                                 .unwrap().and_hms_opt(0, 0, 0)
    ///                                 .unwrap().and_utc();
    ///
    /// let span1: TsTzSpan = (from_ymd_opt(1, 1, 1)..from_ymd_opt(1, 1, 11)).into();
    /// let span2: TsTzSpan = (from_ymd_opt(1, 1, 9)..from_ymd_opt(2, 1, 11)).into();
    /// let date_intersection = (span1 & span2).unwrap();
    ///
    /// assert_eq!(date_intersection, (from_ymd_opt(1, 1, 9)..from_ymd_opt(1, 1, 11)).into())
    /// ```
    fn bitand(self, other: Self) -> Self::Output {
        // Replace with actual function call or logic
        let result = unsafe { meos_call!(meos_sys::intersection_span_span(self.inner(), other.inner())) };
        if result.is_null() {
            None
        } else {
            Some(TsTzSpan::from_inner(result))
        }
    }
}
