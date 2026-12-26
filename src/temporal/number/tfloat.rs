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
    hash::Hash,
    ptr,
    str::FromStr,
};

use chrono::{DateTime, TimeZone};

use super::tnumber::{impl_meos_enum, impl_temporal_for_tnumber, TNumber};
use crate::{
    boxes::TBox,
    collections::{
        base::{impl_collection, Collection},
        datetime::{TsTzSpan, TsTzSpanSet},
        number::FloatSpanSet,
    },
    errors::ParseError,
    factory, factory_or_none, impl_from_str,
    temporal::{
        interpolation::TInterpolation,
        tbool::TBool,
        temporal::{
            impl_always_and_ever_value_equality_functions, impl_ordered_temporal_functions,
            impl_simple_traits_for_temporal, OrderedTemporal, SimplifiableTemporal, Temporal,
        },
        tinstant::TInstant,
        tsequence::TSequence,
        tsequence_set::TSequenceSet,
    },
    utils::to_meos_timestamp,
    MeosEnum,
};

macro_rules! impl_debug {
    ($type:ty) => {
        impl Debug for $type {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                let mut size = 0;
                let out_str = unsafe { meos_call!(meos_sys::temporal_out(self.inner(), 5, &raw mut size)) };
                let string = unsafe { take_meos_string(out_str, size) }.ok_or(std::fmt::Error)?;
                f.write_str(&string)
            }
        }
    };
}

#[derive(Debug)]
pub enum TFloat {
    Instant(TFloatInstant),
    Sequence(TFloatSequence),
    SequenceSet(TFloatSequenceSet),
}

impl_from_str!(TFloat);

impl MeosEnum for TFloat {
    fn from_instant(inner: *mut meos_sys::TInstant) -> Self {
        Self::Instant(TFloatInstant {
            _inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        })
    }

    fn from_sequence(inner: *mut meos_sys::TSequence) -> Self {
        Self::Sequence(TFloatSequence {
            _inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        })
    }

    fn from_sequence_set(inner: *mut meos_sys::TSequenceSet) -> Self {
        Self::SequenceSet(TFloatSequenceSet {
            _inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        })
    }

    fn from_mfjson(mfjson: &str) -> Result<Self, crate::ParseError> {
        crate::read_text(mfjson, |text| unsafe { meos_sys::tfloat_from_mfjson(text) })
            .map(factory::<Self>)
    }
}

pub trait TFloatTrait:
    TNumber<Type = f64, TI = TFloatInstant, TS = TFloatSequence, TSS = TFloatSequenceSet, TBB = TBox>
{
    // ------------------------- Transformations -------------------------------

    /// Returns a new `TNumber` with the value dimension shifted by `shift` and scaled so the value dimension has width `width`.
    ///
    /// # Arguments
    /// * `shift` - Value to shift
    /// * `width` - Value representing the width of the new temporal number
    ///
    /// # Safety
    /// This function uses unsafe code to call the `meos_sys::tfloat_shift_scale_value` or
    /// `meos_sys::tfloat_shift_scale_value` functions.
    fn shift_scale_value(&self, shift: Option<Self::Type>, width: Option<Self::Type>) -> Self {
        let d = shift.unwrap_or_default();
        let w = width.unwrap_or_default();
        let modified = unsafe { meos_call!(meos_sys::tfloat_shift_scale_value(self.inner(), d, w)) };
        Self::from_inner_as_temporal(modified)
    }
}

pub struct TFloatInstant {
    _inner: ptr::NonNull<meos_sys::TInstant>,
}

impl TInstant for TFloatInstant {
    fn from_inner(inner: *mut meos_sys::TInstant) -> Self {
        Self {
            _inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        }
    }

    fn inner_as_tinstant(&self) -> *const meos_sys::TInstant {
        self._inner.as_ptr()
    }

    fn from_value_and_timestamp<Tz: TimeZone>(value: Self::Type, timestamp: DateTime<Tz>) -> Self {
        Self::from_inner(unsafe { meos_call!(meos_sys::tfloatinst_make(value, to_meos_timestamp(&timestamp))) })
    }
}

impl TFloatTrait for TFloatInstant {}

impl_temporal_for_tnumber!(TFloatInstant, Instant, f64, Float);
impl_debug!(TFloatInstant);
impl SimplifiableTemporal for TFloatInstant {}

impl<Tz: TimeZone> From<(f64, DateTime<Tz>)> for TFloatInstant {
    #[allow(deprecated)]
    fn from((v, t): (f64, DateTime<Tz>)) -> Self {
        Self::from_value_and_timestamp(v, t)
    }
}

pub struct TFloatSequence {
    _inner: ptr::NonNull<meos_sys::TSequence>,
}

impl TFloatSequence {
    /// Creates a temporal object from a value and a `TsTz` span.
    ///
    /// ## Arguments
    /// * `value` - Base value.
    /// * `time_span` - Time object to use as the temporal dimension.
    ///
    /// ## Returns
    /// A new temporal object.
    pub fn from_value_and_tstz_span<Tz: TimeZone>(
        value: f64,
        time_span: &TsTzSpan,
        interpolation: TInterpolation,
    ) -> Self {
        Self::from_inner(unsafe {
            meos_call!(meos_sys::tfloatseq_from_base_tstzspan(value, time_span.inner(), interpolation as u32))
        })
    }
}

impl TSequence for TFloatSequence {
    fn from_inner(inner: *mut meos_sys::TSequence) -> Self {
        Self {
            _inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        }
    }

    fn inner_mut_as_tsequence(&self) -> *mut meos_sys::TSequence {
        self._inner.as_ptr()
    }
}

impl TFloatTrait for TFloatSequence {}

impl_temporal_for_tnumber!(TFloatSequence, Sequence, f64, Float);
impl_debug!(TFloatSequence);
impl SimplifiableTemporal for TFloatSequence {}

impl FromIterator<TFloatInstant> for TFloatSequence {
    fn from_iter<T: IntoIterator<Item = TFloatInstant>>(iter: T) -> Self {
        let vec: Vec<TFloatInstant> = iter.into_iter().collect();
        Self::new(&vec, TInterpolation::Linear)
    }
}

impl<'a> FromIterator<&'a TFloatInstant> for TFloatSequence {
    fn from_iter<T: IntoIterator<Item = &'a TFloatInstant>>(iter: T) -> Self {
        let vec: Vec<&TFloatInstant> = iter.into_iter().collect();
        Self::new(&vec, TInterpolation::Linear)
    }
}

pub struct TFloatSequenceSet {
    _inner: ptr::NonNull<meos_sys::TSequenceSet>,
}

impl TFloatSequenceSet {
    /// Creates a temporal object from a base value and a `TsTz` span set.
    ///
    /// ## Arguments
    /// * `value` - Base value.
    /// * `time_span_set` - Time object to use as the temporal dimension.
    ///
    /// ## Returns
    /// A new temporal object.
    pub fn from_value_and_tstz_span_set<Tz: TimeZone>(
        value: f64,
        time_span_set: &TsTzSpanSet,
        interpolation: TInterpolation,
    ) -> Self {
        Self::from_inner(unsafe {
            meos_call!(meos_sys::tfloatseqset_from_base_tstzspanset(
                value,
                time_span_set.inner(),
                interpolation as u32,
            ))
        })
    }
}

impl TSequenceSet for TFloatSequenceSet {
    fn from_inner(inner: *mut meos_sys::TSequenceSet) -> Self {
        Self {
            _inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        }
    }
}
impl TFloatTrait for TFloatSequenceSet {}

impl_temporal_for_tnumber!(TFloatSequenceSet, SequenceSet, f64, Float);
impl_debug!(TFloatSequenceSet);
impl SimplifiableTemporal for TFloatSequenceSet {}

impl From<TFloatInstant> for TFloat {
    fn from(value: TFloatInstant) -> Self {
        TFloat::Instant(value)
    }
}

impl From<TFloatSequence> for TFloat {
    fn from(value: TFloatSequence) -> Self {
        TFloat::Sequence(value)
    }
}

impl From<TFloatSequenceSet> for TFloat {
    fn from(value: TFloatSequenceSet) -> Self {
        TFloat::SequenceSet(value)
    }
}

impl TryFrom<TFloat> for TFloatInstant {
    type Error = ParseError;
    fn try_from(value: TFloat) -> Result<Self, Self::Error> {
        if let TFloat::Instant(new_value) = value {
            Ok(new_value)
        } else {
            Err(ParseError::new("The temporal value is not an instant"))
        }
    }
}

impl TryFrom<TFloat> for TFloatSequence {
    type Error = ParseError;
    fn try_from(value: TFloat) -> Result<Self, Self::Error> {
        if let TFloat::Sequence(new_value) = value {
            Ok(new_value)
        } else {
            Err(ParseError::new("The temporal value is not a sequence"))
        }
    }
}

impl TryFrom<TFloat> for TFloatSequenceSet {
    type Error = ParseError;
    fn try_from(value: TFloat) -> Result<Self, Self::Error> {
        if let TFloat::SequenceSet(new_value) = value {
            Ok(new_value)
        } else {
            Err(ParseError::new("The temporal value is not a sequence set"))
        }
    }
}
impl_meos_enum!(TFloat, f64, Float);
