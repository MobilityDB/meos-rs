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

use super::{ops, STBox, TsTzSet, TsTzSpan, TsTzSpanSet};
use crate::{
    ParseError, TBool, TGeogPoint, TGeography, TGeographyInstant, TGeographySequence,
    TGeographySequenceSet, TGeometry, Temporal as _,
};
use chrono::{DateTime, TimeDelta, Utc};

/// The members the catalog gives TGeography, as methods of each Rust type `$t` of the class.
macro_rules! tgeography_members {
    ($t:ty) => {
        impl $t {
            /// Return 1 if a temporal geometry and a geometry are always disjoint, 0 if not, and -1 on error.
            ///
            /// Over each operand type `ops::ADisjoint` is implemented for.
            #[doc(alias = "adisjoint_tgeo_geo")]
            #[doc(alias = "adisjoint_tgeo_tgeo")]
            pub fn a_disjoint<O: ops::ADisjoint<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::a_disjoint_of(self.inner(), other) }
            }

            /// Return 1 if two temporal geos are always within a distance, 0 if not, -1 on error or if they do not intersect on time.
            #[doc(alias = "adwithin_tgeo_tgeo")]
            pub fn a_dwithin(
                &self,
                temp2: &impl crate::Temporal<Enum = TGeography>,
                dist: f64,
                spheroid: bool,
            ) -> Option<i32> {
                Some(unsafe {
                    meos_call!(meos_sys::adwithin_tgeo_tgeo(
                        self.inner(),
                        temp2.inner(),
                        dist,
                        spheroid
                    ))
                })
                .filter(|r| !meos_sys::no_answer::adwithin_tgeo_tgeo(*r))
            }

            /// Return true if a temporal geo is always equal to a geo.
            ///
            /// Over each operand type `ops::AEqual` is implemented for.
            #[doc(alias = "always_eq_tgeo_geo")]
            #[doc(alias = "always_eq_tgeo_tgeo")]
            pub fn a_equal<O: ops::AEqual<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::a_equal_of(self.inner(), other) }
            }

            /// Return 1 if a temporal geometry always intersects a temporal geometry, 0 if not, and -1 on error.
            ///
            /// Over each operand type `ops::AIntersects` is implemented for.
            #[doc(alias = "aintersects_tgeo_geo")]
            #[doc(alias = "aintersects_tgeo_tgeo")]
            pub fn a_intersects<O: ops::AIntersects<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::a_intersects_of(self.inner(), other) }
            }

            /// Return true if a temporal geo is always different from a geo.
            ///
            /// Over each operand type `ops::ANotEqual` is implemented for.
            #[doc(alias = "always_ne_tgeo_geo")]
            #[doc(alias = "always_ne_tgeo_tgeo")]
            pub fn a_not_equal<O: ops::ANotEqual<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::a_not_equal_of(self.inner(), other) }
            }

            /// Return 1 if a temporal geo always lies in a spatiotemporal box, 0 if not, and -1 on error.
            ///
            /// Over each operand type `ops::AOverlaps` is implemented for.
            #[doc(alias = "always_overlaps_tgeo_stbox")]
            #[doc(alias = "always_overlaps_tgeo_tgeo")]
            pub fn a_overlaps<O: ops::AOverlaps<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::a_overlaps_of(self.inner(), other) }
            }

            /// Return true if a spatiotemporal value is above a spatiotemporal box.
            ///
            /// Over each operand type `ops::Above` is implemented for.
            #[doc(alias = "above_tspatial_stbox")]
            #[doc(alias = "above_tspatial_tspatial")]
            pub fn above<O: ops::Above<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::above_of(self.inner(), other) }
            }

            /// Return true if the spatiotemporal box of a spatiotemporal value and a spatiotemporal box are adjacent.
            ///
            /// Over each operand type `ops::Adjacent` is implemented for.
            #[doc(alias = "adjacent_tspatial_stbox")]
            #[doc(alias = "adjacent_tspatial_tspatial")]
            #[doc(alias = "adjacent_temporal_tstzspan")]
            #[doc(alias = "adjacent_temporal_tstzspanset")]
            pub fn adjacent<O: ops::Adjacent<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::adjacent_of(self.inner(), other) }
            }

            /// Return the affine transformation of a temporal geo, which translates, rotates and scales it in one step.
            #[doc(alias = "tgeo_affine")]
            #[allow(clippy::too_many_arguments)]
            pub fn affine(
                &self,
                a: impl Into<f64>,
                b: impl Into<f64>,
                c: impl Into<f64>,
                d: impl Into<f64>,
                e: impl Into<f64>,
                f: impl Into<f64>,
                g: impl Into<f64>,
                h: impl Into<f64>,
                i: impl Into<f64>,
                xoff: impl Into<f64>,
                yoff: impl Into<f64>,
                zoff: impl Into<f64>,
            ) -> TGeography {
                crate::factory::<TGeography>(unsafe {
                    meos_call!(meos_sys::tgeo_affine(
                        self.inner(),
                        a.into(),
                        b.into(),
                        c.into(),
                        d.into(),
                        e.into(),
                        f.into(),
                        g.into(),
                        h.into(),
                        i.into(),
                        xoff.into(),
                        yoff.into(),
                        zoff.into()
                    ))
                })
            }

            /// Return true if a spatiotemporal value is after a spatiotemporal box.
            ///
            /// Over each operand type `ops::After` is implemented for.
            #[doc(alias = "after_tspatial_stbox")]
            #[doc(alias = "after_tspatial_tspatial")]
            #[doc(alias = "after_temporal_tstzspan")]
            #[doc(alias = "after_temporal_tstzspanset")]
            pub fn after<O: ops::After<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::after_of(self.inner(), other) }
            }

            /// Restrict a temporal value to the instants after or equal a timestamptz.
            #[doc(alias = "temporal_after_timestamptz")]
            pub fn after_timestamptz(
                &self,
                t: DateTime<Utc>,
                strict: impl Into<bool>,
            ) -> Option<TGeography> {
                crate::factory_or_none::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_after_timestamptz(
                        self.inner(),
                        crate::utils::to_meos_timestamp(&t),
                        strict.into()
                    ))
                })
            }

            /// Return 1 if a temporal geometry and a geometry are always disjoint, 0 if not, and -1 on error.
            ///
            /// Over each operand type `ops::AlwaysDisjoint` is implemented for.
            #[doc(alias = "adisjoint_tgeo_geo")]
            #[doc(alias = "adisjoint_tgeo_tgeo")]
            pub fn always_disjoint<O: ops::AlwaysDisjoint<TGeography>>(
                &self,
                other: O,
            ) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::always_disjoint_of(self.inner(), other) }
            }

            /// Return 1 if two temporal geos are always within a distance, 0 if not, -1 on error or if they do not intersect on time.
            ///
            /// The readable name of `a_dwithin`.
            #[doc(alias = "adwithin_tgeo_tgeo")]
            pub fn always_dwithin(
                &self,
                temp2: &impl crate::Temporal<Enum = TGeography>,
                dist: f64,
                spheroid: bool,
            ) -> Option<i32> {
                Some(unsafe {
                    meos_call!(meos_sys::adwithin_tgeo_tgeo(
                        self.inner(),
                        temp2.inner(),
                        dist,
                        spheroid
                    ))
                })
                .filter(|r| !meos_sys::no_answer::adwithin_tgeo_tgeo(*r))
            }

            /// Return true if a temporal geo is always equal to a geo.
            ///
            /// Over each operand type `ops::AlwaysEqual` is implemented for.
            #[doc(alias = "always_eq_tgeo_geo")]
            #[doc(alias = "always_eq_tgeo_tgeo")]
            pub fn always_equal<O: ops::AlwaysEqual<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::always_equal_of(self.inner(), other) }
            }

            /// Return true if a temporal geo is always different from a geo.
            ///
            /// Over each operand type `ops::AlwaysNotEqual` is implemented for.
            #[doc(alias = "always_ne_tgeo_geo")]
            #[doc(alias = "always_ne_tgeo_tgeo")]
            pub fn always_not_equal<O: ops::AlwaysNotEqual<TGeography>>(
                &self,
                other: O,
            ) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::always_not_equal_of(self.inner(), other) }
            }

            /// Return 1 if a temporal geo always lies in a spatiotemporal box, 0 if not, and -1 on error.
            ///
            /// Over each operand type `ops::AlwaysOverlaps` is implemented for.
            #[doc(alias = "always_overlaps_tgeo_stbox")]
            #[doc(alias = "always_overlaps_tgeo_tgeo")]
            pub fn always_overlaps<O: ops::AlwaysOverlaps<TGeography>>(
                &self,
                other: O,
            ) -> O::Output {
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

            /// Return the Extended Well-Known Binary (EWKB) representation of a spatiotemporal value.
            #[doc(alias = "tspatial_as_ewkb")]
            pub fn as_ewkb(&self, variant: impl Into<u8>) -> Vec<u8> {
                let mut size_out: usize = 0;
                let result = unsafe {
                    meos_call!(meos_sys::tspatial_as_ewkb(
                        self.inner(),
                        variant.into(),
                        &raw mut size_out
                    ))
                };
                unsafe { crate::utils::take_meos_bytes(result, size_out) }
            }

            /// Return the ASCII hex-encoded Extended Well-Known Binary (HexEWKB) representation of a spatiotemporal value.
            #[doc(alias = "tspatial_as_hexewkb")]
            pub fn as_hexewkb(&self, variant: impl Into<u8>) -> String {
                let mut size_out: usize = 0;
                let result = unsafe {
                    meos_call!(meos_sys::tspatial_as_hexewkb(
                        self.inner(),
                        variant.into(),
                        &raw mut size_out
                    ))
                };
                unsafe { crate::utils::take_meos_string(result, size_out) }
                    .expect("MEOS writes its text as UTF-8")
            }

            /// Return a temporal value transformed to a temporal instant.
            #[doc(alias = "temporal_as_tinstant")]
            pub fn as_tinstant(&self) -> TGeographyInstant {
                <TGeographyInstant as crate::TInstant>::from_inner(unsafe {
                    meos_call!(meos_sys::temporal_as_tinstant(self.inner()))
                })
            }

            /// Return a temporal value transformed to a temporal sequence.
            #[doc(alias = "temporal_as_tsequence")]
            pub fn as_tsequence(&self, interp: &str) -> TGeographySequence {
                let interp = std::ffi::CString::new(interp).expect("a C string holds no NUL");
                <TGeographySequence as crate::TSequence>::from_inner(unsafe {
                    meos_call!(meos_sys::temporal_as_tsequence(
                        self.inner(),
                        meos_sys::interptype_from_string(interp.as_ptr())
                    ))
                })
            }

            /// Return a temporal value transformed to a temporal sequence set.
            #[doc(alias = "temporal_as_tsequenceset")]
            pub fn as_tsequenceset(&self, interp: &str) -> TGeographySequenceSet {
                let interp = std::ffi::CString::new(interp).expect("a C string holds no NUL");
                <TGeographySequenceSet as crate::TSequenceSet>::from_inner(unsafe {
                    meos_call!(meos_sys::temporal_as_tsequenceset(
                        self.inner(),
                        meos_sys::interptype_from_string(interp.as_ptr())
                    ))
                })
            }

            /// Return a temporal value restricted to its maximum base value.
            #[doc(alias = "temporal_at_max")]
            pub fn at_max(&self) -> Option<TGeography> {
                crate::factory_or_none::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_at_max(self.inner()))
                })
            }

            /// Return a temporal value restricted to its minimum base value.
            #[doc(alias = "temporal_at_min")]
            pub fn at_min(&self) -> Option<TGeography> {
                crate::factory_or_none::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_at_min(self.inner()))
                })
            }

            /// Return a temporal value restricted to a timestamptz.
            #[doc(alias = "temporal_at_timestamptz")]
            pub fn at_timestamptz(&self, t: DateTime<Utc>) -> Option<TGeography> {
                crate::factory_or_none::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_at_timestamptz(
                        self.inner(),
                        crate::utils::to_meos_timestamp(&t)
                    ))
                })
            }

            /// Return a temporal value restricted to a timestamptz set.
            #[doc(alias = "temporal_at_tstzset")]
            pub fn at_tstzset(&self, s: &TsTzSet) -> Option<TGeography> {
                crate::factory_or_none::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_at_tstzset(self.inner(), s.inner()))
                })
            }

            /// Return a temporal value restricted to a timestamptz span.
            #[doc(alias = "temporal_at_tstzspan")]
            pub fn at_tstzspan(&self, s: &TsTzSpan) -> Option<TGeography> {
                crate::factory_or_none::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_at_tstzspan(self.inner(), s.inner()))
                })
            }

            /// Return a temporal value restricted to a timestamptz span set.
            #[doc(alias = "temporal_at_tstzspanset")]
            pub fn at_tstzspanset(&self, ss: &TsTzSpanSet) -> Option<TGeography> {
                crate::factory_or_none::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_at_tstzspanset(self.inner(), ss.inner()))
                })
            }

            /// Return true if a spatiotemporal value is before a spatiotemporal box.
            ///
            /// Over each operand type `ops::Before` is implemented for.
            #[doc(alias = "before_tspatial_stbox")]
            #[doc(alias = "before_tspatial_tspatial")]
            #[doc(alias = "before_temporal_tstzspan")]
            #[doc(alias = "before_temporal_tstzspanset")]
            pub fn before<O: ops::Before<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::before_of(self.inner(), other) }
            }

            /// Restrict a temporal value to the instants before or equal a timestamptz.
            #[doc(alias = "temporal_before_timestamptz")]
            pub fn before_timestamptz(
                &self,
                t: DateTime<Utc>,
                strict: impl Into<bool>,
            ) -> Option<TGeography> {
                crate::factory_or_none::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_before_timestamptz(
                        self.inner(),
                        crate::utils::to_meos_timestamp(&t),
                        strict.into()
                    ))
                })
            }

            /// Return true if a spatiotemporal value is below a spatiotemporal box.
            ///
            /// Over each operand type `ops::Below` is implemented for.
            #[doc(alias = "below_tspatial_stbox")]
            #[doc(alias = "below_tspatial_tspatial")]
            pub fn below<O: ops::Below<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::below_of(self.inner(), other) }
            }

            /// Return true if the spatiotemporal box of a spatiotemporal value is contained in the spatiotemporal box.
            ///
            /// Over each operand type `ops::Contained` is implemented for.
            #[doc(alias = "contained_tspatial_stbox")]
            #[doc(alias = "contained_tspatial_tspatial")]
            #[doc(alias = "contained_temporal_tstzspan")]
            #[doc(alias = "contained_temporal_tstzspanset")]
            pub fn contained<O: ops::Contained<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::contained_of(self.inner(), other) }
            }

            /// Delete a timestamp from a temporal value.
            #[doc(alias = "temporal_delete_timestamptz")]
            pub fn delete_timestamptz(
                &self,
                t: DateTime<Utc>,
                connect: impl Into<bool>,
            ) -> Option<TGeography> {
                crate::factory_or_none::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_delete_timestamptz(
                        self.inner(),
                        crate::utils::to_meos_timestamp(&t),
                        connect.into()
                    ))
                })
            }

            /// Delete a timestamp set from a temporal value connecting the instants before and after the given timestamp, if any.
            #[doc(alias = "temporal_delete_tstzset")]
            pub fn delete_tstzset(
                &self,
                s: &TsTzSet,
                connect: impl Into<bool>,
            ) -> Option<TGeography> {
                crate::factory_or_none::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_delete_tstzset(
                        self.inner(),
                        s.inner(),
                        connect.into()
                    ))
                })
            }

            /// Delete a timestamptz span from a temporal value.
            #[doc(alias = "temporal_delete_tstzspan")]
            pub fn delete_tstzspan(
                &self,
                s: &TsTzSpan,
                connect: impl Into<bool>,
            ) -> Option<TGeography> {
                crate::factory_or_none::<TGeography>(unsafe {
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
            ) -> Option<TGeography> {
                crate::factory_or_none::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_delete_tstzspanset(
                        self.inner(),
                        ss.inner(),
                        connect.into()
                    ))
                })
            }

            /// Return the derivative of a temporal value.
            #[doc(alias = "temporal_derivative")]
            pub fn derivative(&self) -> Option<TGeography> {
                crate::factory_or_none::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_derivative(self.inner()))
                })
            }

            /// Return a temporal float/point simplified using the Douglas-Peucker line simplification algorithm.
            #[doc(alias = "temporal_douglas_peucker_simplify")]
            pub fn douglas_peucker_simplify(
                &self,
                dist: impl Into<f64>,
                syncdist: impl Into<bool>,
            ) -> TGeography {
                crate::factory::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_douglas_peucker_simplify(
                        self.inner(),
                        dist.into(),
                        syncdist.into()
                    ))
                })
            }

            /// Return 1 if a temporal geometry and a geometry are ever disjoint, 0 if not, and -1 on error.
            ///
            /// Over each operand type `ops::EDisjoint` is implemented for.
            #[doc(alias = "edisjoint_tgeo_geo")]
            #[doc(alias = "edisjoint_tgeo_tgeo")]
            pub fn e_disjoint<O: ops::EDisjoint<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::e_disjoint_of(self.inner(), other) }
            }

            /// Return 1 if two temporal geos are ever within a distance, 0 if not, -1 on error or if they do not intersect on time.
            #[doc(alias = "edwithin_tgeo_tgeo")]
            pub fn e_dwithin(
                &self,
                temp2: &impl crate::Temporal<Enum = TGeography>,
                dist: f64,
                spheroid: bool,
            ) -> Option<i32> {
                Some(unsafe {
                    meos_call!(meos_sys::edwithin_tgeo_tgeo(
                        self.inner(),
                        temp2.inner(),
                        dist,
                        spheroid
                    ))
                })
                .filter(|r| !meos_sys::no_answer::edwithin_tgeo_tgeo(*r))
            }

            /// Return true if a temporal geo is ever equal to a geo.
            ///
            /// Over each operand type `ops::EEqual` is implemented for.
            #[doc(alias = "ever_eq_tgeo_geo")]
            #[doc(alias = "ever_eq_tgeo_tgeo")]
            pub fn e_equal<O: ops::EEqual<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::e_equal_of(self.inner(), other) }
            }

            /// Return 1 if a temporal geometry ever intersects a temporal geometry, 0 if not, and -1 on error.
            ///
            /// Over each operand type `ops::EIntersects` is implemented for.
            #[doc(alias = "eintersects_tgeo_geo")]
            #[doc(alias = "eintersects_tgeo_tgeo")]
            pub fn e_intersects<O: ops::EIntersects<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::e_intersects_of(self.inner(), other) }
            }

            /// Return true if a temporal geo is ever different from a geo.
            ///
            /// Over each operand type `ops::ENotEqual` is implemented for.
            #[doc(alias = "ever_ne_tgeo_geo")]
            #[doc(alias = "ever_ne_tgeo_tgeo")]
            pub fn e_not_equal<O: ops::ENotEqual<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::e_not_equal_of(self.inner(), other) }
            }

            /// Return 1 if a temporal geo ever lies in a spatiotemporal box, 0 if not, and -1 on error.
            ///
            /// Over each operand type `ops::EOverlaps` is implemented for.
            #[doc(alias = "ever_overlaps_tgeo_stbox")]
            #[doc(alias = "ever_overlaps_tgeo_tgeo")]
            pub fn e_overlaps<O: ops::EOverlaps<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::e_overlaps_of(self.inner(), other) }
            }

            /// Return a copy of the end sequence of a temporal sequence (set).
            #[doc(alias = "temporal_end_sequence")]
            pub fn end_sequence(&self) -> TGeographySequence {
                <TGeographySequence as crate::TSequence>::from_inner(unsafe {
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

            /// Return 1 if a temporal geometry and a geometry are ever disjoint, 0 if not, and -1 on error.
            ///
            /// Over each operand type `ops::EverDisjoint` is implemented for.
            #[doc(alias = "edisjoint_tgeo_geo")]
            #[doc(alias = "edisjoint_tgeo_tgeo")]
            pub fn ever_disjoint<O: ops::EverDisjoint<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::ever_disjoint_of(self.inner(), other) }
            }

            /// Return 1 if two temporal geos are ever within a distance, 0 if not, -1 on error or if they do not intersect on time.
            ///
            /// The readable name of `e_dwithin`.
            #[doc(alias = "edwithin_tgeo_tgeo")]
            pub fn ever_dwithin(
                &self,
                temp2: &impl crate::Temporal<Enum = TGeography>,
                dist: f64,
                spheroid: bool,
            ) -> Option<i32> {
                Some(unsafe {
                    meos_call!(meos_sys::edwithin_tgeo_tgeo(
                        self.inner(),
                        temp2.inner(),
                        dist,
                        spheroid
                    ))
                })
                .filter(|r| !meos_sys::no_answer::edwithin_tgeo_tgeo(*r))
            }

            /// Return true if a temporal geo is ever equal to a geo.
            ///
            /// Over each operand type `ops::EverEqual` is implemented for.
            #[doc(alias = "ever_eq_tgeo_geo")]
            #[doc(alias = "ever_eq_tgeo_tgeo")]
            pub fn ever_equal<O: ops::EverEqual<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::ever_equal_of(self.inner(), other) }
            }

            /// Return true if a temporal geo is ever different from a geo.
            ///
            /// Over each operand type `ops::EverNotEqual` is implemented for.
            #[doc(alias = "ever_ne_tgeo_geo")]
            #[doc(alias = "ever_ne_tgeo_tgeo")]
            pub fn ever_not_equal<O: ops::EverNotEqual<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::ever_not_equal_of(self.inner(), other) }
            }

            /// Return 1 if a temporal geo ever lies in a spatiotemporal box, 0 if not, and -1 on error.
            ///
            /// Over each operand type `ops::EverOverlaps` is implemented for.
            #[doc(alias = "ever_overlaps_tgeo_stbox")]
            #[doc(alias = "ever_overlaps_tgeo_tgeo")]
            pub fn ever_overlaps<O: ops::EverOverlaps<TGeography>>(&self, other: O) -> O::Output {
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
            ) -> TGeography {
                crate::factory::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_extended_kalman_filter(
                        self.inner(),
                        gate.into(),
                        q.into(),
                        variance.into(),
                        to_drop.into()
                    ))
                })
            }

            /// Return a temporal geo with no Z, as PostGIS @p ST_Force2D does for a geometry, of the same type and interpolation.
            #[doc(alias = "tgeo_force2d")]
            pub fn force2_d(&self) -> TGeography {
                crate::factory::<TGeography>(unsafe {
                    meos_call!(meos_sys::tgeo_force2d(self.inner()))
                })
            }

            /// Return a temporal geo with a Z, as PostGIS @p ST_Force3D does for a geometry, of the same type and interpolation.
            #[doc(alias = "tgeo_force3d")]
            pub fn force3_d(&self, zvalue: impl Into<f64>) -> TGeography {
                crate::factory::<TGeography>(unsafe {
                    meos_call!(meos_sys::tgeo_force3d(self.inner(), zvalue.into()))
                })
            }

            /// Return a temporal geo discrete sequence from a geometry/geography and a timestamptz set.
            #[doc(alias = "tgeoseq_from_base_tstzset")]
            pub fn from_base_tstzset(gs: &geos::Geometry, s: &TsTzSet) -> TGeographySequence {
                let gs = crate::temporal::to_gserialized(gs, true);
                <TGeographySequence as crate::TSequence>::from_inner(unsafe {
                    meos_call!(meos_sys::tgeoseq_from_base_tstzset(gs.as_ptr(), s.inner()))
                })
            }

            /// Return a temporal geo sequence from a geometry/geography and a timestamptz span.
            #[doc(alias = "tgeoseq_from_base_tstzspan")]
            pub fn from_base_tstzspan(
                gs: &geos::Geometry,
                s: &TsTzSpan,
                interp: &str,
            ) -> TGeographySequence {
                let gs = crate::temporal::to_gserialized(gs, true);
                let interp = std::ffi::CString::new(interp).expect("a C string holds no NUL");
                <TGeographySequence as crate::TSequence>::from_inner(unsafe {
                    meos_call!(meos_sys::tgeoseq_from_base_tstzspan(
                        gs.as_ptr(),
                        s.inner(),
                        meos_sys::interptype_from_string(interp.as_ptr())
                    ))
                })
            }

            /// Return a temporal geo sequence set from a point and a timestamptz span set.
            #[doc(alias = "tgeoseqset_from_base_tstzspanset")]
            pub fn from_base_tstzspanset(
                gs: &geos::Geometry,
                ss: &TsTzSpanSet,
                interp: &str,
            ) -> TGeographySequenceSet {
                let gs = crate::temporal::to_gserialized(gs, true);
                let interp = std::ffi::CString::new(interp).expect("a C string holds no NUL");
                <TGeographySequenceSet as crate::TSequenceSet>::from_inner(unsafe {
                    meos_call!(meos_sys::tgeoseqset_from_base_tstzspanset(
                        gs.as_ptr(),
                        ss.inner(),
                        meos_sys::interptype_from_string(interp.as_ptr())
                    ))
                })
            }

            /// Return a temporal value from its Well-Known Binary (WKB) representation.
            #[doc(alias = "temporal_from_wkb")]
            pub fn from_binary(wkb: &[u8]) -> Result<TGeography, ParseError> {
                crate::read_with(|| unsafe { meos_sys::temporal_from_wkb(wkb.as_ptr(), wkb.len()) })
                    .map(|result| crate::factory::<TGeography>(result))
            }

            /// Return a temporal geography from its Well-Known Text (WKT) representation.
            #[doc(alias = "tgeography_in")]
            pub fn from_text(str: &str) -> Result<TGeography, ParseError> {
                crate::read_text(str, |text| unsafe { meos_sys::tgeography_in(text) })
                    .map(|result| crate::factory::<TGeography>(result))
            }

            /// Return the 64-bit hash value of a temporal value using a seed.
            #[doc(alias = "temporal_hash_extended")]
            pub fn hash_extended(&self, seed: impl Into<u64>) -> u64 {
                unsafe { meos_call!(meos_sys::temporal_hash_extended(self.inner(), seed.into())) }
            }

            /// Return true if the start instant of a temporal value is inclusive.
            #[doc(alias = "temporal_lower_inc")]
            pub fn lower_inc(&self) -> bool {
                unsafe { meos_call!(meos_sys::temporal_lower_inc(self.inner())) }
            }

            /// Return a temporal instant geo from a geometry and a timestamptz.
            #[doc(alias = "tgeoinst_make")]
            pub fn make(gs: &geos::Geometry, t: DateTime<Utc>) -> TGeographyInstant {
                let gs = crate::temporal::to_gserialized(gs, true);
                <TGeographyInstant as crate::TInstant>::from_inner(unsafe {
                    meos_call!(meos_sys::tgeoinst_make(
                        gs.as_ptr(),
                        crate::utils::to_meos_timestamp(&t)
                    ))
                })
            }

            /// Return a temporal float/point simplified using a single-pass Douglas-Peucker line simplification algorithm.
            #[doc(alias = "temporal_max_dist_simplify")]
            pub fn max_dist_simplify(
                &self,
                dist: impl Into<f64>,
                syncdist: impl Into<bool>,
            ) -> TGeography {
                crate::factory::<TGeography>(unsafe {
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
            pub fn merge(
                &self,
                temp2: &impl crate::Temporal<Enum = TGeography>,
            ) -> Option<TGeography> {
                crate::factory_or_none::<TGeography>(unsafe {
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

            /// Return an array of spatiotemporal boxes obtained by merging the boxes of the consecutive instants or segments of a temporal geo, each time the consecutive pair whose union adds the least size to theirs, until a box holds on average a number of them.
            #[doc(alias = "tgeo_merge_each_n_stboxes")]
            pub fn merge_each_n_stboxes(&self, elem_count: impl Into<i32>) -> Vec<STBox> {
                let mut count: i32 = 0;
                STBox::from_block(
                    unsafe {
                        meos_call!(meos_sys::tgeo_merge_each_n_stboxes(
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

            /// Return an array of N spatiotemporal boxes obtained by merging the boxes of the consecutive instants or segments of a temporal geo, each time the consecutive pair whose union adds the least size to theirs.
            #[doc(alias = "tgeo_merge_n_stboxes")]
            pub fn merge_n_stboxes(&self, box_count: impl Into<i32>) -> Vec<STBox> {
                let mut count: i32 = 0;
                STBox::from_block(
                    unsafe {
                        meos_call!(meos_sys::tgeo_merge_n_stboxes(
                            self.inner(),
                            box_count.into(),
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

            /// Return an array of spatiotemporal boxes obtained by merging the boxes of the consecutive instants or segments of a temporal geo into those a query of the extents of a query box is expected to read least.
            #[doc(alias = "tgeo_merge_query_stboxes")]
            pub fn merge_query_stboxes(&self, query: &STBox) -> Vec<STBox> {
                let mut count: i32 = 0;
                STBox::from_block(
                    unsafe {
                        meos_call!(meos_sys::tgeo_merge_query_stboxes(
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
            pub fn min_dist_simplify(&self, dist: impl Into<f64>) -> TGeography {
                crate::factory::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_min_dist_simplify(
                        self.inner(),
                        dist.into()
                    ))
                })
            }

            /// Return a temporal float/point sequence simplified ensuring that consecutive values are at least a certain time interval apart.
            #[doc(alias = "temporal_min_time_delta_simplify")]
            pub fn min_time_delta_simplify(&self, mint: TimeDelta) -> TGeography {
                let mint = crate::utils::create_interval(mint);
                crate::factory::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_min_time_delta_simplify(
                        self.inner(),
                        &raw const mint
                    ))
                })
            }

            /// Return a temporal value restricted to the complement of its maximum base value.
            #[doc(alias = "temporal_minus_max")]
            pub fn minus_max(&self) -> Option<TGeography> {
                crate::factory_or_none::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_minus_max(self.inner()))
                })
            }

            /// Return a temporal value restricted to the complement of its minimum base value.
            #[doc(alias = "temporal_minus_min")]
            pub fn minus_min(&self) -> Option<TGeography> {
                crate::factory_or_none::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_minus_min(self.inner()))
                })
            }

            /// Return a temporal value restricted to the complement of a timestamptz.
            #[doc(alias = "temporal_minus_timestamptz")]
            pub fn minus_timestamptz(&self, t: DateTime<Utc>) -> Option<TGeography> {
                crate::factory_or_none::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_minus_timestamptz(
                        self.inner(),
                        crate::utils::to_meos_timestamp(&t)
                    ))
                })
            }

            /// Return a temporal value restricted to the complement of a timestamptz set.
            #[doc(alias = "temporal_minus_tstzset")]
            pub fn minus_tstzset(&self, s: &TsTzSet) -> Option<TGeography> {
                crate::factory_or_none::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_minus_tstzset(self.inner(), s.inner()))
                })
            }

            /// Return a temporal value restricted to the complement of a timestamptz span.
            #[doc(alias = "temporal_minus_tstzspan")]
            pub fn minus_tstzspan(&self, s: &TsTzSpan) -> Option<TGeography> {
                crate::factory_or_none::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_minus_tstzspan(self.inner(), s.inner()))
                })
            }

            /// Return a temporal value restricted to the complement of a timestamptz span set.
            #[doc(alias = "temporal_minus_tstzspanset")]
            pub fn minus_tstzspanset(&self, ss: &TsTzSpanSet) -> Option<TGeography> {
                crate::factory_or_none::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_minus_tstzspanset(
                        self.inner(),
                        ss.inner()
                    ))
                })
            }

            /// Return the nearest approach distance between a temporal geo and a geometry/geography.
            ///
            /// Over each operand type `ops::Nad` is implemented for.
            #[doc(alias = "nad_tgeo_geo")]
            #[doc(alias = "nad_tgeo_stbox")]
            #[doc(alias = "nad_tgeo_tgeo")]
            pub fn nad<O: ops::Nad<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::nad_of(self.inner(), other) }
            }

            /// Return the nearest approach instant between a temporal geo and a geometry/geography.
            ///
            /// Over each operand type `ops::Nai` is implemented for.
            #[doc(alias = "nai_tgeo_geo")]
            #[doc(alias = "nai_tgeo_tgeo")]
            pub fn nai<O: ops::Nai<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::nai_of(self.inner(), other) }
            }

            /// Return the number of sequences of a temporal sequence (set).
            #[doc(alias = "temporal_num_sequences")]
            pub fn num_sequences(&self) -> i32 {
                unsafe { meos_call!(meos_sys::temporal_num_sequences(self.inner())) }
            }

            /// Return the occurrence of a temporal value at an origin.
            #[doc(alias = "temporal_occurrence")]
            pub fn occurrence(
                &self,
                reference: DateTime<Utc>,
                origin: DateTime<Utc>,
            ) -> TGeography {
                crate::factory::<TGeography>(unsafe {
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

            /// Return true if a spatiotemporal value does not extend below a spatiotemporal box.
            ///
            /// Over each operand type `ops::Overabove` is implemented for.
            #[doc(alias = "overabove_tspatial_stbox")]
            #[doc(alias = "overabove_tspatial_tspatial")]
            pub fn overabove<O: ops::Overabove<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::overabove_of(self.inner(), other) }
            }

            /// Return true if a spatiotemporal value is not before a spatiotemporal box.
            ///
            /// Over each operand type `ops::Overafter` is implemented for.
            #[doc(alias = "overafter_tspatial_stbox")]
            #[doc(alias = "overafter_tspatial_tspatial")]
            #[doc(alias = "overafter_temporal_tstzspan")]
            #[doc(alias = "overafter_temporal_tstzspanset")]
            pub fn overafter<O: ops::Overafter<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::overafter_of(self.inner(), other) }
            }

            /// Return true if a spatiotemporal value is not after a spatiotemporal box.
            ///
            /// Over each operand type `ops::Overbefore` is implemented for.
            #[doc(alias = "overbefore_tspatial_stbox")]
            #[doc(alias = "overbefore_tspatial_tspatial")]
            #[doc(alias = "overbefore_temporal_tstzspan")]
            #[doc(alias = "overbefore_temporal_tstzspanset")]
            pub fn overbefore<O: ops::Overbefore<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::overbefore_of(self.inner(), other) }
            }

            /// Return true if a spatiotemporal value does not extend above a spatiotemporal box.
            ///
            /// Over each operand type `ops::Overbelow` is implemented for.
            #[doc(alias = "overbelow_tspatial_stbox")]
            #[doc(alias = "overbelow_tspatial_tspatial")]
            pub fn overbelow<O: ops::Overbelow<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::overbelow_of(self.inner(), other) }
            }

            /// Return a temporal value with the instants a reachability walk keeps.
            #[doc(alias = "temporal_reachability_filter")]
            pub fn reachability_filter(&self, maxspeed: impl Into<f64>) -> Option<TGeography> {
                crate::factory_or_none::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_reachability_filter(
                        self.inner(),
                        maxspeed.into()
                    ))
                })
            }

            /// Return a temporal geo rotated counter-clockwise around a point.
            #[doc(alias = "tgeo_rotate")]
            pub fn rotate(
                &self,
                angle: impl Into<f64>,
                x0: impl Into<f64>,
                y0: impl Into<f64>,
            ) -> TGeography {
                crate::factory::<TGeography>(unsafe {
                    meos_call!(meos_sys::tgeo_rotate(
                        self.inner(),
                        angle.into(),
                        x0.into(),
                        y0.into()
                    ))
                })
            }

            /// Return a temporal geo rotated counter-clockwise around the x axis.
            #[doc(alias = "tgeo_rotate_x")]
            pub fn rotate_x(&self, angle: impl Into<f64>) -> TGeography {
                crate::factory::<TGeography>(unsafe {
                    meos_call!(meos_sys::tgeo_rotate_x(self.inner(), angle.into()))
                })
            }

            /// Return a temporal geo rotated counter-clockwise around the y axis.
            #[doc(alias = "tgeo_rotate_y")]
            pub fn rotate_y(&self, angle: impl Into<f64>) -> TGeography {
                crate::factory::<TGeography>(unsafe {
                    meos_call!(meos_sys::tgeo_rotate_y(self.inner(), angle.into()))
                })
            }

            /// Return a temporal geo rotated counter-clockwise around the z axis.
            #[doc(alias = "tgeo_rotate_z")]
            pub fn rotate_z(&self, angle: impl Into<f64>) -> TGeography {
                crate::factory::<TGeography>(unsafe {
                    meos_call!(meos_sys::tgeo_rotate_z(self.inner(), angle.into()))
                })
            }

            /// Return true if the spatiotemporal box of a spatiotemporal value and a spatiotemporal box are equal in the common dimensions.
            ///
            /// Over each operand type `ops::Same` is implemented for.
            #[doc(alias = "same_tspatial_stbox")]
            #[doc(alias = "same_tspatial_tspatial")]
            #[doc(alias = "same_temporal_tstzspan")]
            #[doc(alias = "same_temporal_tstzspanset")]
            pub fn same<O: ops::Same<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::same_of(self.inner(), other) }
            }

            /// Scale a temporal geo by the given factors along the x, y, and z axes.
            #[doc(alias = "tgeo_scale")]
            pub fn scale(
                &self,
                xfactor: impl Into<f64>,
                yfactor: impl Into<f64>,
                zfactor: impl Into<f64>,
            ) -> TGeography {
                crate::factory::<TGeography>(unsafe {
                    meos_call!(meos_sys::tgeo_scale(
                        self.inner(),
                        xfactor.into(),
                        yfactor.into(),
                        zfactor.into()
                    ))
                })
            }

            /// Return the segments that have at most a given duration.
            #[doc(alias = "temporal_segment_max_duration")]
            pub fn segment_max_duration(
                &self,
                duration: TimeDelta,
                strict: impl Into<bool>,
            ) -> Option<TGeographySequenceSet> {
                let duration = crate::utils::create_interval(duration);
                Some(unsafe {
                    meos_call!(meos_sys::temporal_segment_max_duration(
                        self.inner(),
                        &raw const duration,
                        strict.into()
                    ))
                })
                .filter(|p| !p.is_null())
                .map(<TGeographySequenceSet as crate::TSequenceSet>::from_inner)
            }

            /// Return the segments that have at least a given duration.
            #[doc(alias = "temporal_segment_min_duration")]
            pub fn segment_min_duration(
                &self,
                duration: TimeDelta,
                strict: impl Into<bool>,
            ) -> Option<TGeographySequenceSet> {
                let duration = crate::utils::create_interval(duration);
                Some(unsafe {
                    meos_call!(meos_sys::temporal_segment_min_duration(
                        self.inner(),
                        &raw const duration,
                        strict.into()
                    ))
                })
                .filter(|p| !p.is_null())
                .map(<TGeographySequenceSet as crate::TSequenceSet>::from_inner)
            }

            /// Return a copy of the n-th sequence of a temporal sequence (set).
            #[doc(alias = "temporal_sequence_n")]
            pub fn sequence_n(&self, i: impl Into<i32>) -> Option<TGeographySequence> {
                Some(unsafe { meos_call!(meos_sys::temporal_sequence_n(self.inner(), i.into())) })
                    .filter(|p| !p.is_null())
                    .map(<TGeographySequence as crate::TSequence>::from_inner)
            }

            /// Return an array of copies of the sequences of a temporal sequence (set).
            #[doc(alias = "temporal_sequences")]
            pub fn sequences(&self) -> Vec<TGeographySequence> {
                let mut count: i32 = 0;
                let result = unsafe {
                    meos_call!(meos_sys::temporal_sequences(self.inner(), &raw mut count))
                };
                unsafe { crate::utils::take_meos_array(result, count) }
                    .into_iter()
                    .map(<TGeographySequence as crate::TSequence>::from_inner)
                    .collect()
            }

            /// Return a temporal value transformed to an interpolation.
            #[doc(alias = "temporal_set_interp")]
            pub fn set_interp(&self, interp: &str) -> TGeography {
                let interp = std::ffi::CString::new(interp).expect("a C string holds no NUL");
                crate::factory::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_set_interp(
                        self.inner(),
                        meos_sys::interptype_from_string(interp.as_ptr())
                    ))
                })
            }

            /// Return a spatiotemporal value with the coordinates set to an SRID.
            #[doc(alias = "tspatial_set_srid")]
            pub fn set_srid(&self, srid: impl Into<i32>) -> TGeography {
                crate::factory::<TGeography>(unsafe {
                    meos_call!(meos_sys::tspatial_set_srid(self.inner(), srid.into()))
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

            /// Return the space-time volume of a temporal geo that is not a point, the integral of its area over its time.
            #[doc(alias = "tgeo_space_time_volume")]
            pub fn space_time_volume(&self, spheroid: impl Into<bool>) -> Option<f64> {
                Some(unsafe {
                    meos_call!(meos_sys::tgeo_space_time_volume(
                        self.inner(),
                        spheroid.into()
                    ))
                })
                .filter(|r| !meos_sys::no_answer::tgeo_space_time_volume(*r))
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

            /// Return an array of spatiotemporal boxes obtained by merging consecutive instants or segments of a temporal geo.
            #[doc(alias = "tgeo_split_each_n_stboxes")]
            pub fn split_each_n_stboxes(&self, elem_count: impl Into<i32>) -> Vec<STBox> {
                let mut count: i32 = 0;
                STBox::from_block(
                    unsafe {
                        meos_call!(meos_sys::tgeo_split_each_n_stboxes(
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

            /// Return an array of N spatiotemporal boxes obtained by merging consecutive instants or segments of a temporal geo.
            #[doc(alias = "tgeo_split_n_stboxes")]
            pub fn split_n_stboxes(&self, box_count: impl Into<i32>) -> Vec<STBox> {
                let mut count: i32 = 0;
                STBox::from_block(
                    unsafe {
                        meos_call!(meos_sys::tgeo_split_n_stboxes(
                            self.inner(),
                            box_count.into(),
                            &raw mut count
                        ))
                    },
                    count,
                )
            }

            /// Return a copy of the start sequence of a temporal sequence (set).
            #[doc(alias = "temporal_start_sequence")]
            pub fn start_sequence(&self) -> TGeographySequence {
                <TGeographySequence as crate::TSequence>::from_inner(unsafe {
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

            /// Return a temporal Boolean that states whether a temporal geo and a geometry are disjoint.
            ///
            /// Over each operand type `ops::TDisjoint` is implemented for.
            #[doc(alias = "tdisjoint_tgeo_geo")]
            #[doc(alias = "tdisjoint_tgeo_tgeo")]
            pub fn t_disjoint<O: ops::TDisjoint<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::t_disjoint_of(self.inner(), other) }
            }

            /// Return the temporal distance between a temporal geo and a geometry/geography.
            ///
            /// Over each operand type `ops::TDistance` is implemented for.
            #[doc(alias = "tdistance_tgeo_geo")]
            #[doc(alias = "tdistance_tgeo_tgeo")]
            pub fn t_distance<O: ops::TDistance<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::t_distance_of(self.inner(), other) }
            }

            /// Return a temporal Boolean that states whether two temporal geos are within a distance.
            #[doc(alias = "tdwithin_tgeo_tgeo")]
            pub fn t_dwithin(
                &self,
                temp2: &impl crate::Temporal<Enum = TGeography>,
                dist: f64,
                spheroid: bool,
            ) -> Option<TBool> {
                crate::factory_or_none::<TBool>(unsafe {
                    meos_call!(meos_sys::tdwithin_tgeo_tgeo(
                        self.inner(),
                        temp2.inner(),
                        dist,
                        spheroid
                    ))
                })
            }

            /// Return the temporal equality of a temporal geo and a geo.
            ///
            /// Over each operand type `ops::TEqual` is implemented for.
            #[doc(alias = "teq_tgeo_geo")]
            #[doc(alias = "teq_temporal_temporal")]
            pub fn t_equal<O: ops::TEqual<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::t_equal_of(self.inner(), other) }
            }

            /// Return a temporal Boolean that states whether a temporal geo and a geometry intersect.
            ///
            /// Over each operand type `ops::TIntersects` is implemented for.
            #[doc(alias = "tintersects_tgeo_geo")]
            #[doc(alias = "tintersects_tgeo_tgeo")]
            pub fn t_intersects<O: ops::TIntersects<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::t_intersects_of(self.inner(), other) }
            }

            /// Return the temporal inequality of a temporal geo and a geo.
            ///
            /// Over each operand type `ops::TNotEqual` is implemented for.
            #[doc(alias = "tne_tgeo_geo")]
            #[doc(alias = "tne_temporal_temporal")]
            pub fn t_not_equal<O: ops::TNotEqual<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::t_not_equal_of(self.inner(), other) }
            }

            /// Return a temporal Boolean that states whether two temporal geos are within a distance.
            ///
            /// The readable name of `t_dwithin`.
            #[doc(alias = "tdwithin_tgeo_tgeo")]
            pub fn temporal_dwithin(
                &self,
                temp2: &impl crate::Temporal<Enum = TGeography>,
                dist: f64,
                spheroid: bool,
            ) -> Option<TBool> {
                crate::factory_or_none::<TBool>(unsafe {
                    meos_call!(meos_sys::tdwithin_tgeo_tgeo(
                        self.inner(),
                        temp2.inner(),
                        dist,
                        spheroid
                    ))
                })
            }

            /// Return the temporal equality of a temporal geo and a geo.
            ///
            /// Over each operand type `ops::TemporalEqual` is implemented for.
            #[doc(alias = "teq_tgeo_geo")]
            #[doc(alias = "teq_temporal_temporal")]
            pub fn temporal_equal<O: ops::TemporalEqual<TGeography>>(&self, other: O) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::temporal_equal_of(self.inner(), other) }
            }

            /// Return a temporal Boolean that states whether a temporal geo and a geometry intersect.
            ///
            /// Over each operand type `ops::TemporalIntersects` is implemented for.
            #[doc(alias = "tintersects_tgeo_geo")]
            #[doc(alias = "tintersects_tgeo_tgeo")]
            pub fn temporal_intersects<O: ops::TemporalIntersects<TGeography>>(
                &self,
                other: O,
            ) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::temporal_intersects_of(self.inner(), other) }
            }

            /// Return the temporal inequality of a temporal geo and a geo.
            ///
            /// Over each operand type `ops::TemporalNotEqual` is implemented for.
            #[doc(alias = "tne_tgeo_geo")]
            #[doc(alias = "tne_temporal_temporal")]
            pub fn temporal_not_equal<O: ops::TemporalNotEqual<TGeography>>(
                &self,
                other: O,
            ) -> O::Output {
                // SAFETY: the pointer is the receiver's own value, alive for the call.
                unsafe { O::temporal_not_equal_of(self.inner(), other) }
            }

            /// Return the spatiotemporal boxes of a temporal geo split with respect to a time grid.
            #[doc(alias = "tgeo_time_boxes")]
            pub fn time_boxes(
                &self,
                duration: TimeDelta,
                torigin: DateTime<Utc>,
                bitmatrix: impl Into<bool>,
                border_inc: impl Into<bool>,
            ) -> Vec<STBox> {
                let duration = crate::utils::create_interval(duration);
                let mut count: i32 = 0;
                STBox::from_block(
                    unsafe {
                        meos_call!(meos_sys::tgeo_time_boxes(
                            self.inner(),
                            &raw const duration,
                            crate::utils::to_meos_timestamp(&torigin),
                            bitmatrix.into(),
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

            /// Convert a spatiotemporal value into a spatiotemporal box.
            #[doc(alias = "tspatial_to_stbox")]
            pub fn to_stbox(&self) -> STBox {
                STBox::from_inner(unsafe { meos_call!(meos_sys::tspatial_to_stbox(self.inner())) })
            }

            /// Return a temporal geography point from a temporal geography.
            #[doc(alias = "tgeography_to_tgeogpoint")]
            pub fn to_tgeogpoint(&self) -> TGeogPoint {
                crate::factory::<TGeogPoint>(unsafe {
                    meos_call!(meos_sys::tgeography_to_tgeogpoint(self.inner()))
                })
            }

            /// Return a temporal geometry from to a temporal geography.
            #[doc(alias = "tgeography_to_tgeometry")]
            pub fn to_tgeometry(&self) -> TGeometry {
                crate::factory::<TGeometry>(unsafe {
                    meos_call!(meos_sys::tgeography_to_tgeometry(self.inner()))
                })
            }

            /// Return the bounding period of a temporal value.
            #[doc(alias = "temporal_to_tstzspan")]
            pub fn to_tstzspan(&self) -> TsTzSpan {
                TsTzSpan::from_inner(unsafe {
                    meos_call!(meos_sys::temporal_to_tstzspan(self.inner()))
                })
            }

            /// Return a temporal value with the precision set to time bins.
            #[doc(alias = "temporal_tprecision")]
            pub fn tprecision(&self, duration: TimeDelta, torigin: DateTime<Utc>) -> TGeography {
                let duration = crate::utils::create_interval(duration);
                crate::factory::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_tprecision(
                        self.inner(),
                        &raw const duration,
                        crate::utils::to_meos_timestamp(&torigin)
                    ))
                })
            }

            /// Return a spatiotemporal value transformed to another SRID using a pipeline.
            #[doc(alias = "tspatial_transform_pipeline")]
            pub fn transform_pipeline(
                &self,
                pipelinestr: &str,
                srid: impl Into<i32>,
                is_forward: impl Into<bool>,
            ) -> TGeography {
                let pipelinestr =
                    std::ffi::CString::new(pipelinestr).expect("a C string holds no NUL");
                crate::factory::<TGeography>(unsafe {
                    meos_call!(meos_sys::tspatial_transform_pipeline(
                        self.inner(),
                        pipelinestr.as_ptr(),
                        srid.into(),
                        is_forward.into()
                    ))
                })
            }

            /// Return a temporal geo translated by the given offsets.
            #[doc(alias = "tgeo_translate")]
            pub fn translate(
                &self,
                deltax: impl Into<f64>,
                deltay: impl Into<f64>,
                deltaz: impl Into<f64>,
            ) -> TGeography {
                crate::factory::<TGeography>(unsafe {
                    meos_call!(meos_sys::tgeo_translate(
                        self.inner(),
                        deltax.into(),
                        deltay.into(),
                        deltaz.into()
                    ))
                })
            }

            /// Return a temporal geo translated and then scaled.
            #[doc(alias = "tgeo_transscale")]
            pub fn transscale(
                &self,
                deltax: impl Into<f64>,
                deltay: impl Into<f64>,
                xfactor: impl Into<f64>,
                yfactor: impl Into<f64>,
            ) -> TGeography {
                crate::factory::<TGeography>(unsafe {
                    meos_call!(meos_sys::tgeo_transscale(
                        self.inner(),
                        deltax.into(),
                        deltay.into(),
                        xfactor.into(),
                        yfactor.into()
                    ))
                })
            }

            /// Return a temporal value sampled according to time bins.
            #[doc(alias = "temporal_tsample")]
            pub fn tsample(
                &self,
                duration: TimeDelta,
                torigin: DateTime<Utc>,
                interp: &str,
            ) -> Option<TGeography> {
                let duration = crate::utils::create_interval(duration);
                let interp = std::ffi::CString::new(interp).expect("a C string holds no NUL");
                crate::factory_or_none::<TGeography>(unsafe {
                    meos_call!(meos_sys::temporal_tsample(
                        self.inner(),
                        &raw const duration,
                        crate::utils::to_meos_timestamp(&torigin),
                        meos_sys::interptype_from_string(interp.as_ptr())
                    ))
                })
            }

            /// Return true if the end instant of a temporal value is inclusive.
            #[doc(alias = "temporal_upper_inc")]
            pub fn upper_inc(&self) -> bool {
                unsafe { meos_call!(meos_sys::temporal_upper_inc(self.inner())) }
            }
        }
    };
}

tgeography_members!(TGeography);
tgeography_members!(TGeographyInstant);
tgeography_members!(TGeographySequence);
tgeography_members!(TGeographySequenceSet);
