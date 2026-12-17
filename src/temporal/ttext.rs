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

use crate::utils::{take_meos_string, Owned};
use std::{
    ffi::{CStr, CString},
    fmt::Debug,
    hash::Hash,
    ptr,
    str::FromStr,
};

use chrono::{DateTime, TimeZone};

use crate::{
    collections::{
        base::{Collection, Span, SpanSet},
        datetime::{TsTzSpan, TsTzSpanSet},
    },
    errors::ParseError,
    factory, factory_or_none, impl_from_str,
    temporal::{
        tbool::{TBoolInstant, TBoolSequence, TBoolSequenceSet},
        temporal::{
            impl_always_and_ever_value_equality_functions, impl_ordered_temporal_functions,
            impl_simple_traits_for_temporal, OrderedTemporal, Temporal,
        },
        tinstant::TInstant,
        tsequence::TSequence,
        tsequence_set::TSequenceSet,
    },
    utils::to_meos_timestamp,
    MeosEnum,
};

use super::{interpolation::TInterpolation, tbool::TBool};

/// Reads a text MEOS allocated as a `String`, then frees it, as `take_meos_string` reads a string.
fn take_text(ctext: *mut meos_sys::text) -> String {
    let ctext = Owned::new(ctext);
    unsafe {
        let cstr = meos_call!(meos_sys::text_to_cstring(ctext.as_ptr()));
        let string = CStr::from_ptr(cstr).to_str().unwrap();
        let result = string.to_owned();

        libc::free(cstr.cast());

        result
    }
}

/// Converts `string` to a text MEOS allocated, which the returned owner frees.
fn to_ctext(string: &str) -> Owned<meos_sys::text> {
    let cstr = CString::new(string).unwrap();
    Owned::new(unsafe { meos_call!(meos_sys::cstring_to_text(cstr.as_ptr())) })
}

/// Builds a text set from `values`. `textset_make` copies the values into the set, so they are
/// freed once it is made.
fn make_textset(values: &[String]) -> Owned<meos_sys::Set> {
    let ctexts: Vec<_> = values.iter().map(|text| to_ctext(text)).collect();
    let mut ptrs: Vec<_> = ctexts.iter().map(Owned::as_ptr).collect();
    Owned::new(unsafe {
        meos_call!(meos_sys::textset_make(
            ptrs.as_mut_ptr(),
            values.len() as i32
        ))
    })
}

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

macro_rules! impl_ttext_traits {
    ($type:ty, $temporal_type:ident) => {
        paste::paste! {
            impl Collection for $type {
                type Type = String;

                fn contains(&self, content: &Self::Type) -> bool {
                    let result = unsafe { meos_call!(meos_sys::ever_eq_ttext_text(self.inner(), to_ctext(content).as_ptr())) };
                    result == 1
                }

                fn is_contained_in(&self, _: &Self) -> bool {
                    unimplemented!("Not implemented for `ttext` types")
                }

                fn overlaps(&self, _: &Self) -> bool {
                    unimplemented!("Not implemented for `ttext` types")
                }

                fn is_left(&self, _: &Self) -> bool {
                    unimplemented!("Not implemented for `ttext` types")
                }

                fn is_over_or_left(&self, _: &Self) -> bool {
                    unimplemented!("Not implemented for `ttext` types")
                }

                fn is_over_or_right(&self, _: &Self) -> bool {
                    unimplemented!("Not implemented for `ttext` types")
                }

                fn is_right(&self, _: &Self) -> bool {
                    unimplemented!("Not implemented for `ttext` types")
                }

                fn is_adjacent(&self, _: &Self) -> bool {
                    unimplemented!("Not implemented for `ttext` types")
                }
            }

            impl_simple_traits_for_temporal!($type, with_drop);
            impl_debug!($type);

            impl OrderedTemporal for $type {
                fn min_value(&self) -> Self::Type {
                    take_text(unsafe { meos_call!(meos_sys::ttext_min_value(self.inner())) })
                }

                fn max_value(&self) -> Self::Type {
                    take_text(unsafe { meos_call!(meos_sys::ttext_max_value(self.inner())) })
                }

                impl_ordered_temporal_functions!(text, to_ctext);
            }

            impl Temporal for $type {
                type TI = TTextInstant;
                type TS = TTextSequence;
                type TSS = TTextSequenceSet;
                type TBB = TsTzSpan;
                type Enum = TText;
                type TBoolType = [<TBool $temporal_type>];

                impl_always_and_ever_value_equality_functions!(text, to_ctext);
                fn from_inner_as_temporal(inner: *mut meos_sys::Temporal) -> Self {
                    Self {
                        _inner: ptr::NonNull::new(inner.cast()).expect("Null pointers not allowed"),
                    }
                }

                fn inner(&self) -> *const meos_sys::Temporal {
                    self._inner.as_ptr() as *const meos_sys::Temporal
                }

                fn bounding_box(&self) -> Self::TBB {
                    self.timespan()
                }

                fn values(&self) -> Vec<Self::Type> {
                    let mut count = 0;
                    unsafe {
                        let values = meos_call!(meos_sys::ttext_values(self.inner(), ptr::addr_of_mut!(count)));
                        if values.is_null() {
                            return Vec::new();
                        }
                        // take_text frees each text it reads; `array` frees the array that holds them.
                        let array = Owned::new(values);
                        std::slice::from_raw_parts(array.as_ptr(), count as usize).iter().map(|&ctext| take_text(ctext)).collect()
                    }
                }

                fn start_value(&self) -> Self::Type {
                    take_text(unsafe { meos_call!(meos_sys::ttext_start_value(self.inner())) })
                }

                fn end_value(&self) -> Self::Type {
                    take_text(unsafe { meos_call!(meos_sys::ttext_end_value(self.inner())) })
                }

                fn value_at_timestamp<Tz: TimeZone>(
                    &self,
                    timestamp: DateTime<Tz>,
                ) -> Option<Self::Type> {
                    let mut result: *mut meos_sys::text = ptr::null_mut();
                    unsafe {
                        let success = meos_call!(meos_sys::ttext_value_at_timestamptz(
                            self.inner(),
                            to_meos_timestamp(&timestamp),
                            true,
                            ptr::addr_of_mut!(result),
                        ));
                        if success {
                            Some(take_text(result))
                        } else {
                            None
                        }
                    }
                }

                fn at_value(&self, value: &Self::Type) -> Option<Self::Enum> {
                    let result = unsafe { meos_call!(meos_sys::ttext_at_value(self.inner(), to_ctext(value).as_ptr())) };
                    if !result.is_null() {
                        Some(factory::<Self::Enum>(result))
                    } else {
                        None
                    }
                }
                fn at_values(&self, values: &[Self::Type]) -> Option<Self::Enum> {
                    unsafe {
                        let set = make_textset(values);
                        let result = meos_call!(meos_sys::temporal_at_values(self.inner(), set.as_ptr()));
                        if !result.is_null() {
                            Some(factory::<Self::Enum>(result))
                        } else {
                            None
                        }
                    }
                }

                fn minus_value(&self, value: Self::Type) -> Option<Self::Enum> {
                    factory_or_none::<Self::Enum>(unsafe {
                        meos_call!(meos_sys::ttext_minus_value(self.inner(), to_ctext(&value).as_ptr()))
                    })
                }

                fn minus_values(&self, values: &[Self::Type]) -> Option<Self::Enum> {
                    factory_or_none::<Self::Enum>(unsafe {
                        let set = make_textset(values);
                        meos_call!(meos_sys::temporal_minus_values(self.inner(), set.as_ptr()))
                    })
                }

                fn temporal_equal_value(&self, value: &Self::Type) -> Self::TBoolType {
                    Self::TBoolType::from_inner_as_temporal(unsafe {
                        meos_call!(meos_sys::teq_ttext_text(self.inner(), to_ctext(value).as_ptr()))
                    })
                }

                fn temporal_not_equal_value(&self, value: &Self::Type) -> Self::TBoolType {
                    Self::TBoolType::from_inner_as_temporal(unsafe {
                        meos_call!(meos_sys::tne_ttext_text(self.inner(), to_ctext(value).as_ptr()))
                    })
                }
            }
        }
    }
}

#[derive(Debug)]
pub enum TText {
    Instant(TTextInstant),
    Sequence(TTextSequence),
    SequenceSet(TTextSequenceSet),
}

impl_from_str!(TText);

impl MeosEnum for TText {
    fn from_instant(inner: *mut meos_sys::TInstant) -> Self {
        Self::Instant(TTextInstant::from_inner(inner))
    }

    fn from_sequence(inner: *mut meos_sys::TSequence) -> Self {
        Self::Sequence(TTextSequence::from_inner(inner))
    }

    fn from_sequence_set(inner: *mut meos_sys::TSequenceSet) -> Self {
        Self::SequenceSet(TTextSequenceSet::from_inner(inner))
    }

    fn from_mfjson(mfjson: &str) -> Self {
        let cstr = CString::new(mfjson).unwrap();
        factory::<Self>(unsafe { meos_call!(meos_sys::ttext_from_mfjson(cstr.as_ptr())) })
    }
}

pub trait TTextTrait:
    Temporal<
    Type = String,
    TI = TTextInstant,
    TS = TTextSequence,
    TSS = TTextSequenceSet,
    TBB = TsTzSpan,
>
{
    fn concatenate_str(&self, string: &str) -> Self {
        Self::from_inner_as_temporal(unsafe {
            meos_call!(meos_sys::textcat_ttext_text(
                self.inner(),
                to_ctext(string).as_ptr()
            ))
        })
    }

    fn lowercase(&self) -> Self {
        Self::from_inner_as_temporal(unsafe { meos_call!(meos_sys::ttext_lower(self.inner())) })
    }

    fn uppercase(&self) -> Self {
        Self::from_inner_as_temporal(unsafe { meos_call!(meos_sys::ttext_upper(self.inner())) })
    }
}

pub struct TTextInstant {
    _inner: ptr::NonNull<meos_sys::TInstant>,
}

impl TInstant for TTextInstant {
    fn from_inner(inner: *mut meos_sys::TInstant) -> Self {
        Self {
            _inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        }
    }

    fn inner_as_tinstant(&self) -> *const meos_sys::TInstant {
        self._inner.as_ptr()
    }

    fn from_value_and_timestamp<Tz: TimeZone>(value: Self::Type, timestamp: DateTime<Tz>) -> Self {
        Self::from_inner(unsafe {
            meos_call!(meos_sys::ttextinst_make(
                to_ctext(&value).as_ptr(),
                to_meos_timestamp(&timestamp)
            ))
        })
    }
}

impl TTextTrait for TTextInstant {}

impl_ttext_traits!(TTextInstant, Instant);

pub struct TTextSequence {
    _inner: ptr::NonNull<meos_sys::TSequence>,
}
impl TTextSequence {
    /// Creates a temporal object from a value and a `TsTz` span.
    ///
    /// ## Arguments
    /// * `value` - Base value.
    /// * `time_span` - Time object to use as the temporal dimension.
    ///
    /// ## Returns
    /// A new temporal object.
    pub fn from_value_and_tstz_span<Tz: TimeZone>(value: &str, time_span: &TsTzSpan) -> Self {
        Self::from_inner(unsafe {
            meos_call!(meos_sys::ttextseq_from_base_tstzspan(
                to_ctext(value).as_ptr(),
                time_span.inner()
            ))
        })
    }
}

impl TSequence for TTextSequence {
    fn from_inner(inner: *mut meos_sys::TSequence) -> Self {
        Self {
            _inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        }
    }

    fn inner_mut_as_tsequence(&self) -> *mut meos_sys::TSequence {
        self._inner.as_ptr()
    }
}

impl TTextTrait for TTextSequence {}

impl_ttext_traits!(TTextSequence, Sequence);

impl FromIterator<TTextInstant> for TTextSequence {
    fn from_iter<T: IntoIterator<Item = TTextInstant>>(iter: T) -> Self {
        let vec: Vec<TTextInstant> = iter.into_iter().collect();
        Self::new(&vec, TInterpolation::Discrete)
    }
}

impl<'a> FromIterator<&'a TTextInstant> for TTextSequence {
    fn from_iter<T: IntoIterator<Item = &'a TTextInstant>>(iter: T) -> Self {
        let vec: Vec<&TTextInstant> = iter.into_iter().collect();
        Self::new(&vec, TInterpolation::Discrete)
    }
}

pub struct TTextSequenceSet {
    _inner: ptr::NonNull<meos_sys::TSequenceSet>,
}

impl TTextSequenceSet {
    /// Creates a temporal object from a base value and a `TsTz` span set.
    ///
    /// ## Arguments
    /// * `value` - Base value.
    /// * `time_span_set` - Time object to use as the temporal dimension.
    ///
    /// ## Returns
    /// A new temporal object.
    pub fn from_value_and_tstz_span_set<Tz: TimeZone>(
        value: &str,
        time_span_set: &TsTzSpanSet,
    ) -> Self {
        Self::from_inner(unsafe {
            meos_call!(meos_sys::ttextseqset_from_base_tstzspanset(
                to_ctext(value).as_ptr(),
                time_span_set.inner()
            ))
        })
    }
}

impl TSequenceSet for TTextSequenceSet {
    fn from_inner(inner: *mut meos_sys::TSequenceSet) -> Self {
        Self {
            _inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        }
    }
}
impl TTextTrait for TTextSequenceSet {}

impl_ttext_traits!(TTextSequenceSet, SequenceSet);

impl From<TTextInstant> for TText {
    fn from(value: TTextInstant) -> Self {
        TText::Instant(value)
    }
}

impl From<TTextSequence> for TText {
    fn from(value: TTextSequence) -> Self {
        TText::Sequence(value)
    }
}

impl From<TTextSequenceSet> for TText {
    fn from(value: TTextSequenceSet) -> Self {
        TText::SequenceSet(value)
    }
}

impl TryFrom<TText> for TTextInstant {
    type Error = ParseError;
    fn try_from(value: TText) -> Result<Self, Self::Error> {
        if let TText::Instant(new_value) = value {
            Ok(new_value)
        } else {
            Err(ParseError)
        }
    }
}

impl TryFrom<TText> for TTextSequence {
    type Error = ParseError;
    fn try_from(value: TText) -> Result<Self, Self::Error> {
        if let TText::Sequence(new_value) = value {
            Ok(new_value)
        } else {
            Err(ParseError)
        }
    }
}

impl TryFrom<TText> for TTextSequenceSet {
    type Error = ParseError;
    fn try_from(value: TText) -> Result<Self, Self::Error> {
        if let TText::SequenceSet(new_value) = value {
            Ok(new_value)
        } else {
            Err(ParseError)
        }
    }
}

impl Collection for TText {
    type Type = String;

    fn contains(&self, content: &Self::Type) -> bool {
        let result = unsafe {
            meos_call!(meos_sys::ever_eq_ttext_text(
                self.inner(),
                to_ctext(content).as_ptr()
            ))
        };
        result == 1
    }

    fn is_contained_in(&self, _: &Self) -> bool {
        unimplemented!("Not implemented for `ttext` types")
    }

    fn overlaps(&self, _: &Self) -> bool {
        unimplemented!("Not implemented for `ttext` types")
    }

    fn is_left(&self, _: &Self) -> bool {
        unimplemented!("Not implemented for `ttext` types")
    }

    fn is_over_or_left(&self, _: &Self) -> bool {
        unimplemented!("Not implemented for `ttext` types")
    }

    fn is_over_or_right(&self, _: &Self) -> bool {
        unimplemented!("Not implemented for `ttext` types")
    }

    fn is_right(&self, _: &Self) -> bool {
        unimplemented!("Not implemented for `ttext` types")
    }

    fn is_adjacent(&self, _: &Self) -> bool {
        unimplemented!("Not implemented for `ttext` types")
    }
}

impl_simple_traits_for_temporal!(TText);

impl OrderedTemporal for TText {
    fn min_value(&self) -> Self::Type {
        take_text(unsafe { meos_call!(meos_sys::ttext_min_value(self.inner())) })
    }

    fn max_value(&self) -> Self::Type {
        take_text(unsafe { meos_call!(meos_sys::ttext_max_value(self.inner())) })
    }

    impl_ordered_temporal_functions!(text, to_ctext);
}

impl Temporal for TText {
    type TI = TTextInstant;
    type TS = TTextSequence;
    type TSS = TTextSequenceSet;
    type TBB = TsTzSpan;
    type Enum = TText;
    type TBoolType = TBool;

    impl_always_and_ever_value_equality_functions!(text, to_ctext);
    fn from_inner_as_temporal(inner: *mut meos_sys::Temporal) -> Self {
        factory::<Self>(inner)
    }

    fn inner(&self) -> *const meos_sys::Temporal {
        match self {
            TText::Instant(value) => value.inner(),
            TText::Sequence(value) => value.inner(),
            TText::SequenceSet(value) => value.inner(),
        }
    }

    fn bounding_box(&self) -> Self::TBB {
        self.timespan()
    }

    fn values(&self) -> Vec<Self::Type> {
        let mut count = 0;
        unsafe {
            let values = meos_call!(meos_sys::ttext_values(self.inner(), ptr::addr_of_mut!(count)));
            if values.is_null() {
                return Vec::new();
            }
            // take_text frees each text it reads; `array` frees the array that holds them.
            let array = Owned::new(values);
            std::slice::from_raw_parts(array.as_ptr(), count as usize)
                .iter()
                .map(|v| take_text(*v))
                .collect()
        }
    }

    fn start_value(&self) -> Self::Type {
        take_text(unsafe { meos_call!(meos_sys::ttext_start_value(self.inner())) })
    }

    fn end_value(&self) -> Self::Type {
        take_text(unsafe { meos_call!(meos_sys::ttext_end_value(self.inner())) })
    }

    fn value_at_timestamp<Tz: TimeZone>(&self, timestamp: DateTime<Tz>) -> Option<Self::Type> {
        let mut result: *mut meos_sys::text = ptr::null_mut();
        unsafe {
            let success = meos_call!(meos_sys::ttext_value_at_timestamptz(
                self.inner(),
                to_meos_timestamp(&timestamp),
                true,
                ptr::addr_of_mut!(result),
            ));
            if success {
                Some(take_text(result))
            } else {
                None
            }
        }
    }

    fn at_value(&self, value: &Self::Type) -> Option<Self::Enum> {
        let result = unsafe {
            meos_call!(meos_sys::ttext_at_value(
                self.inner(),
                to_ctext(value).as_ptr()
            ))
        };
        if result.is_null() {
            None
        } else {
            Some(factory::<Self::Enum>(result))
        }
    }
    fn at_values(&self, values: &[Self::Type]) -> Option<Self::Enum> {
        unsafe {
            let set = make_textset(values);
            let result = meos_call!(meos_sys::temporal_at_values(self.inner(), set.as_ptr()));
            if result.is_null() {
                None
            } else {
                Some(factory::<Self::Enum>(result))
            }
        }
    }

    fn minus_value(&self, value: Self::Type) -> Option<Self::Enum> {
        factory_or_none::<Self::Enum>(unsafe {
            meos_call!(meos_sys::ttext_minus_value(
                self.inner(),
                to_ctext(&value).as_ptr()
            ))
        })
    }

    fn minus_values(&self, values: &[Self::Type]) -> Option<Self::Enum> {
        factory_or_none::<Self::Enum>(unsafe {
            let set = make_textset(values);
            meos_call!(meos_sys::temporal_minus_values(self.inner(), set.as_ptr()))
        })
    }

    fn temporal_equal_value(&self, value: &Self::Type) -> Self::TBoolType {
        Self::TBoolType::from_inner_as_temporal(unsafe {
            meos_call!(meos_sys::teq_ttext_text(
                self.inner(),
                to_ctext(value).as_ptr()
            ))
        })
    }

    fn temporal_not_equal_value(&self, value: &Self::Type) -> Self::TBoolType {
        Self::TBoolType::from_inner_as_temporal(unsafe {
            meos_call!(meos_sys::tne_ttext_text(
                self.inner(),
                to_ctext(value).as_ptr()
            ))
        })
    }
}

#[cfg(test)]
#[serial_test::serial]
mod tests {
    use crate::{meos_initialize, meos_initialize_timezone};

    use super::*;

    #[test]
    fn instant_ttext() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let string = "\"text\"@2018-01-01 08:00:00+00";
        let result: TText = string.parse().unwrap();
        assert_eq!(
            format!("{result:?}"),
            format!("Instant({})", string.to_owned())
        );
    }

    #[test]
    fn sequence_ttext() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let string = "[\"text\"@2018-01-01 08:00:00+00]";
        let result: TText = string.parse().unwrap();
        assert_eq!(
            format!("{result:?}"),
            format!("Sequence({})", string.to_owned())
        );
    }

    #[test]
    fn sequence_set_ttext() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let string = "{[\"text\"@2018-01-01 08:00:00+00]}";
        let result: TText = string.parse().unwrap();
        assert_eq!(
            format!("{result:?}"),
            format!("SequenceSet({})", string.to_owned())
        );
    }

    fn day(day: u32) -> chrono::DateTime<chrono::Utc> {
        chrono::Utc.with_ymd_and_hms(2001, 1, day, 0, 0, 0).unwrap()
    }

    #[test]
    fn the_values_of_a_temporal_text_are_read_once() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let ttext: TText = "{\"b\"@2001-01-01, \"a\"@2001-01-02, \"c\"@2001-01-03}"
            .parse()
            .unwrap();
        let mut values = ttext.values();
        values.sort();
        assert_eq!(values, ["a", "b", "c"]);
        assert_eq!(ttext.start_value(), "b");
        assert_eq!(ttext.end_value(), "c");
        assert_eq!(ttext.min_value(), "a");
        assert_eq!(ttext.max_value(), "c");
        assert_eq!(ttext.value_at_timestamp(day(2)), Some("a".to_owned()));
    }

    #[test]
    fn a_temporal_text_compares_with_a_text() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let ttext: TText = "{\"a\"@2001-01-01, \"b\"@2001-01-02}".parse().unwrap();
        let b = || "b".to_owned();
        assert_eq!(ttext.ever_equal_than_value(b()), Some(true));
        assert_eq!(ttext.always_equal_than_value(b()), Some(false));
        assert_eq!(ttext.ever_less_than_value(b()), Some(true));
        assert_eq!(ttext.always_greater_than_value(b()), Some(false));
        assert!(Collection::contains(&ttext, &"a".to_owned()));
        let at_b: TBool = "{f@2001-01-01, t@2001-01-02}".parse().unwrap();
        assert_eq!(ttext.temporal_equal_value(&b()), at_b);
        assert_eq!(ttext.temporal_greater_than_value(&"a".to_owned()), at_b);
    }

    #[test]
    fn a_temporal_text_restricts_to_texts() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let ttext: TText = "{\"a\"@2001-01-01, \"b\"@2001-01-02, \"a\"@2001-01-03}"
            .parse()
            .unwrap();
        let a = || "a".to_owned();
        let at: TText = "{\"a\"@2001-01-01, \"a\"@2001-01-03}".parse().unwrap();
        let minus: TText = "{\"b\"@2001-01-02}".parse().unwrap();
        assert_eq!(ttext.at_value(&a()), Some(at.clone()));
        assert_eq!(ttext.minus_value(a()), Some(minus.clone()));
        assert_eq!(ttext.at_values(&[a()]), Some(at));
        assert_eq!(ttext.minus_values(&[a()]), Some(minus));
    }

    #[test]
    fn a_temporal_text_minus_its_only_value_is_none() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let ttext: TText = "\"a\"@2001-01-01".parse().unwrap();
        assert_eq!(ttext.minus_value("a".to_owned()), None);
        assert_eq!(ttext.minus_values(&["a".to_owned()]), None);
        let instant = TTextInstant::from_value_and_timestamp("a".to_owned(), day(1));
        assert_eq!(instant.minus_value("a".to_owned()), None);
    }

    #[test]
    fn a_temporal_text_is_built_from_a_text() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let instant = TTextInstant::from_value_and_timestamp("a".to_owned(), day(1));
        let expected: TText = "\"a\"@2001-01-01".parse().unwrap();
        assert_eq!(TText::from(instant.clone()), expected);
        let joined: TText = "\"ab\"@2001-01-01".parse().unwrap();
        assert_eq!(TText::from(instant.concatenate_str("b")), joined);
        let span: TsTzSpan = "[2001-01-01, 2001-01-02]".parse().unwrap();
        let sequence = TTextSequence::from_value_and_tstz_span::<chrono::Utc>("a", &span);
        assert_eq!(sequence.start_value(), "a");
    }
}
