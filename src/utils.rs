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

use chrono::{DateTime, NaiveDate, TimeZone, Utc};

// The casts between the time types of chrono and those of MEOS. Each converts through the MEOS
// function stating the conversion, as `GoMEOS`'s functions/casts.go and the casts of every binding
// do (doc/specs/meos-bindings-algebra.md of MobilityDB, section 5): a value MEOS cannot state
// raises its error, which `meos_call!` reports, and a value chrono cannot state is refused here.

/// Casts a duration through `interval_from_parts`, its whole days as days and the rest as
/// microseconds, as `GoMEOS`'s `TimedeltaToInterval` casts a `time.Duration`.
pub(crate) fn create_interval(t: chrono::TimeDelta) -> meos_sys::Interval {
    let days = t.num_days();
    let rest = (t - chrono::TimeDelta::days(days))
        .num_microseconds()
        .expect("the part of a duration below a day is a count of microseconds");
    let days = i32::try_from(days).expect("a MEOS interval holds its days as a 32-bit count");
    let interval = unsafe { meos_call!(meos_sys::interval_from_parts(0, days, rest)) };
    let value = unsafe { interval.read() };
    unsafe { meos_sys::meos_free(interval.cast()) };
    value
}

/// Casts an interval through `interval_to_parts`, as `GoMEOS`'s `IntervalToTimedelta` casts one: an
/// interval with months has no fixed length, which a `chrono::TimeDelta` cannot state.
pub(crate) fn from_interval(interval: meos_sys::Interval) -> chrono::TimeDelta {
    let (mut months, mut days, mut us) = (0i32, 0i32, 0i64);
    unsafe {
        meos_call!(meos_sys::interval_to_parts(
            &raw const interval,
            &raw mut months,
            &raw mut days,
            &raw mut us
        ));
    }
    assert!(
        months == 0,
        "a chrono::TimeDelta cannot state an interval of {months} months"
    );
    chrono::TimeDelta::days(i64::from(days)) + chrono::TimeDelta::microseconds(us)
}

/// Reads an interval MEOS allocated as a `TimeDelta`, then frees it.
pub(crate) fn from_owned_interval(interval: *mut meos_sys::Interval) -> chrono::TimeDelta {
    let delta = from_interval(unsafe { interval.read() });
    unsafe { meos_sys::meos_free(interval.cast()) };
    delta
}

/// Reads a string MEOS allocated by the size it states, its terminator included, then frees
/// it, as `from_owned_interval` reads an interval; `None` when the bytes are not UTF-8.
///
/// # Safety
/// `string` is a string MEOS returned with `size` as its `size_out`, not yet freed.
pub(crate) unsafe fn take_meos_string(string: *mut std::ffi::c_char, size: usize) -> Option<String> {
    let bytes = unsafe { std::slice::from_raw_parts(string.cast::<u8>(), size.saturating_sub(1)) };
    let owned = std::str::from_utf8(bytes).ok().map(str::to_owned);
    unsafe { meos_sys::meos_free(string.cast()) };
    owned
}

/// The decimal digits `Display` writes the floats of a value with, unless the format states a
/// precision, as `{:.3}` does: the default of `PyMEOS`'s `as_text`.
const DISPLAY_DECIMAL_DIGITS: usize = 15;

/// Writes a value as the text MEOS writes it, for its `Display`: `out` is the MEOS output
/// function of its type, called with the number of decimal digits and the size it states.
pub(crate) fn write_meos_text(
    f: &mut std::fmt::Formatter<'_>,
    out: impl FnOnce(i32, *mut usize) -> *mut std::ffi::c_char,
) -> std::fmt::Result {
    let digits = i32::try_from(f.precision().unwrap_or(DISPLAY_DECIMAL_DIGITS))
        .map_err(|_| std::fmt::Error)?;
    let mut size = 0;
    let text = meos_call!(out(digits, &raw mut size));
    let text = unsafe { take_meos_string(text, size) }.ok_or(std::fmt::Error)?;
    f.write_str(&text)
}

/// A value MEOS allocated, freed when dropped: the argument the crate builds for a MEOS
/// call, or a result it reads before letting go of it.
pub(crate) struct Owned<T>(std::ptr::NonNull<T>);

impl<T> Owned<T> {
    /// Takes ownership of `ptr`, which MEOS allocated and nothing else frees.
    ///
    /// Panics on a null pointer: `meos_call!` has already reported the error that makes MEOS
    /// return one.
    pub(crate) fn new(ptr: *mut T) -> Self {
        Self(std::ptr::NonNull::new(ptr).expect("MEOS returned a null pointer"))
    }

    pub(crate) fn as_ptr(&self) -> *mut T {
        self.0.as_ptr()
    }
}

impl<T> Drop for Owned<T> {
    fn drop(&mut self) {
        unsafe { meos_sys::meos_free(self.0.as_ptr().cast()) };
    }
}

/// A value the crate passes to MEOS: a boolean or a number as itself, a value MEOS allocated for
/// the call as its pointer, which its owner frees once the call has returned.
pub(crate) trait MeosArg {
    type Arg;
    fn as_arg(&self) -> Self::Arg;
}

macro_rules! impl_meos_arg_by_value {
    ($($type:ty),*) => {
        $(impl MeosArg for $type {
            type Arg = $type;
            fn as_arg(&self) -> $type {
                *self
            }
        })*
    };
}

impl_meos_arg_by_value!(bool, i32, f64);

impl<T> MeosArg for Owned<T> {
    type Arg = *mut T;
    fn as_arg(&self) -> *mut T {
        self.as_ptr()
    }
}

/// Copies an array of `count` values MEOS allocated, then frees it.
///
/// # Safety
/// `values` is null or holds `count` values MEOS allocated, not yet freed.
pub(crate) unsafe fn take_meos_array<T: Copy>(values: *mut T, count: i32) -> Vec<T> {
    if values.is_null() {
        return Vec::new();
    }
    let owned = unsafe { std::slice::from_raw_parts(values, count as usize) }.to_vec();
    unsafe { meos_sys::meos_free(values.cast()) };
    owned
}

/// Copies bytes MEOS allocated, then frees them, as `take_meos_string` reads a string.
///
/// # Safety
/// `bytes` holds `size` bytes MEOS allocated, not yet freed.
pub(crate) unsafe fn take_meos_bytes(bytes: *mut u8, size: usize) -> Vec<u8> {
    let owned = unsafe { std::slice::from_raw_parts(bytes, size) }.to_vec();
    unsafe { meos_sys::meos_free(bytes.cast()) };
    owned
}

/// Reads a text MEOS allocated as a `String`, then frees it, as `take_meos_string` reads a string.
pub(crate) fn take_text(ctext: *mut meos_sys::text) -> String {
    let ctext = Owned::new(ctext);
    unsafe {
        let cstr = meos_call!(meos_sys::text_to_cstring(ctext.as_ptr()));
        let string = std::ffi::CStr::from_ptr(cstr).to_str().unwrap();
        let result = string.to_owned();

        meos_sys::meos_free(cstr.cast());

        result
    }
}

/// Converts `string` to a text MEOS allocated, which the returned owner frees.
pub(crate) fn to_ctext(string: &str) -> Owned<meos_sys::text> {
    let cstr = std::ffi::CString::new(string).unwrap();
    Owned::new(unsafe { meos_call!(meos_sys::cstring_to_text(cstr.as_ptr())) })
}

/// Casts an instant through `unix_us_to_timestamptz`, as `GoMEOS`'s `DatetimeToTimestamptz` does.
pub(crate) fn to_meos_timestamp<Tz: TimeZone>(dt: &DateTime<Tz>) -> i64 {
    unsafe { meos_call!(meos_sys::unix_us_to_timestamptz(dt.timestamp_micros())) }
}

/// Casts a timestamp with time zone through `timestamptz_to_unix_us`, in UTC, as `GoMEOS`'s
/// `TimestamptzToDatetime` does; MEOS refuses an infinite one, and an instant beyond the range of
/// a `DateTime` is refused here.
pub(crate) fn from_meos_timestamp(timestamp: meos_sys::TimestampTz) -> DateTime<Utc> {
    let us = unsafe { meos_call!(meos_sys::timestamptz_to_unix_us(timestamp)) };
    DateTime::from_timestamp_micros(us)
        .unwrap_or_else(|| panic!("a chrono::DateTime cannot state the instant of {us} microseconds"))
}

/// The first day chrono and MEOS count dates from in their conversions, 1970-01-01.
fn unix_epoch() -> NaiveDate {
    DateTime::UNIX_EPOCH.date_naive()
}

/// Casts a date through `unix_days_to_date`, as `GoMEOS`'s `DateToDateADT` does.
pub(crate) fn to_meos_date(date: NaiveDate) -> meos_sys::DateADT {
    let days = i32::try_from((date - unix_epoch()).num_days())
        .expect("a MEOS date holds its days as a 32-bit count");
    unsafe { meos_call!(meos_sys::unix_days_to_date(days)) }
}

/// Casts a date through `date_to_unix_days`, as `GoMEOS`'s `DateADTToDate` does; MEOS refuses an
/// infinite one.
pub(crate) fn from_meos_date(date: meos_sys::DateADT) -> NaiveDate {
    let days = unsafe { meos_call!(meos_sys::date_to_unix_days(date)) };
    unix_epoch()
        .checked_add_signed(chrono::TimeDelta::days(i64::from(days)))
        .unwrap_or_else(|| panic!("a chrono::NaiveDate cannot state the date of {days} days"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A duration crosses #create_interval as the interval of the same length, its whole days
    /// as days and the rest as microseconds, as `GoMEOS`'s `TimedeltaToInterval`
    /// (functions/casts.go) splits a `time.Duration`: a day is one day and no microseconds, and
    /// #from_interval reads it back as the same duration.
    #[test]
    fn a_day_is_one_day() {
        crate::meos_initialize();
        let interval = create_interval(chrono::TimeDelta::days(1));
        assert_eq!((interval.month, interval.day, interval.time), (0, 1, 0));
        assert_eq!(from_interval(interval), chrono::TimeDelta::days(1));
    }

    /// A span holds the dates and instants between its bounds, each crossing #to_meos_date or
    /// #to_meos_timestamp as the cast of its value, as #a_day_is_one_day reads an interval.
    #[test]
    fn a_span_contains_its_values() {
        crate::meos_initialize();
        let date = |d| NaiveDate::from_ymd_opt(2023, 1, d).unwrap();
        let dates: crate::DateSpan = (date(1)..date(15)).into();
        assert!(dates.contains(&date(5)));
        assert!(!dates.contains(&date(20)));
        let dates: crate::DateSpanSet = "{[2023-01-01, 2023-01-15)}".parse().unwrap();
        assert!(dates.contains(&date(5)));
        let instant = |d| date(d).and_hms_opt(12, 0, 0).unwrap().and_utc();
        let instants: crate::TsTzSpan = (instant(1)..instant(15)).into();
        assert!(instants.contains(&instant(5)));
        assert!(!instants.contains(&instant(20)));
        let instants: crate::TsTzSpanSet =
            "{[2023-01-01 12:00:00+00, 2023-01-15 12:00:00+00)}".parse().unwrap();
        assert!(instants.contains(&instant(5)));
    }

    /// Each `duration` reads the interval MEOS allocates for it through #from_owned_interval, which
    /// frees it, so the CI's valgrind run of this test reports a leak should one read it in place.
    #[test]
    fn a_duration_frees_its_interval() {
        use crate::Temporal;
        crate::meos_initialize();
        let two_days = chrono::TimeDelta::days(2);
        let dates: crate::DateSpan = "[2023-01-01, 2023-01-03)".parse().unwrap();
        assert_eq!(dates.duration(), two_days);
        let dates: crate::DateSpanSet =
            "{[2023-01-01, 2023-01-02), [2023-01-04, 2023-01-05)}".parse().unwrap();
        assert_eq!(dates.duration(false), two_days);
        assert_eq!(dates.duration(true), chrono::TimeDelta::days(4));
        let instants: crate::TsTzSpan =
            "[2023-01-01 00:00:00+00, 2023-01-03 00:00:00+00]".parse().unwrap();
        assert_eq!(instants.duration(), two_days);
        let values: crate::TFloat =
            "[1@2023-01-01 00:00:00+00, 2@2023-01-03 00:00:00+00]".parse().unwrap();
        assert_eq!(values.duration(false), two_days);
    }

    /// A duration below a day crosses #create_interval as its microseconds alone.
    #[test]
    fn an_hour_is_its_microseconds() {
        crate::meos_initialize();
        let interval = create_interval(chrono::TimeDelta::hours(1));
        assert_eq!((interval.month, interval.day, interval.time), (0, 0, 3_600_000_000));
    }
}
