#![crate_name = "meos"]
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

#![crate_type = "lib"]
#![cfg_attr(doc, doc = include_str!("../README.md"))]
#![doc(html_logo_url = "https://libmeos.org/brand.svg")]
#![allow(refining_impl_trait)]
#![allow(clippy::non_canonical_partial_ord_impl)]
#![warn(clippy::pedantic)]
#![allow(clippy::missing_panics_doc)]
#![allow(clippy::missing_errors_doc)]
#![allow(clippy::doc_lazy_continuation)]
#![allow(clippy::return_self_not_must_use)]
#![allow(clippy::used_underscore_binding)]
#![allow(clippy::cast_possible_wrap)]
#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::must_use_candidate)]
#![allow(clippy::cast_sign_loss)]

use crate::utils::take_meos_string;
use std::{
    ffi::{CStr, CString},
    fmt::Debug,
    sync::Once,
};

use bitmask_enum::bitmask;
use boxes::Box as MeosBox;
pub use meos_sys as sys;

thread_local! {
    /// The code and message of the last MEOS error raised on this thread and not yet
    /// reported, which `#error_handler` records and `#check_meos_error` reports.
    static MEOS_ERROR: std::cell::RefCell<Option<(i32, String)>> = const { std::cell::RefCell::new(None) };
}

/// Take the code and message of the MEOS error the call just made raised, if any.
fn take_meos_error() -> Option<(i32, String)> {
    MEOS_ERROR.with(|e| e.borrow_mut().take())
}

/// Panic with the error of the MEOS call just made, if it raised one: the type the
/// catalog names for its code (`meos_sys::errors::MeosTextInputException`), holding
/// the `MeosException` that carries the code and the message, which a caller reads
/// with `std::panic::catch_unwind` and `downcast_ref`. The panic is raised here, in
/// Rust, after the C call has returned, so it unwinds as any Rust panic does; raised
/// inside the C `#error_handler` it would abort the process.
pub(crate) fn check_meos_error() {
    if let Some((code, message)) = take_meos_error() {
        meos_sys::errors::raise(code, message);
    }
}

/// Make a MEOS call that reads the caller's input, a WKB or a text through `read_text`. The
/// error MEOS raises for an input it can't read is the caller's to handle, so it returns as a
/// `ParseError` with the MEOS message, where `meos_call!` panics.
pub(crate) fn read_with<T>(read: impl FnOnce() -> T) -> Result<T, ParseError> {
    meos_initialize();
    let value = read();
    match take_meos_error() {
        Some((_, message)) => Err(ParseError::new(message)),
        None => Ok(value),
    }
}

/// Read a text, an MF-JSON or a hex-encoded WKB with `read`, the MEOS function that reads it,
/// as `read_with` does; a text holding a NUL byte, which a C string can't, is a `ParseError` too.
pub(crate) fn read_text<T>(
    text: &str,
    read: impl FnOnce(*const std::ffi::c_char) -> T,
) -> Result<T, ParseError> {
    let text = CString::new(text).map_err(|error| ParseError::new(error.to_string()))?;
    read_with(|| read(text.as_ptr()))
}

/// Call a MEOS function, once MEOS is initialized (`#meos_initialize`), and report the error
/// it raised (`#check_meos_error`), the way every call of the crate into `meos_sys` is made. A
/// crate-internal macro as `#impl_collection` of `collections/base/collection.rs` is, defined
/// before the modules that use it.
macro_rules! meos_call {
    ($call:expr) => {{
        $crate::meos_initialize();
        let result = $call;
        $crate::check_meos_error();
        result
    }};
}

#[macro_use]
mod call;

mod boxes;
pub use boxes::{Box, STBox, TBox};

mod cells;
pub use cells::{H3Index, Quadbin, S2Cell};

mod collections;
pub use collections::base::{Collection, Span, SpanSet};
pub use collections::datetime::{DateSpan, DateSpanSet, TsTzSpan, TsTzSpanSet};
pub use collections::number::*;

mod errors;
pub use errors::ParseError;

mod srs;
pub use srs::{srid_srs, srs_srid};

mod generated;
pub use generated::{
    ops, BigIntSet, BigIntSpan, BigIntSpanSet, DateSet, FloatSet, IntSet, JsonbSet, TPCBox, TextSet,
    TsTzSet,
};

mod temporal;
pub use temporal::*;

pub(crate) mod utils;

static START: Once = Once::new();

#[allow(dead_code)]
extern "C" fn finalize() {
    unsafe {
        meos_call!(meos_sys::meos_finalize());
    }
}

pub trait BoundingBox: Collection {}

impl<T> BoundingBox for T where T: MeosBox {}

/// The MEOS error handler: it records the code and message of an error for
/// `check_meos_error` and returns, so the MEOS function returns its sentinel to the
/// call `meos_call!` made. A message of a lower level accompanies an answer and is not
/// an error.
unsafe extern "C" fn error_handler(
    error_level: std::os::raw::c_int,
    error_code: std::os::raw::c_int,
    message: *const std::os::raw::c_char,
) {
    if error_level < meos_sys::MEOS_ERROR as std::os::raw::c_int {
        return;
    }
    let text = if message.is_null() {
        String::from("MEOS error")
    } else {
        CStr::from_ptr(message).to_string_lossy().into_owned()
    };
    MEOS_ERROR.with(|e| *e.borrow_mut() = Some((error_code, text)));
}

/// Initializes MEOS: its error handler and, with the `bundled` feature, the spatial reference
/// systems of the build. The crate calls it before its first call into MEOS, so a program
/// doesn't have to; a later call does nothing.
///
/// Without the error handler, MEOS ends the process on its first error.
///
/// ## Example
/// ```
/// # use meos::meos_initialize;
///
/// meos_initialize();
/// ```
pub fn meos_initialize() {
    // The calls don't go through `meos_call!`, which calls this function first.
    START.call_once(|| unsafe {
        #[cfg(feature = "bundled")]
        {
            let path = CString::new(env!("MEOS_SPATIAL_REF_SYS_CSV")).unwrap();
            meos_sys::meos_set_spatial_ref_sys_csv(path.as_ptr());
        }
        meos_sys::meos_initialize();
        meos_sys::meos_initialize_error_handler(Some(error_handler));
    });
}

pub fn meos_initialize_timezone(tz: &str) {
    unsafe {
        #[allow(clippy::missing_panics_doc)]
        let ptr = CString::new(tz).expect("Wrong timezone format");

        meos_call!(meos_sys::meos_initialize_timezone(ptr.as_ptr()));
    }
}

fn factory<T: MeosEnum>(temporal: *mut meos_sys::Temporal) -> T {
    let temporal_type: TemporalSubtype = unsafe { u32::from(temporal.read().subtype).into() };
    match temporal_type {
        TemporalSubtype::Instant => T::from_instant(temporal.cast()),
        TemporalSubtype::Sequence => T::from_sequence(temporal.cast()),
        TemporalSubtype::SequenceSet => T::from_sequence_set(temporal.cast()),
        TemporalSubtype::Any => unreachable!(),
    }
}

/// Wraps a temporal MEOS returned as a `T`, or `None` for the null MEOS returns when the result
/// is empty.
fn factory_or_none<T: Temporal>(temporal: *mut meos_sys::Temporal) -> Option<T> {
    if temporal.is_null() {
        None
    } else {
        Some(T::from_inner_as_temporal(temporal))
    }
}

#[bitmask(u8)]
pub enum WKBVariant {
    /// Little endian encoding
    NDR = meos_sys::WKB_NDR as u8,
    /// Big endian encoding
    XDR = meos_sys::WKB_XDR as u8,
    /// Extended variant
    Extended = meos_sys::WKB_EXTENDED as u8,
}

#[derive(Debug, PartialEq)]
pub enum TemporalSubtype {
    Any = meos_sys::ANYTEMPSUBTYPE as isize,
    Instant = meos_sys::TINSTANT as isize,
    Sequence = meos_sys::TSEQUENCE as isize,
    SequenceSet = meos_sys::TSEQUENCESET as isize,
}

impl From<u32> for TemporalSubtype {
    fn from(value: u32) -> Self {
        match value {
            meos_sys::TINSTANT => TemporalSubtype::Instant,
            meos_sys::TSEQUENCE => TemporalSubtype::Sequence,
            meos_sys::TSEQUENCESET => TemporalSubtype::SequenceSet,
            _ => TemporalSubtype::Any, // default case, as it's often the case for "unknown" or "any"
        }
    }
}

pub trait MeosEnum: Debug + Sized + Temporal {
    fn from_instant(inner: *mut meos_sys::TInstant) -> Self;
    fn from_sequence(inner: *mut meos_sys::TSequence) -> Self;
    fn from_sequence_set(inner: *mut meos_sys::TSequenceSet) -> Self;

    /// Creates a temporal object from an MF-JSON string.
    ///
    /// ## Arguments
    /// * `mfjson` - The MF-JSON string.
    ///
    /// ## Returns
    /// A temporal object, or the `ParseError` of an MF-JSON MEOS can't read.
    fn from_mfjson(mfjson: &str) -> Result<Self, ParseError>;

    /// Creates a temporal object from Well-Known Binary (WKB) bytes.
    ///
    /// ## Arguments
    /// * `wkb` - The WKB bytes.
    ///
    /// ## Returns
    /// A temporal object, or the `ParseError` of a WKB MEOS can't read.
    #[deprecated(note = "use `from_binary`")]
    fn from_wkb(wkb: &[u8]) -> Result<Self, ParseError> {
        read_with(|| unsafe { meos_sys::temporal_from_wkb(wkb.as_ptr(), wkb.len()) })
            .map(factory::<Self>)
    }

    /// Creates a temporal object from a hex-encoded WKB string, as `as_hexwkb` writes it.
    ///
    /// ## Arguments
    /// * `hexwkb` - The hex-encoded WKB string.
    ///
    /// ## Returns
    /// A temporal object, or the `ParseError` of a hex WKB MEOS can't read.
    fn from_hexwkb(hexwkb: &str) -> Result<Self, ParseError> {
        read_text(hexwkb, |text| unsafe {
            meos_sys::temporal_from_hexwkb(text)
        })
        .map(factory::<Self>)
    }

    /// Creates a temporal object by merging multiple temporal objects.
    ///
    /// ## Arguments
    /// * `temporals` - The temporal objects to merge.
    ///
    /// ## Returns
    /// A merged temporal object.
    fn from_merge(temporals: &[Self]) -> Self {
        let mut t_list: Vec<*mut meos_sys::Temporal> = temporals
            .iter()
            .map(|t| Self::inner(t).cast_mut())
            .collect();
        factory::<Self>(unsafe {
            meos_call!(meos_sys::temporal_merge_array(t_list.as_mut_ptr(), temporals.len() as i32))
        })
    }

    /// Returns the temporal object as an MF-JSON string.
    ///
    /// ## Arguments
    /// * `with_bbox` - Whether to include the bounding box in the output.
    /// * `flags` - The flags to use for the output.
    /// * `precision` - The precision to use for the output.
    /// * `srs` - The spatial reference system (SRS) to use for the output.
    ///
    /// ## Returns
    /// The temporal object as an MF-JSON string.
    fn as_mfjson(
        &self,
        with_bbox: bool,
        variant: JSONCVariant,
        precision: i32,
        srs: &str,
    ) -> String {
        let srs = CString::new(srs).unwrap();
        let mut size = 0;
        let out_str = unsafe {
            meos_call!(meos_sys::temporal_as_mfjson(
                self.inner(),
                i32::from(with_bbox),
                variant as i32,
                precision,
                srs.as_ptr(),
                &raw mut size,
            ))
        };
        unsafe { take_meos_string(out_str, size) }.unwrap()
    }

    /// Returns the temporal object as Well-Known Binary (WKB) bytes.
    ///
    /// ## Returns
    /// The temporal object as WKB bytes.
    #[deprecated(note = "use `as_binary`")]
    fn as_wkb(&self, variant: WKBVariant) -> Vec<u8> {
        unsafe {
            let mut size: usize = 0;
            let ptr = meos_call!(meos_sys::temporal_as_wkb(self.inner(), variant.into(), &raw mut size));
            utils::take_meos_bytes(ptr, size)
        }
    }

    /// Returns the temporal object as a hex-encoded WKB string.
    ///
    /// ## Returns
    /// The temporal object as a hex-encoded WKB string.
    fn as_hexwkb(&self, variant: WKBVariant) -> String {
        unsafe {
            let mut size: usize = 0;
            let hexwkb_ptr =
                meos_call!(meos_sys::temporal_as_hexwkb(self.inner(), variant.into(), &raw mut size));
            utils::take_meos_string(hexwkb_ptr, size).expect("MEOS writes hex WKB as ASCII")
        }
    }
}

macro_rules! impl_from_str {
    ($type:ty) => {
        paste::paste! {
        impl FromStr for $type {
            type Err = ParseError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                $crate::read_text(s, |text| unsafe { meos_sys::[<$type:lower _in>](text) }).map(factory::<Self>)
            }
        }}
    };
}

pub(crate) use impl_from_str;

#[cfg(test)]
#[serial_test::serial]
mod error_tests {
    use std::str::FromStr;

    use crate::{meos_initialize, FloatSpan, TBox, TFloat};

    /// A MEOS error reaches the caller as a Rust panic it can catch, carrying the type
    /// the catalog names for its code, which holds the MEOS code and message, and
    /// leaves no error behind for the next call (`#check_meos_error`).
    #[test]
    fn a_meos_error_is_a_catchable_panic() {
        use meos_sys::errors::{MeosException, MeosInvalidArgValueException};
        use std::error::Error;
        meos_initialize();
        let span: FloatSpan = "[1, 2]".parse().unwrap();
        let caught = std::panic::catch_unwind(|| span.scale(-1.0));
        let payload = caught.expect_err("a negative width raises a MEOS error");
        let error = payload
            .downcast_ref::<MeosInvalidArgValueException>()
            .expect("a negative width raises the invalid argument value error");
        assert!(!error.0.message.is_empty(), "the panic carries the MEOS message");
        assert_eq!(error.0.code, meos_sys::MEOS_ERR_INVALID_ARG_VALUE as i32);
        assert!(error.source().and_then(|s| s.downcast_ref::<MeosException>()).is_some());
        assert!(TBox::from_str("TBOXINT X([1, 2))").is_ok());
    }

    /// A text MEOS can't read is an `Err` with the MEOS message, not a panic, and leaves no
    /// error behind for the next call.
    #[test]
    fn a_text_meos_cannot_read_is_an_err_with_its_message() {
        meos_initialize();
        let error = TFloat::from_str("garbage").expect_err("MEOS can't read the text");
        assert_eq!(
            error.to_string(),
            "Missing delimeter character '@': garbage"
        );
        assert!(TBox::from_str("not a box").is_err());
        assert!(TFloat::from_str("1@2001-01-01\0").is_err());
        assert!(TBox::from_str("TBOXINT X([1, 2))").is_ok());
    }
}

#[cfg(test)]
#[serial_test::serial]
mod width_tests {
    use chrono::TimeDelta;

    use crate::{meos_initialize, meos_initialize_timezone, DateSpanSet, SpanSet, TsTzSpanSet};

    #[test]
    fn the_width_of_a_time_span_set_is_a_duration() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let spans: TsTzSpanSet = "{[2001-01-01, 2001-01-02], [2001-01-03, 2001-01-04]}"
            .parse()
            .unwrap();
        assert_eq!(spans.width(false), TimeDelta::days(2));
        assert_eq!(spans.width(true), TimeDelta::days(3));
        let dates: DateSpanSet = "{[2001-01-01, 2001-01-02], [2001-01-05, 2001-01-06]}"
            .parse()
            .unwrap();
        // A span of dates holds its last day: [2001-01-01, 2001-01-02] lasts 2 days.
        assert_eq!(dates.width(false), TimeDelta::days(4));
        assert_eq!(dates.width(true), TimeDelta::days(6));
    }
}

#[cfg(test)]
#[serial_test::serial]
mod display_tests {
    use crate::{meos_initialize_timezone, FloatSpan, TFloat, TGeomPoint};

    #[test]
    fn a_value_displays_as_the_text_it_reads_from() {
        meos_initialize_timezone("UTC");
        let tfloat: TFloat = "[1.123456789@2001-01-01, 3@2001-01-03]".parse().unwrap();
        assert_eq!(
            tfloat.to_string(),
            "[1.123456789@2001-01-01 00:00:00+00, 3@2001-01-03 00:00:00+00]"
        );
        assert_eq!(tfloat.to_string().parse::<TFloat>().unwrap(), tfloat);
        let span: FloatSpan = "[1.123456789, 2]".parse().unwrap();
        assert_eq!(span.to_string(), "[1.123456789, 2]");
        let tpoint: TGeomPoint = "SRID=4326;[Point(1 1)@2001-01-01, Point(2 2)@2001-01-02]"
            .parse()
            .unwrap();
        assert_eq!(tpoint.to_string().parse::<TGeomPoint>().unwrap(), tpoint);
    }

    #[test]
    fn the_precision_of_the_format_rounds_the_floats() {
        meos_initialize_timezone("UTC");
        let tfloat: TFloat = "[1.123456789@2001-01-01, 3@2001-01-03]".parse().unwrap();
        assert_eq!(
            format!("{tfloat:.2}"),
            "[1.12@2001-01-01 00:00:00+00, 3@2001-01-03 00:00:00+00]"
        );
    }
}

#[cfg(test)]
#[serial_test::serial]
mod wkb_tests {
    use crate::{
        meos_initialize, meos_initialize_timezone, Box as _, FloatSpan, FloatSpanSet, MeosEnum,
        STBox, TBox, TFloat, WKBVariant,
    };

    #[test]
    fn a_value_reads_back_from_its_wkb() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let span: FloatSpan = "[1, 2]".parse().unwrap();
        assert_eq!(
            FloatSpan::from_binary(&span.as_binary(WKBVariant::NDR)).unwrap(),
            span
        );
        assert_eq!(
            FloatSpan::from_hexwkb(&span.as_hexwkb(WKBVariant::NDR)).unwrap(),
            span
        );
        let spans: FloatSpanSet = "{[1, 2], [3, 4]}".parse().unwrap();
        assert_eq!(spans.spans().len(), 2);
        assert_eq!(
            FloatSpanSet::from_binary(&spans.as_binary(WKBVariant::NDR)).unwrap(),
            spans
        );
        assert_eq!(
            FloatSpanSet::from_hexwkb(&spans.as_hexwkb(WKBVariant::NDR)).unwrap(),
            spans
        );
        let tbox: TBox = "TBOXFLOAT XT([1, 2],[2001-01-01, 2001-01-02])"
            .parse()
            .unwrap();
        assert_eq!(TBox::from_wkb(&tbox.as_wkb(WKBVariant::NDR)).unwrap(), tbox);
        assert_eq!(
            TBox::from_hexwkb(&tbox.as_hexwkb(WKBVariant::NDR)).unwrap(),
            tbox
        );
        let stbox: STBox = "STBOX XT(((1,1),(2,2)),[2001-01-01, 2001-01-02])"
            .parse()
            .unwrap();
        assert_eq!(
            STBox::from_wkb(&stbox.as_wkb(WKBVariant::NDR)).unwrap(),
            stbox
        );
        assert_eq!(
            STBox::from_hexwkb(&stbox.as_hexwkb(WKBVariant::NDR)).unwrap(),
            stbox
        );
        let tfloat: TFloat = "[1@2001-01-01, 2@2001-01-02]".parse().unwrap();
        assert_eq!(
            TFloat::from_binary(&tfloat.as_binary(WKBVariant::NDR)).unwrap(),
            tfloat
        );
        assert_eq!(
            TFloat::from_hexwkb(&tfloat.as_hexwkb(WKBVariant::NDR)).unwrap(),
            tfloat
        );
    }
}
