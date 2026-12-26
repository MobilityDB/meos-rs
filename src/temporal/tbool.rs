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
    ops::{BitAnd, BitOr},
    ptr,
    str::FromStr,
};

use chrono::{DateTime, TimeZone};

use crate::{
    collections::{
        base::{impl_collection_of_time_span, Collection},
        datetime::{TsTzSpan, TsTzSpanSet},
    },
    errors::ParseError,
    factory, factory_or_none, impl_from_str,
    temporal::{
        temporal::{
            impl_always_and_ever_value_equality_functions, impl_simple_traits_for_temporal,
            Temporal,
        },
        tinstant::TInstant,
        tsequence::TSequence,
        tsequence_set::TSequenceSet,
    },
    utils::to_meos_timestamp,
    MeosEnum,
};

use super::interpolation::TInterpolation;

macro_rules! impl_debug {
    ($type:ty) => {
        impl Debug for $type {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                let mut size = 0;
                let out_str = unsafe { meos_call!(meos_sys::temporal_out(self.inner(), 0, &raw mut size)) };
                let string = unsafe { take_meos_string(out_str, size) }.ok_or(std::fmt::Error)?;
                f.write_str(&string)
            }
        }
    };
}

macro_rules! impl_tbool_traits {
    ($type:ty) => {
        paste::paste! {
            impl Collection for $type {
                impl_collection_of_time_span!(bool);

                fn contains(&self, content: &Self::Type) -> bool {
                    let result = unsafe { meos_call!(meos_sys::ever_eq_tbool_bool(self.inner(), *content)) };
                    result == 1
                }
            }
            impl_simple_traits_for_temporal!($type, with_drop);
            impl_debug!($type);

            impl Temporal for $type {
                type TI = TBoolInstant;
                type TS = TBoolSequence;
                type TSS = TBoolSequenceSet;
                type TBB = TsTzSpan;
                type Enum = TBool;

                impl_always_and_ever_value_equality_functions!(bool);
                fn from_inner_as_temporal(inner: *mut meos_sys::Temporal) -> Self {
                    Self {
                        _inner: ptr::NonNull::new(inner.cast()).expect("Null pointers not allowed"),
                    }
                }

                fn inner(&self) -> *const meos_sys::Temporal {
                    self._inner.as_ptr() as *const meos_sys::Temporal
                }

                #[allow(deprecated)]
                fn bounding_box(&self) -> Self::TBB {
                    self.timespan()
                }

                fn values(&self) -> Vec<Self::Type> {
                    let mut count = 0;
                    unsafe {
                        let values = meos_call!(meos_sys::tbool_values(self.inner(), ptr::addr_of_mut!(count)));

                        crate::utils::take_meos_array(values, count)
                    }
                }

                fn start_value(&self) -> Self::Type {
                    unsafe { meos_call!(meos_sys::tbool_start_value(self.inner())) }
                }

                fn end_value(&self) -> Self::Type {
                    unsafe { meos_call!(meos_sys::tbool_end_value(self.inner())) }
                }

                fn value_at_timestamp<Tz: TimeZone>(
                    &self,
                    timestamp: DateTime<Tz>,
                ) -> Option<Self::Type> {
                    let mut result = false;
                    unsafe {
                        let success = meos_call!(meos_sys::tbool_value_at_timestamptz(
                            self.inner(),
                            to_meos_timestamp(&timestamp),
                            true,
                            ptr::addr_of_mut!(result),
                        ));
                        if success {
                            Some(result)
                        } else {
                            None
                        }
                    }
                }

                fn at_value(&self, value: &Self::Type) -> Option<Self::Enum> {
                    let result = unsafe { meos_call!(meos_sys::tbool_at_value(self.inner(), *value)) };
                    if !result.is_null() {
                        Some(factory::<Self::Enum>(result))
                    } else {
                        None
                    }
                }
                fn at_values(&self, values: &[<Self as Collection>::Type]) -> Option<Self::Enum> {
                    // MEOS has no set of booleans: the restriction is to the one value of `values`,
                    // or to every value when it holds both
                    match (values.contains(&true), values.contains(&false)) {
                        (true, true) => Some(factory::<Self::Enum>(unsafe { meos_call!(meos_sys::temporal_copy(self.inner())) })),
                        (true, false) => self.at_value(&true),
                        (false, true) => self.at_value(&false),
                        (false, false) => None,
                    }
                }

                fn minus_value(&self, value: &Self::Type) -> Option<Self::Enum> {
                    factory_or_none::<Self::Enum>(unsafe {
                        meos_call!(meos_sys::tbool_minus_value(self.inner(), *value))
                    })
                }
                fn minus_values(&self, values: &[<Self as Collection>::Type]) -> Option<Self::Enum> {
                    // MEOS has no set of booleans: the restriction is to every value but the one of
                    // `values`, or to none when it holds both
                    match (values.contains(&true), values.contains(&false)) {
                        (true, true) => None,
                        (true, false) => self.minus_value(&true),
                        (false, true) => self.minus_value(&false),
                        (false, false) => Some(factory::<Self::Enum>(unsafe { meos_call!(meos_sys::temporal_copy(self.inner())) })),
                    }
                }

                fn temporal_eq_value(&self, value: &Self::Type) -> TBool {
                    factory::<TBool>(unsafe {
                        meos_call!(meos_sys::teq_tbool_bool(self.inner(), *value))
                    })
                }

                fn temporal_ne_value(&self, value: &Self::Type) -> TBool {
                    factory::<TBool>(unsafe {
                        meos_call!(meos_sys::tne_tbool_bool(self.inner(), *value))
                    })
                }
            }
            /// Panics if `self` and `rhs` share no time, for which `temporal_and` returns `None`.
            impl BitAnd for $type {
                type Output = Self;

                #[allow(deprecated)]
                fn bitand(self, rhs: Self) -> Self::Output {
                    self.temporal_and(&rhs).expect("the temporal booleans share no time")
                }
            }

            impl BitAnd<bool> for $type {
                type Output = Self;

                fn bitand(self, rhs: bool) -> Self::Output {
                    Self::from_inner_as_temporal(unsafe { meos_call!(meos_sys::tand_tbool_bool(self.inner(), rhs)) })
                }
            }

            /// Panics if `self` and `rhs` share no time, for which `temporal_or` returns `None`.
            impl BitOr for $type {
                type Output = Self;

                #[allow(deprecated)]
                fn bitor(self, rhs: Self) -> Self::Output {
                    self.temporal_or(&rhs).expect("the temporal booleans share no time")
                }
            }

            impl BitOr<bool> for $type {
                type Output = Self;

                fn bitor(self, rhs: bool) -> Self::Output {
                    Self::from_inner_as_temporal(unsafe { meos_call!(meos_sys::tor_tbool_bool(self.inner(), rhs)) })
                }
            }

        }
    }
}

#[derive(Debug)]
pub enum TBool {
    Instant(TBoolInstant),
    Sequence(TBoolSequence),
    SequenceSet(TBoolSequenceSet),
}

impl_from_str!(TBool);

impl MeosEnum for TBool {
    fn from_instant(inner: *mut meos_sys::TInstant) -> Self {
        Self::Instant(TBoolInstant::from_inner(inner))
    }

    fn from_sequence(inner: *mut meos_sys::TSequence) -> Self {
        Self::Sequence(TBoolSequence::from_inner(inner))
    }

    fn from_sequence_set(inner: *mut meos_sys::TSequenceSet) -> Self {
        Self::SequenceSet(TBoolSequenceSet::from_inner(inner))
    }

    fn from_mfjson(mfjson: &str) -> Result<Self, crate::ParseError> {
        crate::read_text(mfjson, |text| unsafe { meos_sys::tbool_from_mfjson(text) })
            .map(factory::<Self>)
    }
}

pub trait TBoolTrait:
    Temporal<
        Type = bool,
        TI = TBoolInstant,
        TS = TBoolSequence,
        TSS = TBoolSequenceSet,
        TBB = TsTzSpan,
    > + BitAnd
    + BitAnd<bool>
    + BitOr
    + BitOr<bool>
{
    #[deprecated(note = "use `t_or`")]
    fn temporal_or(&self, other: &Self) -> Option<Self> {
        factory_or_none::<Self>(unsafe {
            meos_call!(meos_sys::tor_tbool_tbool(self.inner(), other.inner()))
        })
    }
    #[deprecated(note = "use `t_and`")]
    fn temporal_and(&self, other: &Self) -> Option<Self> {
        factory_or_none::<Self>(unsafe {
            meos_call!(meos_sys::tand_tbool_tbool(self.inner(), other.inner()))
        })
    }
    #[deprecated(note = "use `t_not`")]
    fn temporal_not(&self) -> Self {
        Self::from_inner_as_temporal(unsafe { meos_call!(meos_sys::tnot_tbool(self.inner())) })
    }

    fn at_true(&self) -> Option<Self::Enum> {
        self.at_value(&true)
    }

    fn at_false(&self) -> Option<Self::Enum> {
        self.at_value(&false)
    }
}

pub struct TBoolInstant {
    _inner: ptr::NonNull<meos_sys::TInstant>,
}

impl TInstant for TBoolInstant {
    fn from_inner(inner: *mut meos_sys::TInstant) -> Self {
        Self {
            _inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        }
    }

    fn inner_as_tinstant(&self) -> *const meos_sys::TInstant {
        self._inner.as_ptr()
    }

    fn from_value_and_timestamp<Tz: TimeZone>(value: Self::Type, timestamp: DateTime<Tz>) -> Self {
        Self::from_inner(unsafe { meos_call!(meos_sys::tboolinst_make(value, to_meos_timestamp(&timestamp))) })
    }
}

impl TBoolTrait for TBoolInstant {}

impl_tbool_traits!(TBoolInstant);

pub struct TBoolSequence {
    _inner: ptr::NonNull<meos_sys::TSequence>,
}
impl TBoolSequence {
    /// Creates a temporal object from a value and a `TsTz` span.
    ///
    /// ## Arguments
    /// * `value` - Base value.
    /// * `time_span` - Time object to use as the temporal dimension.
    ///
    /// ## Returns
    /// A new temporal object.
    pub fn from_value_and_tstz_span<Tz: TimeZone>(value: bool, time_span: &TsTzSpan) -> Self {
        Self::from_inner(unsafe { meos_call!(meos_sys::tboolseq_from_base_tstzspan(value, time_span.inner())) })
    }
}

impl TSequence for TBoolSequence {
    fn from_inner(inner: *mut meos_sys::TSequence) -> Self {
        Self {
            _inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        }
    }

    fn inner_mut_as_tsequence(&self) -> *mut meos_sys::TSequence {
        self._inner.as_ptr()
    }
}

impl_tbool_traits!(TBoolSequence);

impl TBoolTrait for TBoolSequence {}

impl FromIterator<TBoolInstant> for TBoolSequence {
    fn from_iter<T: IntoIterator<Item = TBoolInstant>>(iter: T) -> Self {
        let vec: Vec<TBoolInstant> = iter.into_iter().collect();
        Self::new(&vec, TInterpolation::Discrete)
    }
}

impl<'a> FromIterator<&'a TBoolInstant> for TBoolSequence {
    fn from_iter<T: IntoIterator<Item = &'a TBoolInstant>>(iter: T) -> Self {
        let vec: Vec<&TBoolInstant> = iter.into_iter().collect();
        Self::new(&vec, TInterpolation::Discrete)
    }
}

pub struct TBoolSequenceSet {
    _inner: ptr::NonNull<meos_sys::TSequenceSet>,
}

impl TBoolSequenceSet {
    /// Creates a temporal object from a base value and a `TsTz` span set.
    ///
    /// ## Arguments
    /// * `value` - Base value.
    /// * `time_span_set` - Time object to use as the temporal dimension.
    ///
    /// ## Returns
    /// A new temporal object.
    pub fn from_value_and_tstz_span_set<Tz: TimeZone>(
        value: bool,
        time_span_set: &TsTzSpanSet,
    ) -> Self {
        Self::from_inner(unsafe {
            meos_call!(meos_sys::tboolseqset_from_base_tstzspanset(value, time_span_set.inner()))
        })
    }
}

impl TSequenceSet for TBoolSequenceSet {
    fn from_inner(inner: *mut meos_sys::TSequenceSet) -> Self {
        Self {
            _inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        }
    }
}
impl TBoolTrait for TBoolSequenceSet {}

impl_tbool_traits!(TBoolSequenceSet);

impl From<TBoolInstant> for TBool {
    fn from(value: TBoolInstant) -> Self {
        TBool::Instant(value)
    }
}

impl From<TBoolSequence> for TBool {
    fn from(value: TBoolSequence) -> Self {
        TBool::Sequence(value)
    }
}

impl From<TBoolSequenceSet> for TBool {
    fn from(value: TBoolSequenceSet) -> Self {
        TBool::SequenceSet(value)
    }
}

impl TryFrom<TBool> for TBoolInstant {
    type Error = ParseError;
    fn try_from(value: TBool) -> Result<Self, Self::Error> {
        if let TBool::Instant(new_value) = value {
            Ok(new_value)
        } else {
            Err(ParseError::new("The temporal value is not an instant"))
        }
    }
}

impl TryFrom<TBool> for TBoolSequence {
    type Error = ParseError;
    fn try_from(value: TBool) -> Result<Self, Self::Error> {
        if let TBool::Sequence(new_value) = value {
            Ok(new_value)
        } else {
            Err(ParseError::new("The temporal value is not a sequence"))
        }
    }
}

impl TryFrom<TBool> for TBoolSequenceSet {
    type Error = ParseError;
    fn try_from(value: TBool) -> Result<Self, Self::Error> {
        if let TBool::SequenceSet(new_value) = value {
            Ok(new_value)
        } else {
            Err(ParseError::new("The temporal value is not a sequence set"))
        }
    }
}

impl Collection for TBool {
    impl_collection_of_time_span!(bool);

    fn contains(&self, content: &Self::Type) -> bool {
        let result = unsafe { meos_call!(meos_sys::ever_eq_tbool_bool(self.inner(), *content)) };
        result == 1
    }
}
impl_simple_traits_for_temporal!(TBool);

impl Temporal for TBool {
    type TI = TBoolInstant;
    type TS = TBoolSequence;
    type TSS = TBoolSequenceSet;
    type TBB = TsTzSpan;
    type Enum = TBool;

    impl_always_and_ever_value_equality_functions!(bool);
    fn from_inner_as_temporal(inner: *mut meos_sys::Temporal) -> Self {
        factory::<Self>(inner)
    }

    fn inner(&self) -> *const meos_sys::Temporal {
        match self {
            TBool::Instant(value) => value.inner(),
            TBool::Sequence(value) => value.inner(),
            TBool::SequenceSet(value) => value.inner(),
        }
    }

    #[allow(deprecated)]
    fn bounding_box(&self) -> Self::TBB {
        self.timespan()
    }

    fn values(&self) -> Vec<Self::Type> {
        let mut count = 0;
        unsafe {
            let values = meos_call!(meos_sys::tbool_values(self.inner(), ptr::addr_of_mut!(count)));

            crate::utils::take_meos_array(values, count)
        }
    }

    fn start_value(&self) -> Self::Type {
        unsafe { meos_call!(meos_sys::tbool_start_value(self.inner())) }
    }

    fn end_value(&self) -> Self::Type {
        unsafe { meos_call!(meos_sys::tbool_end_value(self.inner())) }
    }

    fn value_at_timestamp<Tz: TimeZone>(&self, timestamp: DateTime<Tz>) -> Option<Self::Type> {
        let mut result = false;
        unsafe {
            let success = meos_call!(meos_sys::tbool_value_at_timestamptz(
                self.inner(),
                to_meos_timestamp(&timestamp),
                true,
                ptr::addr_of_mut!(result),
            ));
            if success {
                Some(result)
            } else {
                None
            }
        }
    }

    fn at_value(&self, value: &Self::Type) -> Option<Self::Enum> {
        let result = unsafe { meos_call!(meos_sys::tbool_at_value(self.inner(), *value)) };
        if result.is_null() {
            None
        } else {
            Some(factory::<Self::Enum>(result))
        }
    }
    fn at_values(&self, values: &[Self::Type]) -> Option<Self::Enum> {
        // MEOS has no set of booleans: the restriction is to the one value of `values`, or to
        // every value when it holds both
        match (values.contains(&true), values.contains(&false)) {
            (true, true) => Some(self.clone()),
            (true, false) => self.at_value(&true),
            (false, true) => self.at_value(&false),
            (false, false) => None,
        }
    }

    fn minus_value(&self, value: &Self::Type) -> Option<Self::Enum> {
        factory_or_none::<Self::Enum>(unsafe {
            meos_call!(meos_sys::tbool_minus_value(self.inner(), *value))
        })
    }
    fn minus_values(&self, values: &[Self::Type]) -> Option<Self::Enum> {
        // MEOS has no set of booleans: the restriction is to every value but the one of `values`,
        // or to none when it holds both
        match (values.contains(&true), values.contains(&false)) {
            (true, true) => None,
            (true, false) => self.minus_value(&true),
            (false, true) => self.minus_value(&false),
            (false, false) => Some(self.clone()),
        }
    }

    fn temporal_eq_value(&self, value: &Self::Type) -> Self {
        Self::from_inner_as_temporal(unsafe { meos_call!(meos_sys::teq_tbool_bool(self.inner(), *value)) })
    }

    fn temporal_ne_value(&self, value: &Self::Type) -> Self {
        Self::from_inner_as_temporal(unsafe { meos_call!(meos_sys::tne_tbool_bool(self.inner(), *value)) })
    }
}
/// Panics if `self` and `rhs` share no time, for which `temporal_and` returns `None`.
impl BitAnd for TBool {
    type Output = Self;

    #[allow(deprecated)]
    fn bitand(self, rhs: Self) -> Self::Output {
        self.temporal_and(&rhs)
            .expect("the temporal booleans share no time")
    }
}

impl BitAnd<bool> for TBool {
    type Output = Self;

    fn bitand(self, rhs: bool) -> Self::Output {
        Self::from_inner_as_temporal(unsafe { meos_call!(meos_sys::tand_tbool_bool(self.inner(), rhs)) })
    }
}

/// Panics if `self` and `rhs` share no time, for which `temporal_or` returns `None`.
impl BitOr for TBool {
    type Output = Self;

    #[allow(deprecated)]
    fn bitor(self, rhs: Self) -> Self::Output {
        self.temporal_or(&rhs)
            .expect("the temporal booleans share no time")
    }
}

impl BitOr<bool> for TBool {
    type Output = Self;

    fn bitor(self, rhs: bool) -> Self::Output {
        Self::from_inner_as_temporal(unsafe { meos_call!(meos_sys::tor_tbool_bool(self.inner(), rhs)) })
    }
}

impl TBoolTrait for TBool {}

#[cfg(test)]
#[serial_test::serial]
mod tests {
    use crate::{meos_initialize, meos_initialize_timezone};

    use super::*;

    #[test]
    fn instant_tbool() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let string = "t@2018-01-01 08:00:00+00";
        let result: TBool = string.parse().unwrap();
        assert_eq!(
            format!("{result:?}"),
            format!("Instant({})", string.to_owned())
        );
    }

    #[test]
    fn sequence_tbool() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let string = "[t@2018-01-01 08:00:00+00]";
        let result: TBool = string.parse().unwrap();
        assert_eq!(
            format!("{result:?}"),
            format!("Sequence({})", string.to_owned())
        );
    }

    #[test]
    fn sequence_set_tbool() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let string = "{[t@2018-01-01 08:00:00+00]}";
        let result: TBool = string.parse().unwrap();
        assert_eq!(
            format!("{result:?}"),
            format!("SequenceSet({})", string.to_owned())
        );
    }

    #[test]
    fn the_values_of_a_temporal_boolean_are_read_once() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let tbool: TBool = "{t@2001-01-01, f@2001-01-02, t@2001-01-03}"
            .parse()
            .unwrap();
        let mut values = tbool.values();
        values.sort_unstable();
        assert_eq!(values, [false, true]);
        assert!(tbool.e_equal(&false));
        assert!(!tbool.a_equal(&true));
    }

    #[test]
    fn temporal_booleans_combine_over_their_common_time() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let early: TBool = "[t@2001-01-01, t@2001-01-03]".parse().unwrap();
        let late: TBool = "[f@2001-01-02, f@2001-01-04]".parse().unwrap();
        let both: TBool = "[f@2001-01-02, f@2001-01-03]".parse().unwrap();
        let either: TBool = "[t@2001-01-02, t@2001-01-03]".parse().unwrap();
        assert_eq!(early.t_and(&late), Some(both.clone()));
        assert_eq!(early.t_or(&late), Some(either.clone()));
        assert_eq!(early.clone() & late.clone(), both);
        assert_eq!(early | late, either);
        let earlier: TBool = "[t@2001-01-01, t@2001-01-02]".parse().unwrap();
        let later: TBool = "[t@2001-01-05, t@2001-01-06]".parse().unwrap();
        assert_eq!(earlier.t_and(&later), None);
        assert_eq!(earlier.t_or(&later), None);
    }

    #[test]
    #[should_panic(expected = "the temporal booleans share no time")]
    fn and_of_temporal_booleans_without_a_common_time_panics() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let earlier: TBool = "[t@2001-01-01, t@2001-01-02]".parse().unwrap();
        let later: TBool = "[t@2001-01-05, t@2001-01-06]".parse().unwrap();
        let _ = earlier & later;
    }

    #[test]
    fn a_temporal_boolean_minus_its_only_value_is_none() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let tbool: TBool = "t@2001-01-01".parse().unwrap();
        assert_eq!(tbool.minus_value(&true), None);
        let TBool::Instant(instant) = tbool else {
            unreachable!("the text is an instant")
        };
        assert_eq!(instant.minus_value(&true), None);
    }

    #[test]
    fn temporal_booleans_compare_their_time_spans_as_their_bounding_boxes() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let early: TBool = "[t@2001-01-01, f@2001-01-02]".parse().unwrap();
        let late: TBool = "[t@2001-01-03, f@2001-01-04]".parse().unwrap();
        assert!(!early.overlaps(&late));
        assert!(early.is_left(&late));
        assert!(early.is_over_or_left(&late));
        assert!(!early.is_right(&late));
        assert!(!early.is_over_or_right(&late));
        assert!(!early.adjacent(&late));
        assert!(!early.contained(&late));
        assert!(late.is_right(&early));
    }

    #[test]
    fn a_temporal_boolean_restricts_to_a_set_of_booleans() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let tbool: TBool = "[t@2001-01-01, f@2001-01-02]".parse().unwrap();
        assert_eq!(tbool.at_values(&[true]), tbool.at_value(&true));
        assert_eq!(tbool.at_values(&[false, true]), Some(tbool.clone()));
        assert_eq!(tbool.at_values(&[]), None);
        assert_eq!(tbool.minus_values(&[true]), tbool.minus_value(&true));
        assert_eq!(tbool.minus_values(&[true, false]), None);
        assert_eq!(tbool.minus_values(&[]), Some(tbool.clone()));
        let TBool::Sequence(sequence) = tbool.clone() else {
            unreachable!("the text is a sequence")
        };
        assert_eq!(sequence.at_values(&[true, false]), Some(tbool));
    }
}
