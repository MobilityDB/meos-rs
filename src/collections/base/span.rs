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

use crate::{ParseError, WKBVariant};

use super::{collection::Collection, span_set::SpanSet};

pub trait Span: Collection {
    /// Type used to represent subsets (duration, widths, etc.)
    type SubsetType;
    fn inner(&self) -> *const meos_sys::Span;

    /// Creates a new `Span` from a WKB representation.
    ///
    /// # Arguments
    /// * `hexwkb` - A string slice containing the WKB representation.
    ///
    /// ## Returns
    /// * A new `Span` instance.
    #[deprecated(note = "use `from_binary`")]
    fn from_wkb(wkb: &[u8]) -> Result<Self, ParseError> {
        crate::read_with(|| unsafe { meos_sys::span_from_wkb(wkb.as_ptr(), wkb.len()) })
            .map(Self::from_inner)
    }

    /// Creates a new `Span` from a hexadecimal WKB representation.
    ///
    /// # Arguments
    /// * `hexwkb` - A string slice containing the hexadecimal WKB representation.
    ///
    /// ## Returns
    /// * A new `Span` instance.
    fn from_hexwkb(hexwkb: &str) -> Result<Self, ParseError> {
        crate::read_text(hexwkb, |text| unsafe { meos_sys::span_from_hexwkb(text) })
            .map(Self::from_inner)
    }

    fn from_inner(inner: *mut meos_sys::Span) -> Self;

    #[deprecated(note = "use `as_binary`")]
    fn as_wkb(&self, variant: WKBVariant) -> Vec<u8> {
        unsafe {
            let mut size = 0;
            let wkb = meos_call!(meos_sys::span_as_wkb(self.inner(), variant.into(), &raw mut size));
            crate::utils::take_meos_bytes(wkb, size)
        }
    }

    fn as_hexwkb(&self, variant: WKBVariant) -> String {
        unsafe {
            let mut size: usize = 0;
            let hexwkb_ptr = meos_call!(meos_sys::span_as_hexwkb(self.inner(), variant.into(), &raw mut size));
            crate::utils::take_meos_string(hexwkb_ptr, size).expect("MEOS writes hex WKB as ASCII")
        }
    }

    fn lower(&self) -> Self::Type;
    fn upper(&self) -> Self::Type;

    #[deprecated(note = "use `distance`")]
    fn distance_to_value(&self, value: &Self::Type) -> Self::SubsetType;
    #[deprecated(note = "use `distance`")]
    fn distance_to_span(&self, other: &Self) -> Self::SubsetType;

    /// Checks if the lower bound of the span is inclusive.
    ///
    /// ## Returns
    /// * `true` if the lower bound is inclusive, `false` otherwise.
    ///
    /// ## Example
    /// ```
    /// # use meos::meos_initialize;
    /// # meos_initialize();
    /// # use meos::FloatSpan;
    /// # use meos::Span;
    /// # use std::str::FromStr;
    ///
    /// let span: FloatSpan = FloatSpan::from_str("[23.9, 78.8]").unwrap();
    /// assert!(span.is_lower_inclusive());
    ///
    /// let span: FloatSpan = FloatSpan::from_str("(23.9, 78.8]").unwrap();
    /// assert!(!span.is_lower_inclusive());
    /// ```
    #[deprecated(note = "use `lower_inc`")]
    fn is_lower_inclusive(&self) -> bool {
        unsafe { meos_call!(meos_sys::span_lower_inc(self.inner())) }
    }

    /// Checks if the upper bound of the span is inclusive.
    ///
    /// ## Returns
    /// * `true` if the upper bound is inclusive, `false` otherwise.
    ///
    /// ## Example
    /// ```
    /// # use meos::meos_initialize;
    /// # meos_initialize();
    /// # use meos::FloatSpan;
    /// # use meos::Span;
    /// # use std::str::FromStr;
    ///
    /// let span: FloatSpan = (23.9..=78.8).into();
    /// assert!(span.is_upper_inclusive());
    ///
    /// let span: FloatSpan = (23.9..78.8).into();
    /// assert!(!span.is_upper_inclusive());
    /// ```
    #[deprecated(note = "use `upper_inc`")]
    fn is_upper_inclusive(&self) -> bool {
        unsafe { meos_call!(meos_sys::span_upper_inc(self.inner())) }
    }

    /// Return a new `Span` with the lower and upper bounds shifted by `delta`.
    fn shift(&self, delta: Self::SubsetType) -> Self;

    /// Return a new `Span` with the lower and upper bounds scaled so that the width is `width`.
    fn scale(&self, width: Self::SubsetType) -> Self;

    /// Return a new `Span` with the lower and upper bounds shifted by `delta` and scaled so that the width is `width`.
    fn shift_scale(&self, delta: Option<Self::SubsetType>, width: Option<Self::SubsetType>)
        -> Self;

    fn to_spanset<T: SpanSet<Type = Self::Type>>(&self) -> T {
        unsafe { T::from_inner(meos_call!(meos_sys::span_to_spanset(self.inner()))) }
    }

    fn intersection(&self, other: &Self) -> Option<Self> {
        let result = unsafe { meos_call!(meos_sys::intersection_span_span(self.inner(), other.inner())) };
        if result.is_null() {
            None
        } else {
            Some(Self::from_inner(result))
        }
    }

    fn union<T: SpanSet<Type = Self::Type>>(&self, other: &Self) -> Option<T> {
        let result = unsafe { meos_call!(meos_sys::union_span_span(self.inner(), other.inner())) };
        if result.is_null() {
            None
        } else {
            Some(T::from_inner(result))
        }
    }
}
