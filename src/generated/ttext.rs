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

//! The class of its name; see the module of the generated layer.
// The documentation of each member is the catalog's prose.
#![allow(clippy::doc_markdown)]

use super::{ops, TextSet, TsTzSet, TsTzSpan, TsTzSpanSet};
use crate::{ParseError, TText, TTextInstant, TTextSequence, TTextSequenceSet, Temporal as _};
use chrono::{DateTime, TimeDelta, Utc};

/// The members the catalog gives TText, as methods of each Rust type `$t` of the class.
macro_rules! ttext_members {
    ($t:ty) => {
        impl $t {
            /// Return true if a temporal text is always equal to a text.
            ///
            /// Over each operand type `ops::AEqual` is implemented for.
            #[doc(alias = "always_eq_ttext_text")]
            #[doc(alias = "always_eq_temporal_temporal")]
            pub fn a_equal<O: ops::AEqual<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::a_equal_of(self.inner(), other) }
            }

            /// Return true if a temporal text is always less than or equal to a text.
            ///
            /// Over each operand type `ops::AGreaterEqual` is implemented for.
            #[doc(alias = "always_ge_ttext_text")]
            #[doc(alias = "always_ge_temporal_temporal")]
            pub fn a_greater_equal<O: ops::AGreaterEqual<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::a_greater_equal_of(self.inner(), other) }
            }

            /// Return true if a temporal text is always less than a text.
            ///
            /// Over each operand type `ops::AGreaterThan` is implemented for.
            #[doc(alias = "always_gt_ttext_text")]
            #[doc(alias = "always_gt_temporal_temporal")]
            pub fn a_greater_than<O: ops::AGreaterThan<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::a_greater_than_of(self.inner(), other) }
            }

            /// Return true if a temporal text is always less than or equal to a text.
            ///
            /// Over each operand type `ops::ALessEqual` is implemented for.
            #[doc(alias = "always_le_ttext_text")]
            #[doc(alias = "always_le_temporal_temporal")]
            pub fn a_less_equal<O: ops::ALessEqual<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::a_less_equal_of(self.inner(), other) }
            }

            /// Return true if a temporal text is always less than a text.
            ///
            /// Over each operand type `ops::ALessThan` is implemented for.
            #[doc(alias = "always_lt_ttext_text")]
            #[doc(alias = "always_lt_temporal_temporal")]
            pub fn a_less_than<O: ops::ALessThan<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::a_less_than_of(self.inner(), other) }
            }

            /// Return true if a temporal text is always different from a text.
            ///
            /// Over each operand type `ops::ANotEqual` is implemented for.
            #[doc(alias = "always_ne_ttext_text")]
            #[doc(alias = "always_ne_temporal_temporal")]
            pub fn a_not_equal<O: ops::ANotEqual<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::a_not_equal_of(self.inner(), other) }
            }

            /// Return 1 if a temporal value is always defined in a timestamptz span set, 0 if not, and -1 on error.
            ///
            /// Over each operand type `ops::AOverlaps` is implemented for.
            #[doc(alias = "always_overlaps_temporal_tstzspan")]
            #[doc(alias = "always_overlaps_temporal_tstzspanset")]
            #[doc(alias = "always_overlaps_temporal_temporal")]
            pub fn a_overlaps<O: ops::AOverlaps<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::a_overlaps_of(self.inner(), other) }
            }

            /// Return true if the time span of a temporal value and a timestamptz span are adjacent.
            ///
            /// Over each operand type `ops::Adjacent` is implemented for.
            #[doc(alias = "adjacent_temporal_temporal")]
            #[doc(alias = "adjacent_temporal_tstzspan")]
            #[doc(alias = "adjacent_temporal_tstzspanset")]
            pub fn adjacent<O: ops::Adjacent<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::adjacent_of(self.inner(), other) }
            }

            /// Return true if a temporal value is after a timestamptz span.
            ///
            /// Over each operand type `ops::After` is implemented for.
            #[doc(alias = "after_temporal_temporal")]
            #[doc(alias = "after_temporal_tstzspan")]
            #[doc(alias = "after_temporal_tstzspanset")]
            pub fn after<O: ops::After<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::after_of(self.inner(), other) }
            }

            /// Restrict a temporal value to the instants after or equal a timestamptz.
            #[doc(alias = "temporal_after_timestamptz")]
            pub fn after_timestamptz(
                &self,
                t: DateTime<Utc>,
                strict: impl Into<bool>,
            ) -> Option<TText> {
                crate::factory_or_none::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_after_timestamptz(
                        self.inner(),
                        crate::utils::to_meos_timestamp(&t),
                        strict.into()
                    ))
                })
            }

            /// Return true if a temporal text is always equal to a text.
            ///
            /// Over each operand type `ops::AlwaysEqual` is implemented for.
            #[doc(alias = "always_eq_ttext_text")]
            #[doc(alias = "always_eq_temporal_temporal")]
            pub fn always_equal<O: ops::AlwaysEqual<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::always_equal_of(self.inner(), other) }
            }

            /// Return true if a temporal text is always less than or equal to a text.
            ///
            /// Over each operand type `ops::AlwaysGreaterEqual` is implemented for.
            #[doc(alias = "always_ge_ttext_text")]
            #[doc(alias = "always_ge_temporal_temporal")]
            pub fn always_greater_equal<O: ops::AlwaysGreaterEqual<TText>>(
                &self,
                other: O,
            ) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::always_greater_equal_of(self.inner(), other) }
            }

            /// Return true if a temporal text is always less than a text.
            ///
            /// Over each operand type `ops::AlwaysGreaterThan` is implemented for.
            #[doc(alias = "always_gt_ttext_text")]
            #[doc(alias = "always_gt_temporal_temporal")]
            pub fn always_greater_than<O: ops::AlwaysGreaterThan<TText>>(
                &self,
                other: O,
            ) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::always_greater_than_of(self.inner(), other) }
            }

            /// Return true if a temporal text is always less than or equal to a text.
            ///
            /// Over each operand type `ops::AlwaysLessEqual` is implemented for.
            #[doc(alias = "always_le_ttext_text")]
            #[doc(alias = "always_le_temporal_temporal")]
            pub fn always_less_equal<O: ops::AlwaysLessEqual<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::always_less_equal_of(self.inner(), other) }
            }

            /// Return true if a temporal text is always less than a text.
            ///
            /// Over each operand type `ops::AlwaysLessThan` is implemented for.
            #[doc(alias = "always_lt_ttext_text")]
            #[doc(alias = "always_lt_temporal_temporal")]
            pub fn always_less_than<O: ops::AlwaysLessThan<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::always_less_than_of(self.inner(), other) }
            }

            /// Return true if a temporal text is always different from a text.
            ///
            /// Over each operand type `ops::AlwaysNotEqual` is implemented for.
            #[doc(alias = "always_ne_ttext_text")]
            #[doc(alias = "always_ne_temporal_temporal")]
            pub fn always_not_equal<O: ops::AlwaysNotEqual<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::always_not_equal_of(self.inner(), other) }
            }

            /// Return 1 if a temporal value is always defined in a timestamptz span set, 0 if not, and -1 on error.
            ///
            /// Over each operand type `ops::AlwaysOverlaps` is implemented for.
            #[doc(alias = "always_overlaps_temporal_tstzspan")]
            #[doc(alias = "always_overlaps_temporal_tstzspanset")]
            #[doc(alias = "always_overlaps_temporal_temporal")]
            pub fn always_overlaps<O: ops::AlwaysOverlaps<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::always_overlaps_of(self.inner(), other) }
            }

            /// Return the Well-Known Binary (WKB) representation of a temporal value.
            #[doc(alias = "temporal_as_wkb")]
            pub fn as_binary(&self, variant: impl Into<u8>) -> Vec<u8> {
                let mut size_out: usize = 0;
                let result = unsafe {
                    meos_call!(meos_sys::temporal_as_wkb(
                        self.inner(),
                        variant.into(),
                        &raw mut size_out
                    ))
                };
                unsafe { crate::utils::take_meos_bytes(result, size_out) }
            }

            /// Return the Well-Known Text (WKT) representation of a temporal value, the output of every temporal type, as #temporal_as_wkb writes its Well-Known Binary.
            #[doc(alias = "temporal_out")]
            pub fn as_text(&self) -> String {
                let mut size_out: usize = 0;
                let result = unsafe {
                    meos_call!(meos_sys::temporal_out(self.inner(), 15, &raw mut size_out))
                };
                unsafe { crate::utils::take_meos_string(result, size_out) }
                    .expect("MEOS writes its text as UTF-8")
            }

            /// Return a temporal value transformed to a temporal instant.
            #[doc(alias = "temporal_as_tinstant")]
            pub fn as_tinstant(&self) -> TTextInstant {
                <TTextInstant as crate::TInstant>::from_inner(unsafe {
                    meos_call!(meos_sys::temporal_as_tinstant(self.inner()))
                })
            }

            /// Return a temporal value transformed to a temporal sequence.
            #[doc(alias = "temporal_as_tsequence")]
            pub fn as_tsequence(&self, interp: &str) -> TTextSequence {
                let interp = std::ffi::CString::new(interp).expect("a C string holds no NUL");
                <TTextSequence as crate::TSequence>::from_inner(unsafe {
                    meos_call!(meos_sys::temporal_as_tsequence(
                        self.inner(),
                        meos_sys::interptype_from_string(interp.as_ptr())
                    ))
                })
            }

            /// Return a temporal value transformed to a temporal sequence set.
            #[doc(alias = "temporal_as_tsequenceset")]
            pub fn as_tsequenceset(&self) -> TTextSequenceSet {
                <TTextSequenceSet as crate::TSequenceSet>::from_inner(unsafe {
                    meos_call!(meos_sys::temporal_as_tsequenceset(
                        self.inner(),
                        meos_sys::INTERP_NONE
                    ))
                })
            }

            /// Return a temporal value restricted to a timestamptz.
            #[doc(alias = "temporal_at_timestamptz")]
            pub fn at_timestamptz(&self, t: DateTime<Utc>) -> Option<TText> {
                crate::factory_or_none::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_at_timestamptz(
                        self.inner(),
                        crate::utils::to_meos_timestamp(&t)
                    ))
                })
            }

            /// Return a temporal value restricted to a timestamptz set.
            #[doc(alias = "temporal_at_tstzset")]
            pub fn at_tstzset(&self, s: &TsTzSet) -> Option<TText> {
                crate::factory_or_none::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_at_tstzset(self.inner(), s.inner()))
                })
            }

            /// Return a temporal value restricted to a timestamptz span.
            #[doc(alias = "temporal_at_tstzspan")]
            pub fn at_tstzspan(&self, s: &TsTzSpan) -> Option<TText> {
                crate::factory_or_none::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_at_tstzspan(self.inner(), s.inner()))
                })
            }

            /// Return a temporal value restricted to a timestamptz span set.
            #[doc(alias = "temporal_at_tstzspanset")]
            pub fn at_tstzspanset(&self, ss: &TsTzSpanSet) -> Option<TText> {
                crate::factory_or_none::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_at_tstzspanset(self.inner(), ss.inner()))
                })
            }

            /// Return true if a temporal value is before a timestamptz span.
            ///
            /// Over each operand type `ops::Before` is implemented for.
            #[doc(alias = "before_temporal_temporal")]
            #[doc(alias = "before_temporal_tstzspan")]
            #[doc(alias = "before_temporal_tstzspanset")]
            pub fn before<O: ops::Before<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::before_of(self.inner(), other) }
            }

            /// Restrict a temporal value to the instants before or equal a timestamptz.
            #[doc(alias = "temporal_before_timestamptz")]
            pub fn before_timestamptz(
                &self,
                t: DateTime<Utc>,
                strict: impl Into<bool>,
            ) -> Option<TText> {
                crate::factory_or_none::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_before_timestamptz(
                        self.inner(),
                        crate::utils::to_meos_timestamp(&t),
                        strict.into()
                    ))
                })
            }

            /// Return true if the time span of a temporal value is contained in a timestamptz span.
            ///
            /// Over each operand type `ops::Contained` is implemented for.
            #[doc(alias = "contained_temporal_temporal")]
            #[doc(alias = "contained_temporal_tstzspan")]
            #[doc(alias = "contained_temporal_tstzspanset")]
            pub fn contained<O: ops::Contained<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::contained_of(self.inner(), other) }
            }

            /// Delete a timestamp from a temporal value.
            #[doc(alias = "temporal_delete_timestamptz")]
            pub fn delete_timestamptz(
                &self,
                t: DateTime<Utc>,
                connect: impl Into<bool>,
            ) -> Option<TText> {
                crate::factory_or_none::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_delete_timestamptz(
                        self.inner(),
                        crate::utils::to_meos_timestamp(&t),
                        connect.into()
                    ))
                })
            }

            /// Delete a timestamp set from a temporal value connecting the instants before and after the given timestamp, if any.
            #[doc(alias = "temporal_delete_tstzset")]
            pub fn delete_tstzset(&self, s: &TsTzSet, connect: impl Into<bool>) -> Option<TText> {
                crate::factory_or_none::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_delete_tstzset(
                        self.inner(),
                        s.inner(),
                        connect.into()
                    ))
                })
            }

            /// Delete a timestamptz span from a temporal value.
            #[doc(alias = "temporal_delete_tstzspan")]
            pub fn delete_tstzspan(&self, s: &TsTzSpan, connect: impl Into<bool>) -> Option<TText> {
                crate::factory_or_none::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_delete_tstzspan(
                        self.inner(),
                        s.inner(),
                        connect.into()
                    ))
                })
            }

            /// Delete a timestamptz span set from a temporal value.
            #[doc(alias = "temporal_delete_tstzspanset")]
            pub fn delete_tstzspanset(
                &self,
                ss: &TsTzSpanSet,
                connect: impl Into<bool>,
            ) -> Option<TText> {
                crate::factory_or_none::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_delete_tstzspanset(
                        self.inner(),
                        ss.inner(),
                        connect.into()
                    ))
                })
            }

            /// Return the derivative of a temporal value.
            #[doc(alias = "temporal_derivative")]
            pub fn derivative(&self) -> Option<TText> {
                crate::factory_or_none::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_derivative(self.inner()))
                })
            }

            /// Return a temporal float/point simplified using the Douglas-Peucker line simplification algorithm.
            #[doc(alias = "temporal_douglas_peucker_simplify")]
            pub fn douglas_peucker_simplify(
                &self,
                dist: impl Into<f64>,
                syncdist: impl Into<bool>,
            ) -> TText {
                crate::factory::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_douglas_peucker_simplify(
                        self.inner(),
                        dist.into(),
                        syncdist.into()
                    ))
                })
            }

            /// Return true if a temporal text is ever equal to a text.
            ///
            /// Over each operand type `ops::EEqual` is implemented for.
            #[doc(alias = "ever_eq_ttext_text")]
            #[doc(alias = "ever_eq_temporal_temporal")]
            pub fn e_equal<O: ops::EEqual<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::e_equal_of(self.inner(), other) }
            }

            /// Return true if a temporal text is ever less than or equal to a text.
            ///
            /// Over each operand type `ops::EGreaterEqual` is implemented for.
            #[doc(alias = "ever_ge_ttext_text")]
            #[doc(alias = "ever_ge_temporal_temporal")]
            pub fn e_greater_equal<O: ops::EGreaterEqual<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::e_greater_equal_of(self.inner(), other) }
            }

            /// Return true if a temporal text is ever less than a text.
            ///
            /// Over each operand type `ops::EGreaterThan` is implemented for.
            #[doc(alias = "ever_gt_ttext_text")]
            #[doc(alias = "ever_gt_temporal_temporal")]
            pub fn e_greater_than<O: ops::EGreaterThan<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::e_greater_than_of(self.inner(), other) }
            }

            /// Return true if a temporal text is ever less than or equal to a text.
            ///
            /// Over each operand type `ops::ELessEqual` is implemented for.
            #[doc(alias = "ever_le_ttext_text")]
            #[doc(alias = "ever_le_temporal_temporal")]
            pub fn e_less_equal<O: ops::ELessEqual<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::e_less_equal_of(self.inner(), other) }
            }

            /// Return true if a temporal text is ever less than a text.
            ///
            /// Over each operand type `ops::ELessThan` is implemented for.
            #[doc(alias = "ever_lt_ttext_text")]
            #[doc(alias = "ever_lt_temporal_temporal")]
            pub fn e_less_than<O: ops::ELessThan<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::e_less_than_of(self.inner(), other) }
            }

            /// Return true if a temporal text is ever different from a text.
            ///
            /// Over each operand type `ops::ENotEqual` is implemented for.
            #[doc(alias = "ever_ne_ttext_text")]
            #[doc(alias = "ever_ne_temporal_temporal")]
            pub fn e_not_equal<O: ops::ENotEqual<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::e_not_equal_of(self.inner(), other) }
            }

            /// Return 1 if a temporal value is ever defined in a timestamptz span set, 0 if not, and -1 on error.
            ///
            /// Over each operand type `ops::EOverlaps` is implemented for.
            #[doc(alias = "ever_overlaps_temporal_tstzspan")]
            #[doc(alias = "ever_overlaps_temporal_tstzspanset")]
            #[doc(alias = "ever_overlaps_temporal_temporal")]
            pub fn e_overlaps<O: ops::EOverlaps<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::e_overlaps_of(self.inner(), other) }
            }

            /// Return a copy of the end sequence of a temporal sequence (set).
            #[doc(alias = "temporal_end_sequence")]
            pub fn end_sequence(&self) -> TTextSequence {
                <TTextSequence as crate::TSequence>::from_inner(unsafe {
                    meos_call!(meos_sys::temporal_end_sequence(self.inner()))
                })
            }

            /// Return the end timestamptz of a temporal value.
            #[doc(alias = "temporal_end_timestamptz")]
            pub fn end_timestamptz(&self) -> DateTime<Utc> {
                crate::utils::from_meos_timestamp(unsafe {
                    meos_call!(meos_sys::temporal_end_timestamptz(self.inner()))
                })
            }

            /// Return true if a temporal text is ever equal to a text.
            ///
            /// Over each operand type `ops::EverEqual` is implemented for.
            #[doc(alias = "ever_eq_ttext_text")]
            #[doc(alias = "ever_eq_temporal_temporal")]
            pub fn ever_equal<O: ops::EverEqual<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::ever_equal_of(self.inner(), other) }
            }

            /// Return true if a temporal text is ever less than or equal to a text.
            ///
            /// Over each operand type `ops::EverGreaterEqual` is implemented for.
            #[doc(alias = "ever_ge_ttext_text")]
            #[doc(alias = "ever_ge_temporal_temporal")]
            pub fn ever_greater_equal<O: ops::EverGreaterEqual<TText>>(
                &self,
                other: O,
            ) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::ever_greater_equal_of(self.inner(), other) }
            }

            /// Return true if a temporal text is ever less than a text.
            ///
            /// Over each operand type `ops::EverGreaterThan` is implemented for.
            #[doc(alias = "ever_gt_ttext_text")]
            #[doc(alias = "ever_gt_temporal_temporal")]
            pub fn ever_greater_than<O: ops::EverGreaterThan<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::ever_greater_than_of(self.inner(), other) }
            }

            /// Return true if a temporal text is ever less than or equal to a text.
            ///
            /// Over each operand type `ops::EverLessEqual` is implemented for.
            #[doc(alias = "ever_le_ttext_text")]
            #[doc(alias = "ever_le_temporal_temporal")]
            pub fn ever_less_equal<O: ops::EverLessEqual<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::ever_less_equal_of(self.inner(), other) }
            }

            /// Return true if a temporal text is ever less than a text.
            ///
            /// Over each operand type `ops::EverLessThan` is implemented for.
            #[doc(alias = "ever_lt_ttext_text")]
            #[doc(alias = "ever_lt_temporal_temporal")]
            pub fn ever_less_than<O: ops::EverLessThan<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::ever_less_than_of(self.inner(), other) }
            }

            /// Return true if a temporal text is ever different from a text.
            ///
            /// Over each operand type `ops::EverNotEqual` is implemented for.
            #[doc(alias = "ever_ne_ttext_text")]
            #[doc(alias = "ever_ne_temporal_temporal")]
            pub fn ever_not_equal<O: ops::EverNotEqual<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::ever_not_equal_of(self.inner(), other) }
            }

            /// Return 1 if a temporal value is ever defined in a timestamptz span set, 0 if not, and -1 on error.
            ///
            /// Over each operand type `ops::EverOverlaps` is implemented for.
            #[doc(alias = "ever_overlaps_temporal_tstzspan")]
            #[doc(alias = "ever_overlaps_temporal_tstzspanset")]
            #[doc(alias = "ever_overlaps_temporal_temporal")]
            pub fn ever_overlaps<O: ops::EverOverlaps<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::ever_overlaps_of(self.inner(), other) }
            }

            /// EKF-based outlier filtering for temporal floats/points.
            #[doc(alias = "temporal_extended_kalman_filter")]
            pub fn extended_kalman_filter(
                &self,
                gate: impl Into<f64>,
                q: impl Into<f64>,
                variance: impl Into<f64>,
                to_drop: impl Into<bool>,
            ) -> TText {
                crate::factory::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_extended_kalman_filter(
                        self.inner(),
                        gate.into(),
                        q.into(),
                        variance.into(),
                        to_drop.into()
                    ))
                })
            }

            /// Return a temporal value from its Well-Known Binary (WKB) representation.
            #[doc(alias = "temporal_from_wkb")]
            pub fn from_binary(wkb: &[u8]) -> Result<TText, ParseError> {
                crate::read_with(|| unsafe { meos_sys::temporal_from_wkb(wkb.as_ptr(), wkb.len()) })
                    .map(|result| crate::factory::<TText>(result))
            }

            /// Return a temporal text from its Well-Known Text (WKT) representation.
            #[doc(alias = "ttext_in")]
            pub fn from_text(str: &str) -> Result<TText, ParseError> {
                crate::read_text(str, |text| unsafe { meos_sys::ttext_in(text) })
                    .map(|result| crate::factory::<TText>(result))
            }

            /// Return the 64-bit hash value of a temporal value using a seed.
            #[doc(alias = "temporal_hash_extended")]
            pub fn hash_extended(&self, seed: impl Into<u64>) -> u64 {
                unsafe { meos_call!(meos_sys::temporal_hash_extended(self.inner(), seed.into())) }
            }

            /// Return a temporal text transformed to initcap.
            #[doc(alias = "ttext_initcap")]
            pub fn initcap(&self) -> TText {
                crate::factory::<TText>(unsafe {
                    meos_call!(meos_sys::ttext_initcap(self.inner()))
                })
            }

            /// Return a temporal text transformed to lowercase.
            #[doc(alias = "ttext_lower")]
            pub fn lower(&self) -> TText {
                crate::factory::<TText>(unsafe { meos_call!(meos_sys::ttext_lower(self.inner())) })
            }

            /// Return true if the start instant of a temporal value is inclusive.
            #[doc(alias = "temporal_lower_inc")]
            pub fn lower_inc(&self) -> bool {
                unsafe { meos_call!(meos_sys::temporal_lower_inc(self.inner())) }
            }

            /// Return a temporal float/point simplified using a single-pass Douglas-Peucker line simplification algorithm.
            #[doc(alias = "temporal_max_dist_simplify")]
            pub fn max_dist_simplify(
                &self,
                dist: impl Into<f64>,
                syncdist: impl Into<bool>,
            ) -> TText {
                crate::factory::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_max_dist_simplify(
                        self.inner(),
                        dist.into(),
                        syncdist.into()
                    ))
                })
            }

            /// Return the size in bytes of a temporal value.
            #[doc(alias = "temporal_mem_size")]
            pub fn mem_size(&self) -> i32 {
                unsafe { meos_call!(meos_sys::temporal_mem_size(self.inner())) }
            }

            /// Merge two temporal values.
            #[doc(alias = "temporal_merge")]
            pub fn merge(&self, temp2: &impl crate::Temporal<Enum = TText>) -> Option<TText> {
                crate::factory_or_none::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_merge(self.inner(), temp2.inner()))
                })
            }

            /// Return an array of spans obtained by merging the boxes of the consecutive instants or segments of a temporal value, each time the consecutive pair whose union adds the least size to theirs, until a box holds on average a number of them.
            #[doc(alias = "temporal_merge_each_n_spans")]
            pub fn merge_each_n_spans(&self, elem_count: impl Into<i32>) -> Vec<TsTzSpan> {
                let mut count: i32 = 0;
                TsTzSpan::from_block(
                    unsafe {
                        meos_call!(meos_sys::temporal_merge_each_n_spans(
                            self.inner(),
                            elem_count.into(),
                            &raw mut count
                        ))
                    },
                    count,
                )
            }

            /// Return an array of N spans obtained by merging the boxes of the consecutive instants or segments of a temporal value, each time the consecutive pair whose union adds the least size to theirs.
            #[doc(alias = "temporal_merge_n_spans")]
            pub fn merge_n_spans(&self, span_count: impl Into<i32>) -> Vec<TsTzSpan> {
                let mut count: i32 = 0;
                TsTzSpan::from_block(
                    unsafe {
                        meos_call!(meos_sys::temporal_merge_n_spans(
                            self.inner(),
                            span_count.into(),
                            &raw mut count
                        ))
                    },
                    count,
                )
            }

            /// Return an array of spans obtained by merging the boxes of the consecutive instants or segments of a temporal value into those a query of the extents of a query box is expected to read least.
            #[doc(alias = "temporal_merge_query_spans")]
            pub fn merge_query_spans(&self, query: &TsTzSpan) -> Vec<TsTzSpan> {
                let mut count: i32 = 0;
                TsTzSpan::from_block(
                    unsafe {
                        meos_call!(meos_sys::temporal_merge_query_spans(
                            self.inner(),
                            query.inner(),
                            &raw mut count
                        ))
                    },
                    count,
                )
            }

            /// Return a temporal float/point sequence simplified ensuring that consecutive values are at least a given distance apart.
            #[doc(alias = "temporal_min_dist_simplify")]
            pub fn min_dist_simplify(&self, dist: impl Into<f64>) -> TText {
                crate::factory::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_min_dist_simplify(
                        self.inner(),
                        dist.into()
                    ))
                })
            }

            /// Return a temporal float/point sequence simplified ensuring that consecutive values are at least a certain time interval apart.
            #[doc(alias = "temporal_min_time_delta_simplify")]
            pub fn min_time_delta_simplify(&self, mint: TimeDelta) -> TText {
                let mint = crate::utils::create_interval(mint);
                crate::factory::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_min_time_delta_simplify(
                        self.inner(),
                        &raw const mint
                    ))
                })
            }

            /// Return a temporal value restricted to the complement of a timestamptz.
            #[doc(alias = "temporal_minus_timestamptz")]
            pub fn minus_timestamptz(&self, t: DateTime<Utc>) -> Option<TText> {
                crate::factory_or_none::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_minus_timestamptz(
                        self.inner(),
                        crate::utils::to_meos_timestamp(&t)
                    ))
                })
            }

            /// Return a temporal value restricted to the complement of a timestamptz set.
            #[doc(alias = "temporal_minus_tstzset")]
            pub fn minus_tstzset(&self, s: &TsTzSet) -> Option<TText> {
                crate::factory_or_none::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_minus_tstzset(self.inner(), s.inner()))
                })
            }

            /// Return a temporal value restricted to the complement of a timestamptz span.
            #[doc(alias = "temporal_minus_tstzspan")]
            pub fn minus_tstzspan(&self, s: &TsTzSpan) -> Option<TText> {
                crate::factory_or_none::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_minus_tstzspan(self.inner(), s.inner()))
                })
            }

            /// Return a temporal value restricted to the complement of a timestamptz span set.
            #[doc(alias = "temporal_minus_tstzspanset")]
            pub fn minus_tstzspanset(&self, ss: &TsTzSpanSet) -> Option<TText> {
                crate::factory_or_none::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_minus_tstzspanset(
                        self.inner(),
                        ss.inner()
                    ))
                })
            }

            /// Return the number of sequences of a temporal sequence (set).
            #[doc(alias = "temporal_num_sequences")]
            pub fn num_sequences(&self) -> i32 {
                unsafe { meos_call!(meos_sys::temporal_num_sequences(self.inner())) }
            }

            /// Return the occurrence of a temporal value at an origin.
            #[doc(alias = "temporal_occurrence")]
            pub fn occurrence(&self, reference: DateTime<Utc>, origin: DateTime<Utc>) -> TText {
                crate::factory::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_occurrence(
                        self.inner(),
                        crate::utils::to_meos_timestamp(&reference),
                        crate::utils::to_meos_timestamp(&origin)
                    ))
                })
            }

            /// Return the origins at which the occurrence of a temporal value meets a period.
            #[doc(alias = "temporal_occurrence_origins")]
            pub fn occurrence_origins(
                &self,
                reference: DateTime<Utc>,
                origins: &TsTzSet,
                s: &TsTzSpan,
            ) -> Option<TsTzSet> {
                TsTzSet::from_nullable(unsafe {
                    meos_call!(meos_sys::temporal_occurrence_origins(
                        self.inner(),
                        crate::utils::to_meos_timestamp(&reference),
                        origins.inner(),
                        s.inner()
                    ))
                })
            }

            /// Return true if a temporal value is not before a timestamptz span.
            ///
            /// Over each operand type `ops::Overafter` is implemented for.
            #[doc(alias = "overafter_temporal_temporal")]
            #[doc(alias = "overafter_temporal_tstzspan")]
            #[doc(alias = "overafter_temporal_tstzspanset")]
            pub fn overafter<O: ops::Overafter<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::overafter_of(self.inner(), other) }
            }

            /// Return true if a temporal value is not after a timestamptz span.
            ///
            /// Over each operand type `ops::Overbefore` is implemented for.
            #[doc(alias = "overbefore_temporal_temporal")]
            #[doc(alias = "overbefore_temporal_tstzspan")]
            #[doc(alias = "overbefore_temporal_tstzspanset")]
            pub fn overbefore<O: ops::Overbefore<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::overbefore_of(self.inner(), other) }
            }

            /// Return a temporal value with the instants a reachability walk keeps.
            #[doc(alias = "temporal_reachability_filter")]
            pub fn reachability_filter(&self, maxspeed: impl Into<f64>) -> Option<TText> {
                crate::factory_or_none::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_reachability_filter(
                        self.inner(),
                        maxspeed.into()
                    ))
                })
            }

            /// Return a temporal value rounded to a given number of decimal places.
            #[doc(alias = "temporal_round")]
            pub fn round(&self, maxdd: impl Into<i32>) -> TText {
                crate::factory::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_round(self.inner(), maxdd.into()))
                })
            }

            /// Return true if the time span of a temporal value and a timestamptz span are equal.
            ///
            /// Over each operand type `ops::Same` is implemented for.
            #[doc(alias = "same_temporal_temporal")]
            #[doc(alias = "same_temporal_tstzspan")]
            #[doc(alias = "same_temporal_tstzspanset")]
            pub fn same<O: ops::Same<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::same_of(self.inner(), other) }
            }

            /// Return the segments that have at most a given duration.
            #[doc(alias = "temporal_segment_max_duration")]
            pub fn segment_max_duration(
                &self,
                duration: TimeDelta,
                strict: impl Into<bool>,
            ) -> Option<TTextSequenceSet> {
                let duration = crate::utils::create_interval(duration);
                Some(unsafe {
                    meos_call!(meos_sys::temporal_segment_max_duration(
                        self.inner(),
                        &raw const duration,
                        strict.into()
                    ))
                })
                .filter(|p| !p.is_null())
                .map(<TTextSequenceSet as crate::TSequenceSet>::from_inner)
            }

            /// Return the segments that have at least a given duration.
            #[doc(alias = "temporal_segment_min_duration")]
            pub fn segment_min_duration(
                &self,
                duration: TimeDelta,
                strict: impl Into<bool>,
            ) -> Option<TTextSequenceSet> {
                let duration = crate::utils::create_interval(duration);
                Some(unsafe {
                    meos_call!(meos_sys::temporal_segment_min_duration(
                        self.inner(),
                        &raw const duration,
                        strict.into()
                    ))
                })
                .filter(|p| !p.is_null())
                .map(<TTextSequenceSet as crate::TSequenceSet>::from_inner)
            }

            /// Return a copy of the n-th sequence of a temporal sequence (set).
            #[doc(alias = "temporal_sequence_n")]
            pub fn sequence_n(&self, i: impl Into<i32>) -> Option<TTextSequence> {
                Some(unsafe { meos_call!(meos_sys::temporal_sequence_n(self.inner(), i.into())) })
                    .filter(|p| !p.is_null())
                    .map(<TTextSequence as crate::TSequence>::from_inner)
            }

            /// Return an array of copies of the sequences of a temporal sequence (set).
            #[doc(alias = "temporal_sequences")]
            pub fn sequences(&self) -> Vec<TTextSequence> {
                let mut count: i32 = 0;
                let result = unsafe {
                    meos_call!(meos_sys::temporal_sequences(self.inner(), &raw mut count))
                };
                unsafe { crate::utils::take_meos_array(result, count) }
                    .into_iter()
                    .map(<TTextSequence as crate::TSequence>::from_inner)
                    .collect()
            }

            /// Return a temporal value transformed to an interpolation.
            #[doc(alias = "temporal_set_interp")]
            pub fn set_interp(&self, interp: &str) -> TText {
                let interp = std::ffi::CString::new(interp).expect("a C string holds no NUL");
                crate::factory::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_set_interp(
                        self.inner(),
                        meos_sys::interptype_from_string(interp.as_ptr())
                    ))
                })
            }

            /// Return the sort key of a temporal value.
            #[doc(alias = "temporal_sortkey")]
            pub fn sortkey(&self) -> Vec<u8> {
                let mut size_out: usize = 0;
                let result = unsafe {
                    meos_call!(meos_sys::temporal_sortkey(self.inner(), &raw mut size_out))
                };
                unsafe { crate::utils::take_meos_bytes(result, size_out) }
            }

            /// Return an array of spans from the instants or segments of a temporal value.
            #[doc(alias = "temporal_spans")]
            pub fn spans(&self) -> Vec<TsTzSpan> {
                let mut count: i32 = 0;
                TsTzSpan::from_block(
                    unsafe { meos_call!(meos_sys::temporal_spans(self.inner(), &raw mut count)) },
                    count,
                )
            }

            /// Return an array of spans obtained by merging consecutive instants or segments of a temporal value.
            #[doc(alias = "temporal_split_each_n_spans")]
            pub fn split_each_n_spans(&self, elem_count: impl Into<i32>) -> Vec<TsTzSpan> {
                let mut count: i32 = 0;
                TsTzSpan::from_block(
                    unsafe {
                        meos_call!(meos_sys::temporal_split_each_n_spans(
                            self.inner(),
                            elem_count.into(),
                            &raw mut count
                        ))
                    },
                    count,
                )
            }

            /// Return an array of N spans obtained by merging consecutive instants or segments of a temporal value.
            #[doc(alias = "temporal_split_n_spans")]
            pub fn split_n_spans(&self, span_count: impl Into<i32>) -> Vec<TsTzSpan> {
                let mut count: i32 = 0;
                TsTzSpan::from_block(
                    unsafe {
                        meos_call!(meos_sys::temporal_split_n_spans(
                            self.inner(),
                            span_count.into(),
                            &raw mut count
                        ))
                    },
                    count,
                )
            }

            /// Return a copy of the start sequence of a temporal sequence (set).
            #[doc(alias = "temporal_start_sequence")]
            pub fn start_sequence(&self) -> TTextSequence {
                <TTextSequence as crate::TSequence>::from_inner(unsafe {
                    meos_call!(meos_sys::temporal_start_sequence(self.inner()))
                })
            }

            /// Return the start timestamptz of a temporal value.
            #[doc(alias = "temporal_start_timestamptz")]
            pub fn start_timestamptz(&self) -> DateTime<Utc> {
                crate::utils::from_meos_timestamp(unsafe {
                    meos_call!(meos_sys::temporal_start_timestamptz(self.inner()))
                })
            }

            /// Return the concatenation of a temporal text and a text.
            ///
            /// Over each operand type `ops::TConcat` is implemented for.
            #[doc(alias = "textcat_ttext_text")]
            #[doc(alias = "textcat_ttext_ttext")]
            pub fn t_concat<O: ops::TConcat<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::t_concat_of(self.inner(), other) }
            }

            /// Return the temporal equality of a temporal text and a text.
            ///
            /// Over each operand type `ops::TEqual` is implemented for.
            #[doc(alias = "teq_ttext_text")]
            #[doc(alias = "teq_temporal_temporal")]
            pub fn t_equal<O: ops::TEqual<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::t_equal_of(self.inner(), other) }
            }

            /// Return the temporal greater than or equal to of a temporal text and a text.
            ///
            /// Over each operand type `ops::TGreaterEqual` is implemented for.
            #[doc(alias = "tge_ttext_text")]
            #[doc(alias = "tge_temporal_temporal")]
            pub fn t_greater_equal<O: ops::TGreaterEqual<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::t_greater_equal_of(self.inner(), other) }
            }

            /// Return the temporal greater than of a temporal text and a text.
            ///
            /// Over each operand type `ops::TGreaterThan` is implemented for.
            #[doc(alias = "tgt_ttext_text")]
            #[doc(alias = "tgt_temporal_temporal")]
            pub fn t_greater_than<O: ops::TGreaterThan<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::t_greater_than_of(self.inner(), other) }
            }

            /// Return the temporal less than or equal to of a temporal text and a text.
            ///
            /// Over each operand type `ops::TLessEqual` is implemented for.
            #[doc(alias = "tle_ttext_text")]
            #[doc(alias = "tle_temporal_temporal")]
            pub fn t_less_equal<O: ops::TLessEqual<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::t_less_equal_of(self.inner(), other) }
            }

            /// Return the temporal less than of a temporal text and a text.
            ///
            /// Over each operand type `ops::TLessThan` is implemented for.
            #[doc(alias = "tlt_ttext_text")]
            #[doc(alias = "tlt_temporal_temporal")]
            pub fn t_less_than<O: ops::TLessThan<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::t_less_than_of(self.inner(), other) }
            }

            /// Return the temporal inequality of a temporal text and a text.
            ///
            /// Over each operand type `ops::TNotEqual` is implemented for.
            #[doc(alias = "tne_ttext_text")]
            #[doc(alias = "tne_temporal_temporal")]
            pub fn t_not_equal<O: ops::TNotEqual<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::t_not_equal_of(self.inner(), other) }
            }

            /// Return the temporal equality of a temporal text and a text.
            ///
            /// Over each operand type `ops::TemporalEqual` is implemented for.
            #[doc(alias = "teq_ttext_text")]
            #[doc(alias = "teq_temporal_temporal")]
            pub fn temporal_equal<O: ops::TemporalEqual<TText>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::temporal_equal_of(self.inner(), other) }
            }

            /// Return the temporal greater than or equal to of a temporal text and a text.
            ///
            /// Over each operand type `ops::TemporalGreaterEqual` is implemented for.
            #[doc(alias = "tge_ttext_text")]
            #[doc(alias = "tge_temporal_temporal")]
            pub fn temporal_greater_equal<O: ops::TemporalGreaterEqual<TText>>(
                &self,
                other: O,
            ) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::temporal_greater_equal_of(self.inner(), other) }
            }

            /// Return the temporal greater than of a temporal text and a text.
            ///
            /// Over each operand type `ops::TemporalGreaterThan` is implemented for.
            #[doc(alias = "tgt_ttext_text")]
            #[doc(alias = "tgt_temporal_temporal")]
            pub fn temporal_greater_than<O: ops::TemporalGreaterThan<TText>>(
                &self,
                other: O,
            ) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::temporal_greater_than_of(self.inner(), other) }
            }

            /// Return the temporal less than or equal to of a temporal text and a text.
            ///
            /// Over each operand type `ops::TemporalLessEqual` is implemented for.
            #[doc(alias = "tle_ttext_text")]
            #[doc(alias = "tle_temporal_temporal")]
            pub fn temporal_less_equal<O: ops::TemporalLessEqual<TText>>(
                &self,
                other: O,
            ) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::temporal_less_equal_of(self.inner(), other) }
            }

            /// Return the temporal less than of a temporal text and a text.
            ///
            /// Over each operand type `ops::TemporalLessThan` is implemented for.
            #[doc(alias = "tlt_ttext_text")]
            #[doc(alias = "tlt_temporal_temporal")]
            pub fn temporal_less_than<O: ops::TemporalLessThan<TText>>(
                &self,
                other: O,
            ) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::temporal_less_than_of(self.inner(), other) }
            }

            /// Return the temporal inequality of a temporal text and a text.
            ///
            /// Over each operand type `ops::TemporalNotEqual` is implemented for.
            #[doc(alias = "tne_ttext_text")]
            #[doc(alias = "tne_temporal_temporal")]
            pub fn temporal_not_equal<O: ops::TemporalNotEqual<TText>>(
                &self,
                other: O,
            ) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::temporal_not_equal_of(self.inner(), other) }
            }

            /// Return the time bins of a temporal value.
            #[doc(alias = "temporal_time_bins")]
            pub fn time_bins(
                &self,
                duration: TimeDelta,
                torigin: DateTime<Utc>,
                border_inc: impl Into<bool>,
            ) -> Vec<TsTzSpan> {
                let duration = crate::utils::create_interval(duration);
                let mut count: i32 = 0;
                TsTzSpan::from_block(
                    unsafe {
                        meos_call!(meos_sys::temporal_time_bins(
                            self.inner(),
                            &raw const duration,
                            crate::utils::to_meos_timestamp(&torigin),
                            border_inc.into(),
                            &raw mut count
                        ))
                    },
                    count,
                )
            }

            /// Return in last argument the n-th distinct timestamptz of a temporal value.
            #[doc(alias = "temporal_timestamptz_n")]
            pub fn timestamptz_n(&self, n: impl Into<i32>) -> Option<DateTime<Utc>> {
                let mut result: meos_sys::TimestampTz = 0;
                unsafe {
                    meos_call!(meos_sys::temporal_timestamptz_n(
                        self.inner(),
                        n.into(),
                        &raw mut result
                    ))
                }
                .then(|| crate::utils::from_meos_timestamp(result))
            }

            /// Return the bounding period of a temporal value.
            #[doc(alias = "temporal_to_tstzspan")]
            pub fn to_tstzspan(&self) -> TsTzSpan {
                TsTzSpan::from_inner(unsafe {
                    meos_call!(meos_sys::temporal_to_tstzspan(self.inner()))
                })
            }

            /// Return a temporal value sampled according to time bins.
            #[doc(alias = "temporal_tsample")]
            pub fn tsample(
                &self,
                duration: TimeDelta,
                torigin: DateTime<Utc>,
                interp: &str,
            ) -> Option<TText> {
                let duration = crate::utils::create_interval(duration);
                let interp = std::ffi::CString::new(interp).expect("a C string holds no NUL");
                crate::factory_or_none::<TText>(unsafe {
                    meos_call!(meos_sys::temporal_tsample(
                        self.inner(),
                        &raw const duration,
                        crate::utils::to_meos_timestamp(&torigin),
                        meos_sys::interptype_from_string(interp.as_ptr())
                    ))
                })
            }

            /// Return a temporal text transformed to uppercase.
            #[doc(alias = "ttext_upper")]
            pub fn upper(&self) -> TText {
                crate::factory::<TText>(unsafe { meos_call!(meos_sys::ttext_upper(self.inner())) })
            }

            /// Return true if the end instant of a temporal value is inclusive.
            #[doc(alias = "temporal_upper_inc")]
            pub fn upper_inc(&self) -> bool {
                unsafe { meos_call!(meos_sys::temporal_upper_inc(self.inner())) }
            }

            /// Return a copy of the n-th value of a temporal text.
            #[doc(alias = "ttext_value_n")]
            pub fn value_n(&self, n: impl Into<i32>) -> Option<String> {
                let mut result: *mut meos_sys::text = std::ptr::null_mut();
                unsafe {
                    meos_call!(meos_sys::ttext_value_n(
                        self.inner(),
                        n.into(),
                        &raw mut result
                    ))
                }
                .then(|| crate::utils::take_text(result))
            }

            /// Return the base values of a temporal value as a set.
            #[doc(alias = "temporal_valueset")]
            pub fn valueset(&self) -> TextSet {
                TextSet::from_inner(unsafe {
                    meos_call!(meos_sys::temporal_valueset(self.inner()))
                })
            }
        }
    };
}

ttext_members!(TText);
ttext_members!(TTextInstant);
ttext_members!(TTextSequence);
ttext_members!(TTextSequenceSet);
