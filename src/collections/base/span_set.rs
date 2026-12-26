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

use std::ptr;

use crate::{ParseError, WKBVariant};

use super::{collection::Collection, span::Span};

pub trait SpanSet: Collection + FromIterator<Self::SpanType> {
    type SpanType: Span;
    /// Type used to represent subsets (duration, widths, etc.)
    type SubsetType;
    fn inner(&self) -> *const meos_sys::SpanSet;

    /// Creates a new `Span` from a WKB representation.
    ///
    /// ## Arguments
    /// * `hexwkb` - A string slice containing the WKB representation.
    ///
    /// ## Returns
    /// * A new `Span` instance.
    #[deprecated(note = "use `from_binary`")]
    fn from_wkb(wkb: &[u8]) -> Result<Self, ParseError> {
        crate::read_with(|| unsafe { meos_sys::spanset_from_wkb(wkb.as_ptr(), wkb.len()) })
            .map(Self::from_inner)
    }

    /// Creates a new `Span` from a hexadecimal WKB representation.
    ///
    /// ## Arguments
    /// * `hexwkb` - A string slice containing the hexadecimal WKB representation.
    ///
    /// ## Returns
    /// * A new `Span` instance.
    fn from_hexwkb(hexwkb: &str) -> Result<Self, ParseError> {
        crate::read_text(hexwkb, |text| unsafe {
            meos_sys::spanset_from_hexwkb(text)
        })
        .map(Self::from_inner)
    }

    fn copy(&self) -> Self {
        let inner = unsafe { meos_call!(meos_sys::spanset_copy(self.inner())) };
        Self::from_inner(inner)
    }

    fn from_inner(inner: *mut meos_sys::SpanSet) -> Self;

    #[deprecated(note = "use `as_binary`")]
    fn as_wkb(&self, variant: WKBVariant) -> Vec<u8> {
        unsafe {
            let mut size = 0;
            let wkb =
                meos_call!(meos_sys::spanset_as_wkb(self.inner(), variant.into(), ptr::addr_of_mut!(size)));
            crate::utils::take_meos_bytes(wkb, size)
        }
    }

    fn as_hexwkb(&self, variant: WKBVariant) -> String {
        unsafe {
            let mut size = 0;
            let wkb =
                meos_call!(meos_sys::spanset_as_hexwkb(self.inner(), variant.into(), ptr::addr_of_mut!(size)));
            crate::utils::take_meos_string(wkb, size).expect("MEOS writes hex WKB as ASCII")
        }
    }

    fn num_spans(&self) -> i32 {
        unsafe { meos_call!(meos_sys::spanset_num_spans(self.inner())) }
    }

    fn start_span(&self) -> Self::SpanType {
        let span = unsafe { meos_call!(meos_sys::spanset_start_span(self.inner())) };
        Span::from_inner(span)
    }

    fn end_span(&self) -> Self::SpanType {
        let span = unsafe { meos_call!(meos_sys::spanset_end_span(self.inner())) };
        Span::from_inner(span)
    }

    fn span_n(&self, n: i32) -> Self::SpanType {
        let span = unsafe { meos_call!(meos_sys::spanset_span_n(self.inner(), n)) };
        Span::from_inner(span)
    }

    fn spans(&self) -> Vec<Self::SpanType> {
        let mut count = 0;
        let spans = unsafe { meos_call!(meos_sys::spanset_spanarr(self.inner(), &raw mut count)) };
        if spans.is_null() {
            return Vec::new();
        }
        // The values built below free the spans; `array` frees the array that holds them.
        let array = crate::utils::Owned::new(spans);
        let size = count as usize;
        unsafe {
            std::slice::from_raw_parts(array.as_ptr(), size)
                .iter()
                .map(|&span| Span::from_inner(span))
                .collect()
        }
    }

    /// Returns the width of `self`, the sum of the widths of its spans, or with `ignore_gaps` the
    /// width of its bounding span: a duration for the time span sets.
    fn width(&self, ignore_gaps: bool) -> Self::SubsetType;

    /// Return a new `SpanSet` with the lower and upper bounds shifted by `delta`.
    fn shift(&self, delta: Self::SubsetType) -> Self;

    /// Return a new `SpanSet` with the lower and upper bounds scaled so that the width is `width`.
    fn scale(&self, width: Self::SubsetType) -> Self;

    /// Return a new `SpanSet` with the lower and upper bounds shifted by `delta` and scaled so that the width is `width`.
    fn shift_scale(&self, delta: Option<Self::SubsetType>, width: Option<Self::SubsetType>)
        -> Self;

    fn intersection(&self, other: &Self) -> Option<Self> {
        let result = unsafe { meos_call!(meos_sys::intersection_spanset_spanset(self.inner(), other.inner())) };
        if result.is_null() {
            None
        } else {
            Some(Self::from_inner(result))
        }
    }

    fn union(&self, other: &Self) -> Option<Self> {
        let result = unsafe { meos_call!(meos_sys::union_spanset_spanset(self.inner(), other.inner())) };
        if result.is_null() {
            None
        } else {
            Some(Self::from_inner(result))
        }
    }

    fn hash(&self) -> u32 {
        unsafe { meos_call!(meos_sys::spanset_hash(self.inner())) }
    }

    #[deprecated(note = "use `distance`")]
    fn distance_to_value(&self, value: &Self::Type) -> Self::SubsetType;

    #[deprecated(note = "use `distance`")]
    fn distance_to_span_set(&self, other: &Self) -> Self::SubsetType;

    #[deprecated(note = "use `distance`")]
    fn distance_to_span(&self, span: &Self::SpanType) -> Self::SubsetType;
}

macro_rules! impl_iterator {
    ($type:ty) => {
        impl IntoIterator for $type {
            type Item = <$type as SpanSet>::SpanType;

            type IntoIter = std::vec::IntoIter<Self::Item>;

            fn into_iter(self) -> Self::IntoIter {
                self.spans().into_iter()
            }
        }

        impl FromIterator<<$type as SpanSet>::SpanType> for $type {
            fn from_iter<T: IntoIterator<Item = <$type as SpanSet>::SpanType>>(iter: T) -> Self {
                iter.into_iter().collect()
            }
        }

        impl<'a> FromIterator<&'a <$type as SpanSet>::SpanType> for $type {
            fn from_iter<T: IntoIterator<Item = &'a <$type as SpanSet>::SpanType>>(
                iter: T,
            ) -> Self {
                let mut iter = iter.into_iter();
                let first = iter.next().unwrap();
                iter.fold(first.to_spanset(), |acc, item| {
                    (acc | item.to_spanset()).unwrap()
                })
            }
        }
    };
}

pub(crate) use impl_iterator;
