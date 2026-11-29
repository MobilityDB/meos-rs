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
use std::{cmp, fmt::Debug, ptr};

use chrono::{DateTime, TimeDelta, TimeZone, Utc};
#[cfg(feature = "geos")]
use geos::{Geom, Geometry};

use crate::{
    collections::{
        base::{
            Span, {impl_collection, Collection},
        },
        datetime::TsTzSpan,
    },
    errors::ParseError,
    utils::{create_interval, from_meos_timestamp, to_meos_timestamp},
    WKBVariant,
};

use super::r#box::Box as MeosBox;

pub struct STBox {
    _inner: ptr::NonNull<meos_sys::STBox>,
}

impl MeosBox for STBox {
    fn from_wkb(wkb: &[u8]) -> Result<Self, ParseError> {
        crate::read_with(|| unsafe { meos_sys::stbox_from_wkb(wkb.as_ptr(), wkb.len()) })
            .map(Self::from_inner)
    }

    fn from_hexwkb(hexwkb: &str) -> Result<Self, ParseError> {
        crate::read_text(hexwkb, |text| unsafe { meos_sys::stbox_from_hexwkb(text) })
            .map(Self::from_inner)
    }

    fn from_temporal_span(span: TsTzSpan) -> Self {
        unsafe { Self::from_inner(meos_call!(meos_sys::tstzspan_to_stbox(span.inner()))) }
    }

    /// Creates an `STBox` from a `DateTime` value.
    ///
    /// ## Arguments
    /// * `time` - A `DateTime<Tz>` instance representing a timestamp.
    ///
    /// ## Returns
    /// An `STBox` instance.
    ///
    /// ## Example
    /// ```
    /// # use meos::meos_initialize;
    /// # meos_initialize();
    /// # use meos::STBox;
    /// use meos::Box;
    /// use chrono::{Utc, TimeZone};
    /// let datetime = Utc.with_ymd_and_hms(2020, 5, 15, 12, 0, 0).unwrap();
    /// let stbox = STBox::from_time(datetime);
    /// assert_eq!(stbox.tmin().unwrap(), datetime);
    /// ```
    fn from_time<Tz: TimeZone>(time: DateTime<Tz>) -> Self {
        // Convert DateTime<Utc> to the expected timestamp format for MEOS
        let timestamptz = to_meos_timestamp(&time);
        unsafe { Self::from_inner(meos_call!(meos_sys::timestamptz_to_stbox(timestamptz))) }
    }

    fn tstzspan(&self) -> TsTzSpan {
        unsafe { TsTzSpan::from_inner(meos_call!(meos_sys::stbox_to_tstzspan(self.inner()))) }
    }

    fn as_wkb(&self, variant: WKBVariant) -> Vec<u8> {
        unsafe {
            let mut size: usize = 0;
            let ptr = meos_call!(meos_sys::stbox_as_wkb(self.inner(), variant.into(), &raw mut size));
            crate::utils::take_meos_bytes(ptr, size)
        }
    }

    fn as_hexwkb(&self, variant: WKBVariant) -> String {
        unsafe {
            let mut size: usize = 0;
            let hexwkb_ptr = meos_call!(meos_sys::stbox_as_hexwkb(self.inner(), variant.into(), &raw mut size));
            take_meos_string(hexwkb_ptr, size).expect("MEOS writes hex WKB as ASCII")
        }
    }

    // ------------------------- Accessors -------------------------------------

    fn has_x(&self) -> bool {
        unsafe { meos_call!(meos_sys::stbox_hasx(self.inner())) }
    }

    fn has_t(&self) -> bool {
        unsafe { meos_call!(meos_sys::stbox_hast(self.inner())) }
    }

    fn xmin(&self) -> Option<f64> {
        unsafe {
            let mut value = 0.0;
            let ptr: *mut f64 = ptr::addr_of_mut!(value);
            if meos_call!(meos_sys::stbox_xmin(self.inner(), ptr)) {
                Some(value)
            } else {
                None
            }
        }
    }

    fn xmax(&self) -> Option<f64> {
        unsafe {
            let mut value = 0.0;
            let ptr: *mut f64 = ptr::addr_of_mut!(value);
            if meos_call!(meos_sys::stbox_xmax(self.inner(), ptr)) {
                Some(value)
            } else {
                None
            }
        }
    }

    fn tmin(&self) -> Option<DateTime<Utc>> {
        unsafe {
            let mut value: i64 = 0;
            let ptr: *mut i64 = ptr::addr_of_mut!(value);
            if meos_call!(meos_sys::stbox_tmin(self.inner(), ptr)) {
                Some(from_meos_timestamp(value))
            } else {
                None
            }
        }
    }

    fn tmax(&self) -> Option<DateTime<Utc>> {
        unsafe {
            let mut value: i64 = 0;
            let ptr: *mut i64 = ptr::addr_of_mut!(value);
            if meos_call!(meos_sys::stbox_tmax(self.inner(), ptr)) {
                DateTime::from_timestamp_micros(value)
            } else {
                None
            }
        }
    }

    fn is_tmin_inclusive(&self) -> Option<bool> {
        unsafe {
            let mut is_inclusive = false;
            let ptr: *mut bool = ptr::addr_of_mut!(is_inclusive);
            if meos_call!(meos_sys::stbox_tmin_inc(self.inner(), ptr)) {
                Some(is_inclusive)
            } else {
                None
            }
        }
    }

    fn is_tmax_inclusive(&self) -> Option<bool> {
        unsafe {
            let mut is_inclusive = false;
            let ptr: *mut bool = ptr::addr_of_mut!(is_inclusive);
            if meos_call!(meos_sys::stbox_tmax_inc(self.inner(), ptr)) {
                Some(is_inclusive)
            } else {
                None
            }
        }
    }

    // ------------------------- Transformation --------------------------------

    fn expand_time(&self, duration: TimeDelta) -> STBox {
        let interval = create_interval(duration);
        unsafe {
            Self::from_inner(meos_call!(meos_sys::stbox_expand_time(
                self.inner(),
                std::ptr::addr_of!(interval),
            )))
        }
    }

    fn shift_scale_time(&self, delta: Option<TimeDelta>, width: Option<TimeDelta>) -> STBox {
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
                (Some(_), None) => meos_call!(meos_sys::stbox_shift_time(self.inner(), d)),
                (None, Some(_)) => meos_call!(meos_sys::stbox_scale_time(self.inner(), w)),
                _ => meos_call!(meos_sys::stbox_shift_scale_time(self.inner(), d, w)),
            }
        };
        STBox::from_inner(modified)
    }

    fn round(&self, max_decimals: i32) -> STBox {
        let result = unsafe { meos_call!(meos_sys::stbox_round(self.inner(), max_decimals)) };
        STBox::from_inner(result)
    }

    // ------------------------- Set Operations --------------------------------

    fn union(&self, other: &STBox, strict: bool) -> Option<STBox> {
        let result = unsafe { meos_call!(meos_sys::union_stbox_stbox(self.inner(), other.inner(), strict)) };
        if result.is_null() {
            None
        } else {
            Some(STBox::from_inner(result))
        }
    }

    fn intersection(&self, other: &STBox) -> Option<STBox> {
        let result = unsafe { meos_call!(meos_sys::intersection_stbox_stbox(self.inner(), other.inner())) };
        if result.is_null() {
            None
        } else {
            Some(STBox::from_inner(result))
        }
    }

    // ------------------------- Distance Operations --------------------------------

    fn nearest_approach_distance(&self, other: &STBox) -> f64 {
        unsafe { meos_call!(meos_sys::nad_stbox_stbox(self.inner(), other.inner(), true)) }
    }
}

impl STBox {
    pub fn inner(&self) -> *const meos_sys::STBox {
        self._inner.as_ptr()
    }

    /// # Panics
    /// Panics if the inner pointer is null.
    pub fn from_inner(inner: *mut meos_sys::STBox) -> Self {
        Self {
            _inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        }
    }

    /// # Panics
    /// Panics if the geometry cannot be converted to WKB.
    #[cfg(feature = "geos")]
    pub fn from_geos(value: &Geometry) -> Self {
        let v: Vec<u8> = value.to_wkb().unwrap();
        Self::from_wkb(&v).expect("MEOS reads the WKB GEOS writes")
    }

    // pub fn from_tpoint(temporal: TPoint) -> Self {
    //     unsafe {
    //         let inner = meos_sys::tpoint_stbox(temporal.inner());
    //         Self::from_inner(inner)
    //     }
    // }

    #[cfg(feature = "geos")]
    pub fn geos_geometry(&self) -> Option<Geometry> {
        // meos_sys::geo_as_ewkb(meos_sys::stbox_geo(box_))
        Geometry::new_from_wkb(&self.as_wkb(WKBVariant::none())).ok()
    }

    // ------------------------- Transformation --------------------------------

    pub fn expand_space(&self, value: f64) -> STBox {
        unsafe { Self::from_inner(meos_call!(meos_sys::stbox_expand_space(self.inner(), value))) }
    }

    // ------------------------- Positional operators --------------------------

    pub fn is_left(&self, other: &STBox) -> bool { unsafe { meos_call!(meos_sys::left_stbox_stbox(self.inner(), other.inner())) } }
    pub fn is_over_or_left(&self, other: &STBox) -> bool { unsafe { meos_call!(meos_sys::overleft_stbox_stbox(self.inner(), other.inner())) } }
    pub fn is_right(&self, other: &STBox) -> bool { unsafe { meos_call!(meos_sys::right_stbox_stbox(self.inner(), other.inner())) } }
    pub fn is_over_or_right(&self, other: &STBox) -> bool { unsafe { meos_call!(meos_sys::overright_stbox_stbox(self.inner(), other.inner())) } }
    pub fn is_below(&self, other: &STBox) -> bool { unsafe { meos_call!(meos_sys::below_stbox_stbox(self.inner(), other.inner())) } }
    pub fn is_over_or_below(&self, other: &STBox) -> bool { unsafe { meos_call!(meos_sys::overbelow_stbox_stbox(self.inner(), other.inner())) } }
    pub fn is_above(&self, other: &STBox) -> bool { unsafe { meos_call!(meos_sys::above_stbox_stbox(self.inner(), other.inner())) } }
    pub fn is_over_or_above(&self, other: &STBox) -> bool { unsafe { meos_call!(meos_sys::overabove_stbox_stbox(self.inner(), other.inner())) } }
    pub fn is_front(&self, other: &STBox) -> bool { unsafe { meos_call!(meos_sys::front_stbox_stbox(self.inner(), other.inner())) } }
    pub fn is_over_or_front(&self, other: &STBox) -> bool { unsafe { meos_call!(meos_sys::overfront_stbox_stbox(self.inner(), other.inner())) } }
    pub fn is_back(&self, other: &STBox) -> bool { unsafe { meos_call!(meos_sys::back_stbox_stbox(self.inner(), other.inner())) } }
    pub fn is_over_or_back(&self, other: &STBox) -> bool { unsafe { meos_call!(meos_sys::overback_stbox_stbox(self.inner(), other.inner())) } }
    pub fn is_adjacent(&self, other: &STBox) -> bool { unsafe { meos_call!(meos_sys::adjacent_stbox_stbox(self.inner(), other.inner())) } }
    pub fn overlaps(&self, other: &STBox) -> bool { unsafe { meos_call!(meos_sys::overlaps_stbox_stbox(self.inner(), other.inner())) } }
    pub fn is_same(&self, other: &STBox) -> bool { unsafe { meos_call!(meos_sys::same_stbox_stbox(self.inner(), other.inner())) } }
    pub fn is_contained_in(&self, other: &STBox) -> bool { unsafe { meos_call!(meos_sys::contained_stbox_stbox(self.inner(), other.inner())) } }
}

impl Collection for STBox {
    impl_collection!(stbox, STBox);

    fn contains(&self, content: &Self::Type) -> bool {
        unsafe { meos_call!(meos_sys::contains_stbox_stbox(self.inner(), content.inner())) }
    }
}

impl cmp::PartialEq for STBox {
    /// Checks if two `STBox` instances are equal.
    ///
    /// # Arguments
    /// * `other` - Another `STBox` instance.
    ///
    /// ## Returns
    /// * `true` if the spans are equal, `false` otherwise.
    ///
    /// ## Example
    /// ```
    /// # use meos::STBox;
    /// # use meos::meos_initialize;
    /// use std::str::FromStr;
    /// # meos_initialize();
    /// let span1: STBox = STBox::from_str("STBOX ZT(((1.0,2.0,3.0),(4.0,5.0,6.0)),[2001-01-01, 2001-01-02])").unwrap();
    /// let span2: STBox = STBox::from_str("STBOX ZT(((1.0,2.0,3.0),(4.0,5.0,6.0)),[2001-01-01, 2001-01-02])").unwrap();
    /// assert_eq!(span1, span2);
    /// ```
    fn eq(&self, other: &Self) -> bool {
        unsafe { meos_call!(meos_sys::stbox_eq(self.inner(), other.inner())) }
    }
}

impl cmp::Eq for STBox {}

impl std::fmt::Display for STBox {
    /// Writes the value as MEOS writes it, which `FromStr` reads, its floats with 15 decimal
    /// digits or the precision of the format, as `{:.3}` states.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        crate::utils::write_meos_text(f, |digits, size| unsafe {
            meos_sys::stbox_out(self.inner(), digits, size)
        })
    }
}

impl Debug for STBox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut size = 0;
        let out_str = unsafe { meos_call!(meos_sys::stbox_out(self.inner(), 3, &raw mut size)) };
        let string = unsafe { take_meos_string(out_str, size) }.ok_or(std::fmt::Error)?;
        f.write_str(&string)
    }
}

impl Clone for STBox {
    fn clone(&self) -> Self {
        unsafe { Self::from_inner(meos_call!(meos_sys::stbox_copy(self.inner()))) }
    }
}

// SAFETY: as for a temporal value (`impl_simple_traits_for_temporal!`): one block MEOS
// allocated, with no reference to the thread that made it.
unsafe impl Send for STBox {}

impl Drop for STBox {
    fn drop(&mut self) {
        unsafe { libc::free(self._inner.as_ptr().cast()) };
    }
}

impl std::str::FromStr for STBox {
    type Err = ParseError;
    /// Parses a `STBox` from a string representation.
    ///
    /// ## Arguments
    /// * `string` - A string slice containing the representation.
    ///
    /// ## Returns
    /// * A `STBox` instance.
    ///
    /// ## Errors
    /// * Returns `ParseSpanError` if the string cannot be parsed.
    ///
    /// ## Example
    /// ```
    /// # use meos::STBox;
    /// # use meos::Span;
    /// # use meos::TsTzSpan;
    /// use meos::Box;
    /// use std::str::FromStr;
    /// # use meos::meos_initialize;
    /// # meos_initialize();
    ///
    /// let stbox: STBox = "STBOX ZT(((1.0,2.0,3.0),(4.0,5.0,6.0)),[2001-01-01, 2001-01-02])".parse().expect("Failed to parse span");
    /// let temporal_span: TsTzSpan = stbox.tstzspan();
    /// assert_eq!(temporal_span, TsTzSpan::from_str("[2001-01-01, 2001-01-02]").unwrap());
    /// ```
    fn from_str(string: &str) -> Result<Self, Self::Err> {
        crate::read_text(string, |text| unsafe { meos_sys::stbox_in(text) }).map(Self::from_inner)
    }

    // ------------------------- Position Operations ---------------------------
}

impl From<&STBox> for TsTzSpan {
    fn from(stbox: &STBox) -> Self {
        unsafe { TsTzSpan::from_inner(meos_call!(meos_sys::stbox_to_tstzspan(stbox.inner()))) }
    }
}
