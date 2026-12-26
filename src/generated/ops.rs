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

//! The operations of several operand types: `span.adjacent(1.5)` and
//! `span.adjacent(&other)` are one method, bound by the trait of its operation.
// The documentation of each member is the catalog's prose.
#![allow(clippy::doc_markdown)]

use super::{
    BigIntSet, BigIntSpan, BigIntSpanSet, DateSet, DateSpan, DateSpanSet, FloatSet, FloatSpan,
    FloatSpanSet, IntSet, IntSpan, IntSpanSet, STBox, TBox, TextSet, TsTzSet, TsTzSpan,
    TsTzSpanSet,
};
use crate::{
    TBool, TBoolInstant, TBoolSequence, TBoolSequenceSet, TFloat, TFloatInstant, TFloatSequence,
    TFloatSequenceSet, TInt, TIntInstant, TIntSequence, TIntSequenceSet, TText, TTextInstant,
    TTextSequence, TTextSequenceSet, Temporal as _,
};
#[cfg(feature = "geos")]
use crate::{
    TGeogPoint, TGeogPointInstant, TGeogPointSequence, TGeogPointSequenceSet, TGeography,
    TGeographyInstant, TGeographySequence, TGeographySequenceSet, TGeomPoint, TGeomPointInstant,
    TGeomPointSequence, TGeomPointSequenceSet, TGeometry, TGeometryInstant, TGeometrySequence,
    TGeometrySequenceSet,
};
use chrono::{DateTime, NaiveDate, TimeDelta, Utc};

/// A class whose members take an operand of several types: `Ptr` is the MEOS
/// pointer each of its types answers with `inner()`, the receiver of the operation.
pub trait Class {
    /// The receiver's pointer.
    type Ptr;
}

impl Class for BigIntSet {
    type Ptr = *const meos_sys::Set;
}

impl Class for BigIntSpan {
    type Ptr = *const meos_sys::Span;
}

impl Class for BigIntSpanSet {
    type Ptr = *const meos_sys::SpanSet;
}

impl Class for DateSet {
    type Ptr = *const meos_sys::Set;
}

impl Class for DateSpan {
    type Ptr = *const meos_sys::Span;
}

impl Class for DateSpanSet {
    type Ptr = *const meos_sys::SpanSet;
}

impl Class for FloatSet {
    type Ptr = *const meos_sys::Set;
}

impl Class for FloatSpan {
    type Ptr = *const meos_sys::Span;
}

impl Class for FloatSpanSet {
    type Ptr = *const meos_sys::SpanSet;
}

impl Class for IntSet {
    type Ptr = *const meos_sys::Set;
}

impl Class for IntSpan {
    type Ptr = *const meos_sys::Span;
}

impl Class for IntSpanSet {
    type Ptr = *const meos_sys::SpanSet;
}

impl Class for STBox {
    type Ptr = *const meos_sys::STBox;
}

impl Class for TBool {
    type Ptr = *const meos_sys::Temporal;
}

impl Class for TBox {
    type Ptr = *const meos_sys::TBox;
}

impl Class for TFloat {
    type Ptr = *const meos_sys::Temporal;
}

#[cfg(feature = "geos")]
impl Class for TGeogPoint {
    type Ptr = *const meos_sys::Temporal;
}

#[cfg(feature = "geos")]
impl Class for TGeography {
    type Ptr = *const meos_sys::Temporal;
}

#[cfg(feature = "geos")]
impl Class for TGeomPoint {
    type Ptr = *const meos_sys::Temporal;
}

#[cfg(feature = "geos")]
impl Class for TGeometry {
    type Ptr = *const meos_sys::Temporal;
}

impl Class for TInt {
    type Ptr = *const meos_sys::Temporal;
}

impl Class for TText {
    type Ptr = *const meos_sys::Temporal;
}

impl Class for TextSet {
    type Ptr = *const meos_sys::Set;
}

impl Class for TsTzSet {
    type Ptr = *const meos_sys::Set;
}

impl Class for TsTzSpan {
    type Ptr = *const meos_sys::Span;
}

impl Class for TsTzSpanSet {
    type Ptr = *const meos_sys::SpanSet;
}

/// The operand types `a_contains` takes, each with its own answer.
pub trait AContains<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `a_contains` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn a_contains_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl AContains<TGeometry> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn a_contains_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(acontains_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AContains<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn a_contains_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(acontains_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AContains<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn a_contains_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(acontains_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AContains<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn a_contains_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(acontains_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AContains<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn a_contains_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(acontains_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `a_covers` takes, each with its own answer.
pub trait ACovers<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `a_covers` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn a_covers_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl ACovers<TGeometry> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn a_covers_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(acovers_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ACovers<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn a_covers_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(acovers_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ACovers<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn a_covers_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(acovers_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ACovers<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn a_covers_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(acovers_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ACovers<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn a_covers_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(acovers_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `a_disjoint` takes, each with its own answer.
pub trait ADisjoint<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `a_disjoint` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn a_disjoint_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl ADisjoint<TGeomPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn a_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(adisjoint_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ADisjoint<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<bool>;
    unsafe fn a_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ADisjoint<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<bool>;
    unsafe fn a_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ADisjoint<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<bool>;
    unsafe fn a_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ADisjoint<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ADisjoint<TGeogPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn a_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(adisjoint_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ADisjoint<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<bool>;
    unsafe fn a_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ADisjoint<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<bool>;
    unsafe fn a_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ADisjoint<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<bool>;
    unsafe fn a_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ADisjoint<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ADisjoint<TGeometry> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn a_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(adisjoint_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ADisjoint<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn a_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ADisjoint<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn a_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ADisjoint<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn a_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ADisjoint<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn a_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ADisjoint<TGeography> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn a_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(adisjoint_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ADisjoint<TGeography> for &'_ TGeography {
    type Output = Option<bool>;
    unsafe fn a_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ADisjoint<TGeography> for &'_ TGeographyInstant {
    type Output = Option<bool>;
    unsafe fn a_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ADisjoint<TGeography> for &'_ TGeographySequence {
    type Output = Option<bool>;
    unsafe fn a_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ADisjoint<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<bool>;
    unsafe fn a_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `a_equal` takes, each with its own answer.
pub trait AEqual<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `a_equal` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn a_equal_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl AEqual<TBool> for bool {
    type Output = bool;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let b = other;
        meos!(always_eq_tbool_bool(receiver, b))
    }
}

impl AEqual<TBool> for &'_ bool {
    type Output = bool;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let b = *other;
        meos!(always_eq_tbool_bool(receiver, b))
    }
}

impl AEqual<TBool> for &'_ TBool {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AEqual<TBool> for &'_ TBoolInstant {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AEqual<TBool> for &'_ TBoolSequence {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AEqual<TBool> for &'_ TBoolSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AEqual<TText> for &'_ str {
    type Output = bool;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(always_eq_ttext_text(receiver, txt))
    }
}

impl AEqual<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AEqual<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AEqual<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AEqual<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AEqual<TInt> for i32 {
    type Output = bool;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(always_eq_tint_int(receiver, i))
    }
}

impl AEqual<TInt> for &'_ i32 {
    type Output = bool;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(always_eq_tint_int(receiver, i))
    }
}

impl AEqual<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AEqual<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AEqual<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AEqual<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AEqual<TFloat> for f64 {
    type Output = bool;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(always_eq_tfloat_float(receiver, d))
    }
}

impl AEqual<TFloat> for &'_ f64 {
    type Output = bool;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(always_eq_tfloat_float(receiver, d))
    }
}

impl AEqual<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AEqual<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AEqual<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AEqual<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AEqual<TGeomPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(always_eq_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AEqual<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AEqual<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AEqual<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AEqual<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AEqual<TGeogPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(always_eq_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AEqual<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AEqual<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AEqual<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AEqual<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AEqual<TGeometry> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(always_eq_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AEqual<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AEqual<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AEqual<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AEqual<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AEqual<TGeography> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(always_eq_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AEqual<TGeography> for &'_ TGeography {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AEqual<TGeography> for &'_ TGeographyInstant {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AEqual<TGeography> for &'_ TGeographySequence {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AEqual<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<bool>;
    unsafe fn a_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `a_greater_equal` takes, each with its own answer.
pub trait AGreaterEqual<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `a_greater_equal` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn a_greater_equal_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl AGreaterEqual<TText> for &'_ str {
    type Output = bool;
    unsafe fn a_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(always_ge_ttext_text(receiver, txt))
    }
}

impl AGreaterEqual<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn a_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AGreaterEqual<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn a_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AGreaterEqual<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn a_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AGreaterEqual<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AGreaterEqual<TInt> for i32 {
    type Output = bool;
    unsafe fn a_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(always_ge_tint_int(receiver, i))
    }
}

impl AGreaterEqual<TInt> for &'_ i32 {
    type Output = bool;
    unsafe fn a_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(always_ge_tint_int(receiver, i))
    }
}

impl AGreaterEqual<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn a_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AGreaterEqual<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn a_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AGreaterEqual<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn a_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AGreaterEqual<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AGreaterEqual<TFloat> for f64 {
    type Output = bool;
    unsafe fn a_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(always_ge_tfloat_float(receiver, d))
    }
}

impl AGreaterEqual<TFloat> for &'_ f64 {
    type Output = bool;
    unsafe fn a_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(always_ge_tfloat_float(receiver, d))
    }
}

impl AGreaterEqual<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn a_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AGreaterEqual<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn a_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AGreaterEqual<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn a_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AGreaterEqual<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `a_greater_than` takes, each with its own answer.
pub trait AGreaterThan<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `a_greater_than` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn a_greater_than_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl AGreaterThan<TText> for &'_ str {
    type Output = bool;
    unsafe fn a_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(always_gt_ttext_text(receiver, txt))
    }
}

impl AGreaterThan<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn a_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AGreaterThan<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn a_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AGreaterThan<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn a_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AGreaterThan<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AGreaterThan<TInt> for i32 {
    type Output = bool;
    unsafe fn a_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(always_gt_tint_int(receiver, i))
    }
}

impl AGreaterThan<TInt> for &'_ i32 {
    type Output = bool;
    unsafe fn a_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(always_gt_tint_int(receiver, i))
    }
}

impl AGreaterThan<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn a_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AGreaterThan<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn a_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AGreaterThan<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn a_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AGreaterThan<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AGreaterThan<TFloat> for f64 {
    type Output = bool;
    unsafe fn a_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(always_gt_tfloat_float(receiver, d))
    }
}

impl AGreaterThan<TFloat> for &'_ f64 {
    type Output = bool;
    unsafe fn a_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(always_gt_tfloat_float(receiver, d))
    }
}

impl AGreaterThan<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn a_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AGreaterThan<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn a_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AGreaterThan<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn a_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AGreaterThan<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `a_intersects` takes, each with its own answer.
pub trait AIntersects<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `a_intersects` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn a_intersects_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl AIntersects<TGeomPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn a_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(aintersects_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AIntersects<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<bool>;
    unsafe fn a_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(aintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AIntersects<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<bool>;
    unsafe fn a_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(aintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AIntersects<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<bool>;
    unsafe fn a_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(aintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AIntersects<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(aintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AIntersects<TGeogPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn a_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(aintersects_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AIntersects<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<bool>;
    unsafe fn a_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(aintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AIntersects<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<bool>;
    unsafe fn a_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(aintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AIntersects<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<bool>;
    unsafe fn a_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(aintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AIntersects<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(aintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AIntersects<TGeometry> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn a_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(aintersects_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AIntersects<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn a_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(aintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AIntersects<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn a_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(aintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AIntersects<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn a_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(aintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AIntersects<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn a_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(aintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AIntersects<TGeography> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn a_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(aintersects_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AIntersects<TGeography> for &'_ TGeography {
    type Output = Option<bool>;
    unsafe fn a_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(aintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AIntersects<TGeography> for &'_ TGeographyInstant {
    type Output = Option<bool>;
    unsafe fn a_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(aintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AIntersects<TGeography> for &'_ TGeographySequence {
    type Output = Option<bool>;
    unsafe fn a_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(aintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AIntersects<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<bool>;
    unsafe fn a_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(aintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `a_less_equal` takes, each with its own answer.
pub trait ALessEqual<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `a_less_equal` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn a_less_equal_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl ALessEqual<TText> for &'_ str {
    type Output = bool;
    unsafe fn a_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(always_le_ttext_text(receiver, txt))
    }
}

impl ALessEqual<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn a_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ALessEqual<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn a_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ALessEqual<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn a_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ALessEqual<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ALessEqual<TInt> for i32 {
    type Output = bool;
    unsafe fn a_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(always_le_tint_int(receiver, i))
    }
}

impl ALessEqual<TInt> for &'_ i32 {
    type Output = bool;
    unsafe fn a_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(always_le_tint_int(receiver, i))
    }
}

impl ALessEqual<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn a_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ALessEqual<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn a_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ALessEqual<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn a_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ALessEqual<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ALessEqual<TFloat> for f64 {
    type Output = bool;
    unsafe fn a_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(always_le_tfloat_float(receiver, d))
    }
}

impl ALessEqual<TFloat> for &'_ f64 {
    type Output = bool;
    unsafe fn a_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(always_le_tfloat_float(receiver, d))
    }
}

impl ALessEqual<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn a_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ALessEqual<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn a_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ALessEqual<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn a_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ALessEqual<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `a_less_than` takes, each with its own answer.
pub trait ALessThan<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `a_less_than` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn a_less_than_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl ALessThan<TText> for &'_ str {
    type Output = bool;
    unsafe fn a_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(always_lt_ttext_text(receiver, txt))
    }
}

impl ALessThan<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn a_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ALessThan<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn a_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ALessThan<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn a_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ALessThan<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ALessThan<TInt> for i32 {
    type Output = bool;
    unsafe fn a_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(always_lt_tint_int(receiver, i))
    }
}

impl ALessThan<TInt> for &'_ i32 {
    type Output = bool;
    unsafe fn a_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(always_lt_tint_int(receiver, i))
    }
}

impl ALessThan<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn a_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ALessThan<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn a_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ALessThan<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn a_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ALessThan<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ALessThan<TFloat> for f64 {
    type Output = bool;
    unsafe fn a_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(always_lt_tfloat_float(receiver, d))
    }
}

impl ALessThan<TFloat> for &'_ f64 {
    type Output = bool;
    unsafe fn a_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(always_lt_tfloat_float(receiver, d))
    }
}

impl ALessThan<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn a_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ALessThan<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn a_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ALessThan<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn a_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ALessThan<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `a_not_equal` takes, each with its own answer.
pub trait ANotEqual<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `a_not_equal` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn a_not_equal_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl ANotEqual<TBool> for bool {
    type Output = bool;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let b = other;
        meos!(always_ne_tbool_bool(receiver, b))
    }
}

impl ANotEqual<TBool> for &'_ bool {
    type Output = bool;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let b = *other;
        meos!(always_ne_tbool_bool(receiver, b))
    }
}

impl ANotEqual<TBool> for &'_ TBool {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ANotEqual<TBool> for &'_ TBoolInstant {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ANotEqual<TBool> for &'_ TBoolSequence {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ANotEqual<TBool> for &'_ TBoolSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ANotEqual<TText> for &'_ str {
    type Output = bool;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(always_ne_ttext_text(receiver, txt))
    }
}

impl ANotEqual<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ANotEqual<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ANotEqual<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ANotEqual<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ANotEqual<TInt> for i32 {
    type Output = bool;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(always_ne_tint_int(receiver, i))
    }
}

impl ANotEqual<TInt> for &'_ i32 {
    type Output = bool;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(always_ne_tint_int(receiver, i))
    }
}

impl ANotEqual<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ANotEqual<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ANotEqual<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ANotEqual<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ANotEqual<TFloat> for f64 {
    type Output = bool;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(always_ne_tfloat_float(receiver, d))
    }
}

impl ANotEqual<TFloat> for &'_ f64 {
    type Output = bool;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(always_ne_tfloat_float(receiver, d))
    }
}

impl ANotEqual<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ANotEqual<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ANotEqual<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ANotEqual<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ANotEqual<TGeomPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(always_ne_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ANotEqual<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ANotEqual<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ANotEqual<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ANotEqual<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ANotEqual<TGeogPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(always_ne_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ANotEqual<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ANotEqual<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ANotEqual<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ANotEqual<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ANotEqual<TGeometry> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(always_ne_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ANotEqual<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ANotEqual<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ANotEqual<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ANotEqual<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ANotEqual<TGeography> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(always_ne_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ANotEqual<TGeography> for &'_ TGeography {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ANotEqual<TGeography> for &'_ TGeographyInstant {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ANotEqual<TGeography> for &'_ TGeographySequence {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ANotEqual<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<bool>;
    unsafe fn a_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `a_overlaps` takes, each with its own answer.
pub trait AOverlaps<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `a_overlaps` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn a_overlaps_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl AOverlaps<TBool> for &'_ TsTzSpan {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(always_overlaps_temporal_tstzspan(receiver, s.inner())[no_answer])
    }
}

impl AOverlaps<TBool> for &'_ TsTzSpanSet {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(always_overlaps_temporal_tstzspanset(receiver, ss.inner())[no_answer])
    }
}

impl AOverlaps<TBool> for &'_ TBool {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AOverlaps<TBool> for &'_ TBoolInstant {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AOverlaps<TBool> for &'_ TBoolSequence {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AOverlaps<TBool> for &'_ TBoolSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AOverlaps<TText> for &'_ TsTzSpan {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(always_overlaps_temporal_tstzspan(receiver, s.inner())[no_answer])
    }
}

impl AOverlaps<TText> for &'_ TsTzSpanSet {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(always_overlaps_temporal_tstzspanset(receiver, ss.inner())[no_answer])
    }
}

impl AOverlaps<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AOverlaps<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AOverlaps<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AOverlaps<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AOverlaps<TInt> for &'_ TBox {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(always_overlaps_tnumber_tbox(receiver, bbox.inner())[no_answer])
    }
}

impl AOverlaps<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AOverlaps<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AOverlaps<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AOverlaps<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AOverlaps<TFloat> for &'_ TBox {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(always_overlaps_tnumber_tbox(receiver, bbox.inner())[no_answer])
    }
}

impl AOverlaps<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AOverlaps<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AOverlaps<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AOverlaps<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AOverlaps<TGeomPoint> for &'_ STBox {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(always_overlaps_tgeo_stbox(receiver, bbox.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AOverlaps<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AOverlaps<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AOverlaps<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AOverlaps<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AOverlaps<TGeogPoint> for &'_ STBox {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(always_overlaps_tgeo_stbox(receiver, bbox.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AOverlaps<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AOverlaps<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AOverlaps<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AOverlaps<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AOverlaps<TGeometry> for &'_ STBox {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(always_overlaps_tgeo_stbox(receiver, bbox.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AOverlaps<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AOverlaps<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AOverlaps<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AOverlaps<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AOverlaps<TGeography> for &'_ STBox {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(always_overlaps_tgeo_stbox(receiver, bbox.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AOverlaps<TGeography> for &'_ TGeography {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AOverlaps<TGeography> for &'_ TGeographyInstant {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AOverlaps<TGeography> for &'_ TGeographySequence {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AOverlaps<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<bool>;
    unsafe fn a_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `a_touches` takes, each with its own answer.
pub trait ATouches<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `a_touches` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn a_touches_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl ATouches<TGeometry> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn a_touches_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(atouches_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ATouches<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn a_touches_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(atouches_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ATouches<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn a_touches_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(atouches_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ATouches<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn a_touches_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(atouches_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ATouches<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn a_touches_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(atouches_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `above` takes, each with its own answer.
pub trait Above<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `above` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn above_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl Above<TGeomPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn above_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(above_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Above<TGeomPoint> for &'_ TGeomPoint {
    type Output = bool;
    unsafe fn above_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(above_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Above<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = bool;
    unsafe fn above_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(above_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Above<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = bool;
    unsafe fn above_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(above_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Above<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = bool;
    unsafe fn above_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(above_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Above<TGeogPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn above_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(above_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Above<TGeogPoint> for &'_ TGeogPoint {
    type Output = bool;
    unsafe fn above_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(above_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Above<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = bool;
    unsafe fn above_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(above_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Above<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = bool;
    unsafe fn above_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(above_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Above<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = bool;
    unsafe fn above_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(above_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Above<TGeometry> for &'_ STBox {
    type Output = bool;
    unsafe fn above_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(above_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Above<TGeometry> for &'_ TGeometry {
    type Output = bool;
    unsafe fn above_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(above_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Above<TGeometry> for &'_ TGeometryInstant {
    type Output = bool;
    unsafe fn above_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(above_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Above<TGeometry> for &'_ TGeometrySequence {
    type Output = bool;
    unsafe fn above_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(above_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Above<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = bool;
    unsafe fn above_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(above_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Above<TGeography> for &'_ STBox {
    type Output = bool;
    unsafe fn above_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(above_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Above<TGeography> for &'_ TGeography {
    type Output = bool;
    unsafe fn above_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(above_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Above<TGeography> for &'_ TGeographyInstant {
    type Output = bool;
    unsafe fn above_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(above_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Above<TGeography> for &'_ TGeographySequence {
    type Output = bool;
    unsafe fn above_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(above_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Above<TGeography> for &'_ TGeographySequenceSet {
    type Output = bool;
    unsafe fn above_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(above_tspatial_tspatial(receiver, temp2.inner()))
    }
}

/// The operand types `adjacent` takes, each with its own answer.
pub trait Adjacent<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `adjacent` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn adjacent_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl Adjacent<BigIntSpan> for i64 {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        meos!(adjacent_span_bigint(receiver, i))
    }
}

impl Adjacent<BigIntSpan> for &'_ i64 {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        meos!(adjacent_span_bigint(receiver, i))
    }
}

impl Adjacent<BigIntSpan> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(adjacent_span_span(receiver, s2.inner()))
    }
}

impl Adjacent<BigIntSpan> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(adjacent_span_spanset(receiver, ss.inner()))
    }
}

impl Adjacent<DateSpan> for NaiveDate {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        meos!(adjacent_span_date(receiver, d))
    }
}

impl Adjacent<DateSpan> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        meos!(adjacent_span_date(receiver, d))
    }
}

impl Adjacent<DateSpan> for &'_ DateSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(adjacent_span_span(receiver, s2.inner()))
    }
}

impl Adjacent<DateSpan> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(adjacent_span_spanset(receiver, ss.inner()))
    }
}

impl Adjacent<FloatSpan> for f64 {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        meos!(adjacent_span_float(receiver, d))
    }
}

impl Adjacent<FloatSpan> for &'_ f64 {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        meos!(adjacent_span_float(receiver, d))
    }
}

impl Adjacent<FloatSpan> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(adjacent_span_span(receiver, s2.inner()))
    }
}

impl Adjacent<FloatSpan> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(adjacent_span_spanset(receiver, ss.inner()))
    }
}

impl Adjacent<IntSpan> for i32 {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        meos!(adjacent_span_int(receiver, i))
    }
}

impl Adjacent<IntSpan> for &'_ i32 {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        meos!(adjacent_span_int(receiver, i))
    }
}

impl Adjacent<IntSpan> for &'_ IntSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(adjacent_span_span(receiver, s2.inner()))
    }
}

impl Adjacent<IntSpan> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(adjacent_span_spanset(receiver, ss.inner()))
    }
}

impl Adjacent<TsTzSpan> for DateTime<Utc> {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = other;
        meos!(adjacent_span_timestamptz(receiver, t))
    }
}

impl Adjacent<TsTzSpan> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = *other;
        meos!(adjacent_span_timestamptz(receiver, t))
    }
}

impl Adjacent<TsTzSpan> for &'_ TBox {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        meos!(adjacent_tstzspan_tbox(receiver, bbox.inner()))
    }
}

impl Adjacent<TsTzSpan> for &'_ STBox {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        meos!(adjacent_tstzspan_stbox(receiver, bbox.inner()))
    }
}

impl Adjacent<TsTzSpan> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(adjacent_span_span(receiver, s2.inner()))
    }
}

impl Adjacent<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(adjacent_span_spanset(receiver, ss.inner()))
    }
}

impl Adjacent<BigIntSpanSet> for i64 {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        meos!(adjacent_spanset_bigint(receiver, i))
    }
}

impl Adjacent<BigIntSpanSet> for &'_ i64 {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        meos!(adjacent_spanset_bigint(receiver, i))
    }
}

impl Adjacent<BigIntSpanSet> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(adjacent_spanset_span(receiver, s.inner()))
    }
}

impl Adjacent<BigIntSpanSet> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(adjacent_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Adjacent<DateSpanSet> for NaiveDate {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        meos!(adjacent_spanset_date(receiver, d))
    }
}

impl Adjacent<DateSpanSet> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        meos!(adjacent_spanset_date(receiver, d))
    }
}

impl Adjacent<DateSpanSet> for &'_ DateSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(adjacent_spanset_span(receiver, s.inner()))
    }
}

impl Adjacent<DateSpanSet> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(adjacent_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Adjacent<FloatSpanSet> for f64 {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        meos!(adjacent_spanset_float(receiver, d))
    }
}

impl Adjacent<FloatSpanSet> for &'_ f64 {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        meos!(adjacent_spanset_float(receiver, d))
    }
}

impl Adjacent<FloatSpanSet> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(adjacent_spanset_span(receiver, s.inner()))
    }
}

impl Adjacent<FloatSpanSet> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(adjacent_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Adjacent<IntSpanSet> for i32 {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        meos!(adjacent_spanset_int(receiver, i))
    }
}

impl Adjacent<IntSpanSet> for &'_ i32 {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        meos!(adjacent_spanset_int(receiver, i))
    }
}

impl Adjacent<IntSpanSet> for &'_ IntSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(adjacent_spanset_span(receiver, s.inner()))
    }
}

impl Adjacent<IntSpanSet> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(adjacent_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Adjacent<TsTzSpanSet> for DateTime<Utc> {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = other;
        meos!(adjacent_spanset_timestamptz(receiver, t))
    }
}

impl Adjacent<TsTzSpanSet> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = *other;
        meos!(adjacent_spanset_timestamptz(receiver, t))
    }
}

impl Adjacent<TsTzSpanSet> for &'_ TBox {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        meos!(adjacent_tstzspanset_tbox(receiver, bbox.inner()))
    }
}

impl Adjacent<TsTzSpanSet> for &'_ STBox {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        meos!(adjacent_tstzspanset_stbox(receiver, bbox.inner()))
    }
}

impl Adjacent<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(adjacent_spanset_span(receiver, s.inner()))
    }
}

impl Adjacent<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(adjacent_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Adjacent<STBox> for &'_ STBox {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let box2 = other;
        meos!(adjacent_stbox_stbox(receiver, box2.inner()))
    }
}

impl Adjacent<STBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let s = other;
        meos!(adjacent_stbox_tstzspan(receiver, s.inner()))
    }
}

impl Adjacent<STBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let ss = other;
        meos!(adjacent_stbox_tstzspanset(receiver, ss.inner()))
    }
}

impl Adjacent<TBox> for &'_ TBox {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let box2 = other;
        meos!(adjacent_tbox_tbox(receiver, box2.inner()))
    }
}

impl Adjacent<TBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let s = other;
        meos!(adjacent_tbox_tstzspan(receiver, s.inner()))
    }
}

impl Adjacent<TBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let ss = other;
        meos!(adjacent_tbox_tstzspanset(receiver, ss.inner()))
    }
}

impl Adjacent<TBool> for &'_ TBool {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Adjacent<TBool> for &'_ TBoolInstant {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Adjacent<TBool> for &'_ TBoolSequence {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Adjacent<TBool> for &'_ TBoolSequenceSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Adjacent<TBool> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(adjacent_temporal_tstzspan(receiver, s.inner()))
    }
}

impl Adjacent<TBool> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(adjacent_temporal_tstzspanset(receiver, ss.inner()))
    }
}

impl Adjacent<TText> for &'_ TText {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Adjacent<TText> for &'_ TTextInstant {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Adjacent<TText> for &'_ TTextSequence {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Adjacent<TText> for &'_ TTextSequenceSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Adjacent<TText> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(adjacent_temporal_tstzspan(receiver, s.inner()))
    }
}

impl Adjacent<TText> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(adjacent_temporal_tstzspanset(receiver, ss.inner()))
    }
}

impl Adjacent<TInt> for &'_ IntSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(adjacent_tnumber_numspan(receiver, s.inner()))
    }
}

impl Adjacent<TInt> for &'_ TBox {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(adjacent_tnumber_tbox(receiver, bbox.inner()))
    }
}

impl Adjacent<TInt> for &'_ TInt {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Adjacent<TInt> for &'_ TIntInstant {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Adjacent<TInt> for &'_ TIntSequence {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Adjacent<TInt> for &'_ TIntSequenceSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Adjacent<TInt> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(adjacent_temporal_tstzspan(receiver, s.inner()))
    }
}

impl Adjacent<TInt> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(adjacent_temporal_tstzspanset(receiver, ss.inner()))
    }
}

impl Adjacent<TFloat> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(adjacent_tnumber_numspan(receiver, s.inner()))
    }
}

impl Adjacent<TFloat> for &'_ TBox {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(adjacent_tnumber_tbox(receiver, bbox.inner()))
    }
}

impl Adjacent<TFloat> for &'_ TFloat {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Adjacent<TFloat> for &'_ TFloatInstant {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Adjacent<TFloat> for &'_ TFloatSequence {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Adjacent<TFloat> for &'_ TFloatSequenceSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Adjacent<TFloat> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(adjacent_temporal_tstzspan(receiver, s.inner()))
    }
}

impl Adjacent<TFloat> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(adjacent_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeomPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(adjacent_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeomPoint> for &'_ TGeomPoint {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeomPoint> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(adjacent_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeomPoint> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(adjacent_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeogPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(adjacent_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeogPoint> for &'_ TGeogPoint {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeogPoint> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(adjacent_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeogPoint> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(adjacent_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeometry> for &'_ STBox {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(adjacent_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeometry> for &'_ TGeometry {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeometry> for &'_ TGeometryInstant {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeometry> for &'_ TGeometrySequence {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeometry> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(adjacent_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeometry> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(adjacent_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeography> for &'_ STBox {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(adjacent_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeography> for &'_ TGeography {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeography> for &'_ TGeographyInstant {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeography> for &'_ TGeographySequence {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeography> for &'_ TGeographySequenceSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adjacent_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeography> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(adjacent_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl Adjacent<TGeography> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(adjacent_temporal_tstzspanset(receiver, ss.inner()))
    }
}

/// The operand types `after` takes, each with its own answer.
pub trait After<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `after` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn after_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl After<DateSet> for NaiveDate {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        meos!(after_set_date(receiver, d))
    }
}

impl After<DateSet> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        meos!(after_set_date(receiver, d))
    }
}

impl After<DateSet> for &'_ DateSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(right_set_set(receiver, s2.inner()))
    }
}

impl After<TsTzSet> for DateTime<Utc> {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = other;
        meos!(after_set_timestamptz(receiver, t))
    }
}

impl After<TsTzSet> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = *other;
        meos!(after_set_timestamptz(receiver, t))
    }
}

impl After<TsTzSet> for &'_ TsTzSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(right_set_set(receiver, s2.inner()))
    }
}

impl After<DateSpan> for NaiveDate {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        meos!(after_span_date(receiver, d))
    }
}

impl After<DateSpan> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        meos!(after_span_date(receiver, d))
    }
}

impl After<DateSpan> for &'_ DateSpan {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(right_span_span(receiver, s2.inner()))
    }
}

impl After<DateSpan> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(right_span_spanset(receiver, ss.inner()))
    }
}

impl After<TsTzSpan> for DateTime<Utc> {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = other;
        meos!(after_span_timestamptz(receiver, t))
    }
}

impl After<TsTzSpan> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = *other;
        meos!(after_span_timestamptz(receiver, t))
    }
}

impl After<TsTzSpan> for &'_ TBox {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        meos!(after_tstzspan_tbox(receiver, bbox.inner()))
    }
}

impl After<TsTzSpan> for &'_ STBox {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        meos!(after_tstzspan_stbox(receiver, bbox.inner()))
    }
}

impl After<TsTzSpan> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(right_span_span(receiver, s2.inner()))
    }
}

impl After<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(right_span_spanset(receiver, ss.inner()))
    }
}

impl After<DateSpanSet> for NaiveDate {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        meos!(after_spanset_date(receiver, d))
    }
}

impl After<DateSpanSet> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        meos!(after_spanset_date(receiver, d))
    }
}

impl After<DateSpanSet> for &'_ DateSpan {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(right_spanset_span(receiver, s.inner()))
    }
}

impl After<DateSpanSet> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(right_spanset_spanset(receiver, ss2.inner()))
    }
}

impl After<TsTzSpanSet> for DateTime<Utc> {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = other;
        meos!(after_spanset_timestamptz(receiver, t))
    }
}

impl After<TsTzSpanSet> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = *other;
        meos!(after_spanset_timestamptz(receiver, t))
    }
}

impl After<TsTzSpanSet> for &'_ TBox {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        meos!(after_tstzspanset_tbox(receiver, bbox.inner()))
    }
}

impl After<TsTzSpanSet> for &'_ STBox {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        meos!(after_tstzspanset_stbox(receiver, bbox.inner()))
    }
}

impl After<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(right_spanset_span(receiver, s.inner()))
    }
}

impl After<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(right_spanset_spanset(receiver, ss2.inner()))
    }
}

impl After<STBox> for &'_ STBox {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let box2 = other;
        meos!(after_stbox_stbox(receiver, box2.inner()))
    }
}

impl After<STBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let s = other;
        meos!(after_stbox_tstzspan(receiver, s.inner()))
    }
}

impl After<STBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let ss = other;
        meos!(after_stbox_tstzspanset(receiver, ss.inner()))
    }
}

impl After<TBox> for &'_ TBox {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let box2 = other;
        meos!(after_tbox_tbox(receiver, box2.inner()))
    }
}

impl After<TBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let s = other;
        meos!(after_tbox_tstzspan(receiver, s.inner()))
    }
}

impl After<TBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let ss = other;
        meos!(after_tbox_tstzspanset(receiver, ss.inner()))
    }
}

impl After<TBool> for &'_ TBool {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_temporal_temporal(receiver, temp2.inner()))
    }
}

impl After<TBool> for &'_ TBoolInstant {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_temporal_temporal(receiver, temp2.inner()))
    }
}

impl After<TBool> for &'_ TBoolSequence {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_temporal_temporal(receiver, temp2.inner()))
    }
}

impl After<TBool> for &'_ TBoolSequenceSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_temporal_temporal(receiver, temp2.inner()))
    }
}

impl After<TBool> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(after_temporal_tstzspan(receiver, s.inner()))
    }
}

impl After<TBool> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(after_temporal_tstzspanset(receiver, ss.inner()))
    }
}

impl After<TText> for &'_ TText {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_temporal_temporal(receiver, temp2.inner()))
    }
}

impl After<TText> for &'_ TTextInstant {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_temporal_temporal(receiver, temp2.inner()))
    }
}

impl After<TText> for &'_ TTextSequence {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_temporal_temporal(receiver, temp2.inner()))
    }
}

impl After<TText> for &'_ TTextSequenceSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_temporal_temporal(receiver, temp2.inner()))
    }
}

impl After<TText> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(after_temporal_tstzspan(receiver, s.inner()))
    }
}

impl After<TText> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(after_temporal_tstzspanset(receiver, ss.inner()))
    }
}

impl After<TInt> for &'_ TBox {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(after_tnumber_tbox(receiver, bbox.inner()))
    }
}

impl After<TInt> for &'_ TInt {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl After<TInt> for &'_ TIntInstant {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl After<TInt> for &'_ TIntSequence {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl After<TInt> for &'_ TIntSequenceSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl After<TInt> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(after_temporal_tstzspan(receiver, s.inner()))
    }
}

impl After<TInt> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(after_temporal_tstzspanset(receiver, ss.inner()))
    }
}

impl After<TFloat> for &'_ TBox {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(after_tnumber_tbox(receiver, bbox.inner()))
    }
}

impl After<TFloat> for &'_ TFloat {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl After<TFloat> for &'_ TFloatInstant {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl After<TFloat> for &'_ TFloatSequence {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl After<TFloat> for &'_ TFloatSequenceSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl After<TFloat> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(after_temporal_tstzspan(receiver, s.inner()))
    }
}

impl After<TFloat> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(after_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeomPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(after_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeomPoint> for &'_ TGeomPoint {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeomPoint> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(after_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeomPoint> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(after_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeogPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(after_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeogPoint> for &'_ TGeogPoint {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeogPoint> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(after_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeogPoint> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(after_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeometry> for &'_ STBox {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(after_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeometry> for &'_ TGeometry {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeometry> for &'_ TGeometryInstant {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeometry> for &'_ TGeometrySequence {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeometry> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(after_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeometry> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(after_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeography> for &'_ STBox {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(after_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeography> for &'_ TGeography {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeography> for &'_ TGeographyInstant {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeography> for &'_ TGeographySequence {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeography> for &'_ TGeographySequenceSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(after_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeography> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(after_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl After<TGeography> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(after_temporal_tstzspanset(receiver, ss.inner()))
    }
}

/// The operand types `always_covers` takes, each with its own answer.
pub trait AlwaysCovers<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `always_covers` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn always_covers_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl AlwaysCovers<TGeometry> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn always_covers_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(acovers_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysCovers<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn always_covers_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(acovers_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysCovers<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn always_covers_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(acovers_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysCovers<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn always_covers_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(acovers_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysCovers<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn always_covers_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(acovers_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `always_disjoint` takes, each with its own answer.
pub trait AlwaysDisjoint<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `always_disjoint` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn always_disjoint_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl AlwaysDisjoint<TGeomPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn always_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(adisjoint_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysDisjoint<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<bool>;
    unsafe fn always_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysDisjoint<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<bool>;
    unsafe fn always_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysDisjoint<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<bool>;
    unsafe fn always_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysDisjoint<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysDisjoint<TGeogPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn always_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(adisjoint_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysDisjoint<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<bool>;
    unsafe fn always_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysDisjoint<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<bool>;
    unsafe fn always_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysDisjoint<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<bool>;
    unsafe fn always_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysDisjoint<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysDisjoint<TGeometry> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn always_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(adisjoint_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysDisjoint<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn always_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysDisjoint<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn always_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysDisjoint<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn always_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysDisjoint<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn always_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysDisjoint<TGeography> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn always_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(adisjoint_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysDisjoint<TGeography> for &'_ TGeography {
    type Output = Option<bool>;
    unsafe fn always_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysDisjoint<TGeography> for &'_ TGeographyInstant {
    type Output = Option<bool>;
    unsafe fn always_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysDisjoint<TGeography> for &'_ TGeographySequence {
    type Output = Option<bool>;
    unsafe fn always_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysDisjoint<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<bool>;
    unsafe fn always_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(adisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `always_equal` takes, each with its own answer.
pub trait AlwaysEqual<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `always_equal` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn always_equal_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl AlwaysEqual<TBool> for bool {
    type Output = bool;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let b = other;
        meos!(always_eq_tbool_bool(receiver, b))
    }
}

impl AlwaysEqual<TBool> for &'_ bool {
    type Output = bool;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let b = *other;
        meos!(always_eq_tbool_bool(receiver, b))
    }
}

impl AlwaysEqual<TBool> for &'_ TBool {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysEqual<TBool> for &'_ TBoolInstant {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysEqual<TBool> for &'_ TBoolSequence {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysEqual<TBool> for &'_ TBoolSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysEqual<TText> for &'_ str {
    type Output = bool;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(always_eq_ttext_text(receiver, txt))
    }
}

impl AlwaysEqual<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysEqual<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysEqual<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysEqual<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysEqual<TInt> for i32 {
    type Output = bool;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(always_eq_tint_int(receiver, i))
    }
}

impl AlwaysEqual<TInt> for &'_ i32 {
    type Output = bool;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(always_eq_tint_int(receiver, i))
    }
}

impl AlwaysEqual<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysEqual<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysEqual<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysEqual<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysEqual<TFloat> for f64 {
    type Output = bool;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(always_eq_tfloat_float(receiver, d))
    }
}

impl AlwaysEqual<TFloat> for &'_ f64 {
    type Output = bool;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(always_eq_tfloat_float(receiver, d))
    }
}

impl AlwaysEqual<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysEqual<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysEqual<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysEqual<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysEqual<TGeomPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(always_eq_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysEqual<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysEqual<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysEqual<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysEqual<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysEqual<TGeogPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(always_eq_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysEqual<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysEqual<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysEqual<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysEqual<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysEqual<TGeometry> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(always_eq_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysEqual<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysEqual<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysEqual<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysEqual<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysEqual<TGeography> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(always_eq_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysEqual<TGeography> for &'_ TGeography {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysEqual<TGeography> for &'_ TGeographyInstant {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysEqual<TGeography> for &'_ TGeographySequence {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysEqual<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<bool>;
    unsafe fn always_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `always_greater_equal` takes, each with its own answer.
pub trait AlwaysGreaterEqual<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `always_greater_equal` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn always_greater_equal_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl AlwaysGreaterEqual<TText> for &'_ str {
    type Output = bool;
    unsafe fn always_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let txt = other;
        meos!(always_ge_ttext_text(receiver, txt))
    }
}

impl AlwaysGreaterEqual<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn always_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysGreaterEqual<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn always_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysGreaterEqual<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn always_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysGreaterEqual<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysGreaterEqual<TInt> for i32 {
    type Output = bool;
    unsafe fn always_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let i = other;
        meos!(always_ge_tint_int(receiver, i))
    }
}

impl AlwaysGreaterEqual<TInt> for &'_ i32 {
    type Output = bool;
    unsafe fn always_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let i = *other;
        meos!(always_ge_tint_int(receiver, i))
    }
}

impl AlwaysGreaterEqual<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn always_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysGreaterEqual<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn always_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysGreaterEqual<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn always_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysGreaterEqual<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysGreaterEqual<TFloat> for f64 {
    type Output = bool;
    unsafe fn always_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let d = other;
        meos!(always_ge_tfloat_float(receiver, d))
    }
}

impl AlwaysGreaterEqual<TFloat> for &'_ f64 {
    type Output = bool;
    unsafe fn always_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let d = *other;
        meos!(always_ge_tfloat_float(receiver, d))
    }
}

impl AlwaysGreaterEqual<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn always_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysGreaterEqual<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn always_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysGreaterEqual<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn always_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysGreaterEqual<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `always_greater_than` takes, each with its own answer.
pub trait AlwaysGreaterThan<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `always_greater_than` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn always_greater_than_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl AlwaysGreaterThan<TText> for &'_ str {
    type Output = bool;
    unsafe fn always_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let txt = other;
        meos!(always_gt_ttext_text(receiver, txt))
    }
}

impl AlwaysGreaterThan<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn always_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysGreaterThan<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn always_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysGreaterThan<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn always_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysGreaterThan<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysGreaterThan<TInt> for i32 {
    type Output = bool;
    unsafe fn always_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let i = other;
        meos!(always_gt_tint_int(receiver, i))
    }
}

impl AlwaysGreaterThan<TInt> for &'_ i32 {
    type Output = bool;
    unsafe fn always_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let i = *other;
        meos!(always_gt_tint_int(receiver, i))
    }
}

impl AlwaysGreaterThan<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn always_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysGreaterThan<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn always_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysGreaterThan<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn always_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysGreaterThan<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysGreaterThan<TFloat> for f64 {
    type Output = bool;
    unsafe fn always_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let d = other;
        meos!(always_gt_tfloat_float(receiver, d))
    }
}

impl AlwaysGreaterThan<TFloat> for &'_ f64 {
    type Output = bool;
    unsafe fn always_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let d = *other;
        meos!(always_gt_tfloat_float(receiver, d))
    }
}

impl AlwaysGreaterThan<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn always_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysGreaterThan<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn always_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysGreaterThan<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn always_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysGreaterThan<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `always_less_equal` takes, each with its own answer.
pub trait AlwaysLessEqual<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `always_less_equal` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn always_less_equal_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl AlwaysLessEqual<TText> for &'_ str {
    type Output = bool;
    unsafe fn always_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let txt = other;
        meos!(always_le_ttext_text(receiver, txt))
    }
}

impl AlwaysLessEqual<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn always_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysLessEqual<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn always_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysLessEqual<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn always_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysLessEqual<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysLessEqual<TInt> for i32 {
    type Output = bool;
    unsafe fn always_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let i = other;
        meos!(always_le_tint_int(receiver, i))
    }
}

impl AlwaysLessEqual<TInt> for &'_ i32 {
    type Output = bool;
    unsafe fn always_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let i = *other;
        meos!(always_le_tint_int(receiver, i))
    }
}

impl AlwaysLessEqual<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn always_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysLessEqual<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn always_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysLessEqual<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn always_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysLessEqual<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysLessEqual<TFloat> for f64 {
    type Output = bool;
    unsafe fn always_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let d = other;
        meos!(always_le_tfloat_float(receiver, d))
    }
}

impl AlwaysLessEqual<TFloat> for &'_ f64 {
    type Output = bool;
    unsafe fn always_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let d = *other;
        meos!(always_le_tfloat_float(receiver, d))
    }
}

impl AlwaysLessEqual<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn always_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysLessEqual<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn always_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysLessEqual<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn always_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysLessEqual<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `always_less_than` takes, each with its own answer.
pub trait AlwaysLessThan<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `always_less_than` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn always_less_than_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl AlwaysLessThan<TText> for &'_ str {
    type Output = bool;
    unsafe fn always_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let txt = other;
        meos!(always_lt_ttext_text(receiver, txt))
    }
}

impl AlwaysLessThan<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn always_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysLessThan<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn always_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysLessThan<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn always_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysLessThan<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysLessThan<TInt> for i32 {
    type Output = bool;
    unsafe fn always_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let i = other;
        meos!(always_lt_tint_int(receiver, i))
    }
}

impl AlwaysLessThan<TInt> for &'_ i32 {
    type Output = bool;
    unsafe fn always_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let i = *other;
        meos!(always_lt_tint_int(receiver, i))
    }
}

impl AlwaysLessThan<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn always_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysLessThan<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn always_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysLessThan<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn always_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysLessThan<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysLessThan<TFloat> for f64 {
    type Output = bool;
    unsafe fn always_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let d = other;
        meos!(always_lt_tfloat_float(receiver, d))
    }
}

impl AlwaysLessThan<TFloat> for &'_ f64 {
    type Output = bool;
    unsafe fn always_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let d = *other;
        meos!(always_lt_tfloat_float(receiver, d))
    }
}

impl AlwaysLessThan<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn always_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysLessThan<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn always_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysLessThan<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn always_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysLessThan<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `always_not_equal` takes, each with its own answer.
pub trait AlwaysNotEqual<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `always_not_equal` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn always_not_equal_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl AlwaysNotEqual<TBool> for bool {
    type Output = bool;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let b = other;
        meos!(always_ne_tbool_bool(receiver, b))
    }
}

impl AlwaysNotEqual<TBool> for &'_ bool {
    type Output = bool;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let b = *other;
        meos!(always_ne_tbool_bool(receiver, b))
    }
}

impl AlwaysNotEqual<TBool> for &'_ TBool {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysNotEqual<TBool> for &'_ TBoolInstant {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysNotEqual<TBool> for &'_ TBoolSequence {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysNotEqual<TBool> for &'_ TBoolSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysNotEqual<TText> for &'_ str {
    type Output = bool;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let txt = other;
        meos!(always_ne_ttext_text(receiver, txt))
    }
}

impl AlwaysNotEqual<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysNotEqual<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysNotEqual<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysNotEqual<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysNotEqual<TInt> for i32 {
    type Output = bool;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let i = other;
        meos!(always_ne_tint_int(receiver, i))
    }
}

impl AlwaysNotEqual<TInt> for &'_ i32 {
    type Output = bool;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let i = *other;
        meos!(always_ne_tint_int(receiver, i))
    }
}

impl AlwaysNotEqual<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysNotEqual<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysNotEqual<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysNotEqual<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysNotEqual<TFloat> for f64 {
    type Output = bool;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let d = other;
        meos!(always_ne_tfloat_float(receiver, d))
    }
}

impl AlwaysNotEqual<TFloat> for &'_ f64 {
    type Output = bool;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let d = *other;
        meos!(always_ne_tfloat_float(receiver, d))
    }
}

impl AlwaysNotEqual<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysNotEqual<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysNotEqual<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysNotEqual<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysNotEqual<TGeomPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let gs = other;
        meos!(always_ne_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysNotEqual<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysNotEqual<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysNotEqual<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysNotEqual<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysNotEqual<TGeogPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let gs = other;
        meos!(always_ne_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysNotEqual<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysNotEqual<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysNotEqual<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysNotEqual<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysNotEqual<TGeometry> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let gs = other;
        meos!(always_ne_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysNotEqual<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysNotEqual<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysNotEqual<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysNotEqual<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysNotEqual<TGeography> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let gs = other;
        meos!(always_ne_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysNotEqual<TGeography> for &'_ TGeography {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysNotEqual<TGeography> for &'_ TGeographyInstant {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysNotEqual<TGeography> for &'_ TGeographySequence {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysNotEqual<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<bool>;
    unsafe fn always_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(always_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `always_overlaps` takes, each with its own answer.
pub trait AlwaysOverlaps<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `always_overlaps` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn always_overlaps_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl AlwaysOverlaps<TBool> for &'_ TsTzSpan {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(always_overlaps_temporal_tstzspan(receiver, s.inner())[no_answer])
    }
}

impl AlwaysOverlaps<TBool> for &'_ TsTzSpanSet {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(always_overlaps_temporal_tstzspanset(receiver, ss.inner())[no_answer])
    }
}

impl AlwaysOverlaps<TBool> for &'_ TBool {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysOverlaps<TBool> for &'_ TBoolInstant {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysOverlaps<TBool> for &'_ TBoolSequence {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysOverlaps<TBool> for &'_ TBoolSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysOverlaps<TText> for &'_ TsTzSpan {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(always_overlaps_temporal_tstzspan(receiver, s.inner())[no_answer])
    }
}

impl AlwaysOverlaps<TText> for &'_ TsTzSpanSet {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(always_overlaps_temporal_tstzspanset(receiver, ss.inner())[no_answer])
    }
}

impl AlwaysOverlaps<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysOverlaps<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysOverlaps<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysOverlaps<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysOverlaps<TInt> for &'_ TBox {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(always_overlaps_tnumber_tbox(receiver, bbox.inner())[no_answer])
    }
}

impl AlwaysOverlaps<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysOverlaps<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysOverlaps<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysOverlaps<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysOverlaps<TFloat> for &'_ TBox {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(always_overlaps_tnumber_tbox(receiver, bbox.inner())[no_answer])
    }
}

impl AlwaysOverlaps<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysOverlaps<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysOverlaps<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl AlwaysOverlaps<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysOverlaps<TGeomPoint> for &'_ STBox {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(always_overlaps_tgeo_stbox(receiver, bbox.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysOverlaps<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysOverlaps<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysOverlaps<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysOverlaps<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysOverlaps<TGeogPoint> for &'_ STBox {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(always_overlaps_tgeo_stbox(receiver, bbox.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysOverlaps<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysOverlaps<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysOverlaps<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysOverlaps<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysOverlaps<TGeometry> for &'_ STBox {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(always_overlaps_tgeo_stbox(receiver, bbox.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysOverlaps<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysOverlaps<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysOverlaps<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysOverlaps<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysOverlaps<TGeography> for &'_ STBox {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(always_overlaps_tgeo_stbox(receiver, bbox.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysOverlaps<TGeography> for &'_ TGeography {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysOverlaps<TGeography> for &'_ TGeographyInstant {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysOverlaps<TGeography> for &'_ TGeographySequence {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl AlwaysOverlaps<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<bool>;
    unsafe fn always_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(always_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `back` takes, each with its own answer.
pub trait Back<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `back` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn back_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl Back<TGeomPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn back_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(back_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Back<TGeomPoint> for &'_ TGeomPoint {
    type Output = bool;
    unsafe fn back_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(back_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Back<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = bool;
    unsafe fn back_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(back_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Back<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = bool;
    unsafe fn back_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(back_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Back<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = bool;
    unsafe fn back_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(back_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Back<TGeometry> for &'_ STBox {
    type Output = bool;
    unsafe fn back_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(back_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Back<TGeometry> for &'_ TGeometry {
    type Output = bool;
    unsafe fn back_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(back_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Back<TGeometry> for &'_ TGeometryInstant {
    type Output = bool;
    unsafe fn back_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(back_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Back<TGeometry> for &'_ TGeometrySequence {
    type Output = bool;
    unsafe fn back_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(back_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Back<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = bool;
    unsafe fn back_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(back_tspatial_tspatial(receiver, temp2.inner()))
    }
}

/// The operand types `before` takes, each with its own answer.
pub trait Before<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `before` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn before_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl Before<DateSet> for NaiveDate {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        meos!(before_set_date(receiver, d))
    }
}

impl Before<DateSet> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        meos!(before_set_date(receiver, d))
    }
}

impl Before<DateSet> for &'_ DateSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(left_set_set(receiver, s2.inner()))
    }
}

impl Before<TsTzSet> for DateTime<Utc> {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = other;
        meos!(before_set_timestamptz(receiver, t))
    }
}

impl Before<TsTzSet> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = *other;
        meos!(before_set_timestamptz(receiver, t))
    }
}

impl Before<TsTzSet> for &'_ TsTzSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(left_set_set(receiver, s2.inner()))
    }
}

impl Before<DateSpan> for NaiveDate {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        meos!(before_span_date(receiver, d))
    }
}

impl Before<DateSpan> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        meos!(before_span_date(receiver, d))
    }
}

impl Before<DateSpan> for &'_ DateSpan {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(left_span_span(receiver, s2.inner()))
    }
}

impl Before<DateSpan> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(left_span_spanset(receiver, ss.inner()))
    }
}

impl Before<TsTzSpan> for DateTime<Utc> {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = other;
        meos!(before_span_timestamptz(receiver, t))
    }
}

impl Before<TsTzSpan> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = *other;
        meos!(before_span_timestamptz(receiver, t))
    }
}

impl Before<TsTzSpan> for &'_ TBox {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        meos!(before_tstzspan_tbox(receiver, bbox.inner()))
    }
}

impl Before<TsTzSpan> for &'_ STBox {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        meos!(before_tstzspan_stbox(receiver, bbox.inner()))
    }
}

impl Before<TsTzSpan> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(left_span_span(receiver, s2.inner()))
    }
}

impl Before<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(left_span_spanset(receiver, ss.inner()))
    }
}

impl Before<DateSpanSet> for NaiveDate {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        meos!(before_spanset_date(receiver, d))
    }
}

impl Before<DateSpanSet> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        meos!(before_spanset_date(receiver, d))
    }
}

impl Before<DateSpanSet> for &'_ DateSpan {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(left_spanset_span(receiver, s.inner()))
    }
}

impl Before<DateSpanSet> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(left_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Before<TsTzSpanSet> for DateTime<Utc> {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = other;
        meos!(before_spanset_timestamptz(receiver, t))
    }
}

impl Before<TsTzSpanSet> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = *other;
        meos!(before_spanset_timestamptz(receiver, t))
    }
}

impl Before<TsTzSpanSet> for &'_ TBox {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        meos!(before_tstzspanset_tbox(receiver, bbox.inner()))
    }
}

impl Before<TsTzSpanSet> for &'_ STBox {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        meos!(before_tstzspanset_stbox(receiver, bbox.inner()))
    }
}

impl Before<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(left_spanset_span(receiver, s.inner()))
    }
}

impl Before<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(left_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Before<STBox> for &'_ STBox {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let box2 = other;
        meos!(before_stbox_stbox(receiver, box2.inner()))
    }
}

impl Before<STBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let s = other;
        meos!(before_stbox_tstzspan(receiver, s.inner()))
    }
}

impl Before<STBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let ss = other;
        meos!(before_stbox_tstzspanset(receiver, ss.inner()))
    }
}

impl Before<TBox> for &'_ TBox {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let box2 = other;
        meos!(before_tbox_tbox(receiver, box2.inner()))
    }
}

impl Before<TBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let s = other;
        meos!(before_tbox_tstzspan(receiver, s.inner()))
    }
}

impl Before<TBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let ss = other;
        meos!(before_tbox_tstzspanset(receiver, ss.inner()))
    }
}

impl Before<TBool> for &'_ TBool {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Before<TBool> for &'_ TBoolInstant {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Before<TBool> for &'_ TBoolSequence {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Before<TBool> for &'_ TBoolSequenceSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Before<TBool> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(before_temporal_tstzspan(receiver, s.inner()))
    }
}

impl Before<TBool> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(before_temporal_tstzspanset(receiver, ss.inner()))
    }
}

impl Before<TText> for &'_ TText {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Before<TText> for &'_ TTextInstant {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Before<TText> for &'_ TTextSequence {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Before<TText> for &'_ TTextSequenceSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Before<TText> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(before_temporal_tstzspan(receiver, s.inner()))
    }
}

impl Before<TText> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(before_temporal_tstzspanset(receiver, ss.inner()))
    }
}

impl Before<TInt> for &'_ TBox {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(before_tnumber_tbox(receiver, bbox.inner()))
    }
}

impl Before<TInt> for &'_ TInt {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Before<TInt> for &'_ TIntInstant {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Before<TInt> for &'_ TIntSequence {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Before<TInt> for &'_ TIntSequenceSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Before<TInt> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(before_temporal_tstzspan(receiver, s.inner()))
    }
}

impl Before<TInt> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(before_temporal_tstzspanset(receiver, ss.inner()))
    }
}

impl Before<TFloat> for &'_ TBox {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(before_tnumber_tbox(receiver, bbox.inner()))
    }
}

impl Before<TFloat> for &'_ TFloat {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Before<TFloat> for &'_ TFloatInstant {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Before<TFloat> for &'_ TFloatSequence {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Before<TFloat> for &'_ TFloatSequenceSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Before<TFloat> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(before_temporal_tstzspan(receiver, s.inner()))
    }
}

impl Before<TFloat> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(before_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeomPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(before_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeomPoint> for &'_ TGeomPoint {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeomPoint> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(before_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeomPoint> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(before_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeogPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(before_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeogPoint> for &'_ TGeogPoint {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeogPoint> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(before_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeogPoint> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(before_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeometry> for &'_ STBox {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(before_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeometry> for &'_ TGeometry {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeometry> for &'_ TGeometryInstant {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeometry> for &'_ TGeometrySequence {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeometry> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(before_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeometry> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(before_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeography> for &'_ STBox {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(before_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeography> for &'_ TGeography {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeography> for &'_ TGeographyInstant {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeography> for &'_ TGeographySequence {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeography> for &'_ TGeographySequenceSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(before_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeography> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(before_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl Before<TGeography> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(before_temporal_tstzspanset(receiver, ss.inner()))
    }
}

/// The operand types `below` takes, each with its own answer.
pub trait Below<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `below` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn below_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl Below<TGeomPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn below_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(below_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Below<TGeomPoint> for &'_ TGeomPoint {
    type Output = bool;
    unsafe fn below_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(below_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Below<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = bool;
    unsafe fn below_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(below_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Below<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = bool;
    unsafe fn below_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(below_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Below<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = bool;
    unsafe fn below_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(below_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Below<TGeogPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn below_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(below_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Below<TGeogPoint> for &'_ TGeogPoint {
    type Output = bool;
    unsafe fn below_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(below_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Below<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = bool;
    unsafe fn below_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(below_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Below<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = bool;
    unsafe fn below_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(below_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Below<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = bool;
    unsafe fn below_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(below_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Below<TGeometry> for &'_ STBox {
    type Output = bool;
    unsafe fn below_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(below_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Below<TGeometry> for &'_ TGeometry {
    type Output = bool;
    unsafe fn below_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(below_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Below<TGeometry> for &'_ TGeometryInstant {
    type Output = bool;
    unsafe fn below_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(below_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Below<TGeometry> for &'_ TGeometrySequence {
    type Output = bool;
    unsafe fn below_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(below_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Below<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = bool;
    unsafe fn below_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(below_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Below<TGeography> for &'_ STBox {
    type Output = bool;
    unsafe fn below_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(below_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Below<TGeography> for &'_ TGeography {
    type Output = bool;
    unsafe fn below_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(below_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Below<TGeography> for &'_ TGeographyInstant {
    type Output = bool;
    unsafe fn below_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(below_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Below<TGeography> for &'_ TGeographySequence {
    type Output = bool;
    unsafe fn below_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(below_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Below<TGeography> for &'_ TGeographySequenceSet {
    type Output = bool;
    unsafe fn below_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(below_tspatial_tspatial(receiver, temp2.inner()))
    }
}

/// The operand types `contained` takes, each with its own answer.
pub trait Contained<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `contained` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn contained_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl Contained<BigIntSpan> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(contained_span_span(receiver, s2.inner()))
    }
}

impl Contained<BigIntSpan> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(contained_span_spanset(receiver, ss.inner()))
    }
}

impl Contained<DateSpan> for &'_ DateSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(contained_span_span(receiver, s2.inner()))
    }
}

impl Contained<DateSpan> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(contained_span_spanset(receiver, ss.inner()))
    }
}

impl Contained<FloatSpan> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(contained_span_span(receiver, s2.inner()))
    }
}

impl Contained<FloatSpan> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(contained_span_spanset(receiver, ss.inner()))
    }
}

impl Contained<IntSpan> for &'_ IntSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(contained_span_span(receiver, s2.inner()))
    }
}

impl Contained<IntSpan> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(contained_span_spanset(receiver, ss.inner()))
    }
}

impl Contained<TsTzSpan> for &'_ TBox {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        meos!(contained_tstzspan_tbox(receiver, bbox.inner()))
    }
}

impl Contained<TsTzSpan> for &'_ STBox {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        meos!(contained_tstzspan_stbox(receiver, bbox.inner()))
    }
}

impl Contained<TsTzSpan> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(contained_span_span(receiver, s2.inner()))
    }
}

impl Contained<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(contained_span_spanset(receiver, ss.inner()))
    }
}

impl Contained<BigIntSpanSet> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(contained_spanset_span(receiver, s.inner()))
    }
}

impl Contained<BigIntSpanSet> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(contained_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Contained<DateSpanSet> for &'_ DateSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(contained_spanset_span(receiver, s.inner()))
    }
}

impl Contained<DateSpanSet> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(contained_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Contained<FloatSpanSet> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(contained_spanset_span(receiver, s.inner()))
    }
}

impl Contained<FloatSpanSet> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(contained_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Contained<IntSpanSet> for &'_ IntSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(contained_spanset_span(receiver, s.inner()))
    }
}

impl Contained<IntSpanSet> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(contained_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Contained<TsTzSpanSet> for &'_ TBox {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        meos!(contained_tstzspanset_tbox(receiver, bbox.inner()))
    }
}

impl Contained<TsTzSpanSet> for &'_ STBox {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        meos!(contained_tstzspanset_stbox(receiver, bbox.inner()))
    }
}

impl Contained<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(contained_spanset_span(receiver, s.inner()))
    }
}

impl Contained<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(contained_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Contained<STBox> for &'_ STBox {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let box2 = other;
        meos!(contained_stbox_stbox(receiver, box2.inner()))
    }
}

impl Contained<STBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let s = other;
        meos!(contained_stbox_tstzspan(receiver, s.inner()))
    }
}

impl Contained<STBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let ss = other;
        meos!(contained_stbox_tstzspanset(receiver, ss.inner()))
    }
}

impl Contained<TBox> for &'_ TBox {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let box2 = other;
        meos!(contained_tbox_tbox(receiver, box2.inner()))
    }
}

impl Contained<TBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let s = other;
        meos!(contained_tbox_tstzspan(receiver, s.inner()))
    }
}

impl Contained<TBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let ss = other;
        meos!(contained_tbox_tstzspanset(receiver, ss.inner()))
    }
}

impl Contained<TBool> for &'_ TBool {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Contained<TBool> for &'_ TBoolInstant {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Contained<TBool> for &'_ TBoolSequence {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Contained<TBool> for &'_ TBoolSequenceSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Contained<TBool> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(contained_temporal_tstzspan(receiver, s.inner()))
    }
}

impl Contained<TBool> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(contained_temporal_tstzspanset(receiver, ss.inner()))
    }
}

impl Contained<TText> for &'_ TText {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Contained<TText> for &'_ TTextInstant {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Contained<TText> for &'_ TTextSequence {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Contained<TText> for &'_ TTextSequenceSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Contained<TText> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(contained_temporal_tstzspan(receiver, s.inner()))
    }
}

impl Contained<TText> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(contained_temporal_tstzspanset(receiver, ss.inner()))
    }
}

impl Contained<TInt> for &'_ IntSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(contained_tnumber_numspan(receiver, s.inner()))
    }
}

impl Contained<TInt> for &'_ TBox {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(contained_tnumber_tbox(receiver, bbox.inner()))
    }
}

impl Contained<TInt> for &'_ TInt {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Contained<TInt> for &'_ TIntInstant {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Contained<TInt> for &'_ TIntSequence {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Contained<TInt> for &'_ TIntSequenceSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Contained<TInt> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(contained_temporal_tstzspan(receiver, s.inner()))
    }
}

impl Contained<TInt> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(contained_temporal_tstzspanset(receiver, ss.inner()))
    }
}

impl Contained<TFloat> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(contained_tnumber_numspan(receiver, s.inner()))
    }
}

impl Contained<TFloat> for &'_ TBox {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(contained_tnumber_tbox(receiver, bbox.inner()))
    }
}

impl Contained<TFloat> for &'_ TFloat {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Contained<TFloat> for &'_ TFloatInstant {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Contained<TFloat> for &'_ TFloatSequence {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Contained<TFloat> for &'_ TFloatSequenceSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Contained<TFloat> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(contained_temporal_tstzspan(receiver, s.inner()))
    }
}

impl Contained<TFloat> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(contained_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeomPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(contained_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeomPoint> for &'_ TGeomPoint {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeomPoint> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(contained_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeomPoint> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(contained_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeogPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(contained_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeogPoint> for &'_ TGeogPoint {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeogPoint> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(contained_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeogPoint> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(contained_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeometry> for &'_ STBox {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(contained_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeometry> for &'_ TGeometry {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeometry> for &'_ TGeometryInstant {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeometry> for &'_ TGeometrySequence {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeometry> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(contained_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeometry> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(contained_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeography> for &'_ STBox {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(contained_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeography> for &'_ TGeography {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeography> for &'_ TGeographyInstant {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeography> for &'_ TGeographySequence {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeography> for &'_ TGeographySequenceSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(contained_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeography> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(contained_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl Contained<TGeography> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(contained_temporal_tstzspanset(receiver, ss.inner()))
    }
}

/// The operand types `contains` takes, each with its own answer.
pub trait Contains<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `contains` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn contains_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl Contains<BigIntSet> for i64 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        meos!(contains_set_bigint(receiver, i))
    }
}

impl Contains<BigIntSet> for &'_ i64 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        meos!(contains_set_bigint(receiver, i))
    }
}

impl Contains<BigIntSet> for &'_ BigIntSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(contains_set_set(receiver, s2.inner()))
    }
}

impl Contains<DateSet> for NaiveDate {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        meos!(contains_set_date(receiver, d))
    }
}

impl Contains<DateSet> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        meos!(contains_set_date(receiver, d))
    }
}

impl Contains<DateSet> for &'_ DateSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(contains_set_set(receiver, s2.inner()))
    }
}

impl Contains<FloatSet> for f64 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        meos!(contains_set_float(receiver, d))
    }
}

impl Contains<FloatSet> for &'_ f64 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        meos!(contains_set_float(receiver, d))
    }
}

impl Contains<FloatSet> for &'_ FloatSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(contains_set_set(receiver, s2.inner()))
    }
}

impl Contains<IntSet> for i32 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        meos!(contains_set_int(receiver, i))
    }
}

impl Contains<IntSet> for &'_ i32 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        meos!(contains_set_int(receiver, i))
    }
}

impl Contains<IntSet> for &'_ IntSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(contains_set_set(receiver, s2.inner()))
    }
}

impl Contains<TextSet> for &'_ str {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = other;
        meos!(contains_set_text(receiver, t))
    }
}

impl Contains<TextSet> for &'_ TextSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(contains_set_set(receiver, s2.inner()))
    }
}

impl Contains<TsTzSet> for DateTime<Utc> {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = other;
        meos!(contains_set_timestamptz(receiver, t))
    }
}

impl Contains<TsTzSet> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = *other;
        meos!(contains_set_timestamptz(receiver, t))
    }
}

impl Contains<TsTzSet> for &'_ TsTzSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(contains_set_set(receiver, s2.inner()))
    }
}

impl Contains<BigIntSpan> for i64 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        meos!(contains_span_bigint(receiver, i))
    }
}

impl Contains<BigIntSpan> for &'_ i64 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        meos!(contains_span_bigint(receiver, i))
    }
}

impl Contains<BigIntSpan> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(contains_span_span(receiver, s2.inner()))
    }
}

impl Contains<BigIntSpan> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(contains_span_spanset(receiver, ss.inner()))
    }
}

impl Contains<DateSpan> for NaiveDate {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        meos!(contains_span_date(receiver, d))
    }
}

impl Contains<DateSpan> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        meos!(contains_span_date(receiver, d))
    }
}

impl Contains<DateSpan> for &'_ DateSpan {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(contains_span_span(receiver, s2.inner()))
    }
}

impl Contains<DateSpan> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(contains_span_spanset(receiver, ss.inner()))
    }
}

impl Contains<FloatSpan> for f64 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        meos!(contains_span_float(receiver, d))
    }
}

impl Contains<FloatSpan> for &'_ f64 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        meos!(contains_span_float(receiver, d))
    }
}

impl Contains<FloatSpan> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(contains_span_span(receiver, s2.inner()))
    }
}

impl Contains<FloatSpan> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(contains_span_spanset(receiver, ss.inner()))
    }
}

impl Contains<IntSpan> for i32 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        meos!(contains_span_int(receiver, i))
    }
}

impl Contains<IntSpan> for &'_ i32 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        meos!(contains_span_int(receiver, i))
    }
}

impl Contains<IntSpan> for &'_ IntSpan {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(contains_span_span(receiver, s2.inner()))
    }
}

impl Contains<IntSpan> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(contains_span_spanset(receiver, ss.inner()))
    }
}

impl Contains<TsTzSpan> for DateTime<Utc> {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = other;
        meos!(contains_span_timestamptz(receiver, t))
    }
}

impl Contains<TsTzSpan> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = *other;
        meos!(contains_span_timestamptz(receiver, t))
    }
}

impl Contains<TsTzSpan> for &'_ TBox {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        meos!(contains_tstzspan_tbox(receiver, bbox.inner()))
    }
}

impl Contains<TsTzSpan> for &'_ STBox {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        meos!(contains_tstzspan_stbox(receiver, bbox.inner()))
    }
}

impl Contains<TsTzSpan> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(contains_span_span(receiver, s2.inner()))
    }
}

impl Contains<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(contains_span_spanset(receiver, ss.inner()))
    }
}

impl Contains<BigIntSpanSet> for i64 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        meos!(contains_spanset_bigint(receiver, i))
    }
}

impl Contains<BigIntSpanSet> for &'_ i64 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        meos!(contains_spanset_bigint(receiver, i))
    }
}

impl Contains<BigIntSpanSet> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(contains_spanset_span(receiver, s.inner()))
    }
}

impl Contains<BigIntSpanSet> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(contains_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Contains<DateSpanSet> for NaiveDate {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        meos!(contains_spanset_date(receiver, d))
    }
}

impl Contains<DateSpanSet> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        meos!(contains_spanset_date(receiver, d))
    }
}

impl Contains<DateSpanSet> for &'_ DateSpan {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(contains_spanset_span(receiver, s.inner()))
    }
}

impl Contains<DateSpanSet> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(contains_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Contains<FloatSpanSet> for f64 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        meos!(contains_spanset_float(receiver, d))
    }
}

impl Contains<FloatSpanSet> for &'_ f64 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        meos!(contains_spanset_float(receiver, d))
    }
}

impl Contains<FloatSpanSet> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(contains_spanset_span(receiver, s.inner()))
    }
}

impl Contains<FloatSpanSet> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(contains_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Contains<IntSpanSet> for i32 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        meos!(contains_spanset_int(receiver, i))
    }
}

impl Contains<IntSpanSet> for &'_ i32 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        meos!(contains_spanset_int(receiver, i))
    }
}

impl Contains<IntSpanSet> for &'_ IntSpan {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(contains_spanset_span(receiver, s.inner()))
    }
}

impl Contains<IntSpanSet> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(contains_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Contains<TsTzSpanSet> for DateTime<Utc> {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = other;
        meos!(contains_spanset_timestamptz(receiver, t))
    }
}

impl Contains<TsTzSpanSet> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = *other;
        meos!(contains_spanset_timestamptz(receiver, t))
    }
}

impl Contains<TsTzSpanSet> for &'_ TBox {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        meos!(contains_tstzspanset_tbox(receiver, bbox.inner()))
    }
}

impl Contains<TsTzSpanSet> for &'_ STBox {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        meos!(contains_tstzspanset_stbox(receiver, bbox.inner()))
    }
}

impl Contains<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(contains_spanset_span(receiver, s.inner()))
    }
}

impl Contains<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(contains_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Contains<STBox> for &'_ STBox {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let box2 = other;
        meos!(contains_stbox_stbox(receiver, box2.inner()))
    }
}

impl Contains<STBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let s = other;
        meos!(contains_stbox_tstzspan(receiver, s.inner()))
    }
}

impl Contains<STBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let ss = other;
        meos!(contains_stbox_tstzspanset(receiver, ss.inner()))
    }
}

impl Contains<TBox> for &'_ TBox {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let box2 = other;
        meos!(contains_tbox_tbox(receiver, box2.inner()))
    }
}

impl Contains<TBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let s = other;
        meos!(contains_tbox_tstzspan(receiver, s.inner()))
    }
}

impl Contains<TBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let ss = other;
        meos!(contains_tbox_tstzspanset(receiver, ss.inner()))
    }
}

/// The operand types `distance` takes, each with its own answer.
pub trait Distance<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `distance` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn distance_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl Distance<BigIntSet> for &'_ BigIntSet {
    type Output = i64;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(distance_bigintset_bigintset(receiver, s2.inner()))
    }
}

impl Distance<BigIntSet> for &'_ BigIntSpan {
    type Output = i64;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        meos!(distance_bigintset_bigintspan(receiver, s.inner()))
    }
}

impl Distance<BigIntSet> for &'_ BigIntSpanSet {
    type Output = i64;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        meos!(distance_bigintset_bigintspanset(receiver, ss.inner()))
    }
}

impl Distance<BigIntSet> for i64 {
    type Output = i64;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        meos!(distance_set_bigint(receiver, i))
    }
}

impl Distance<BigIntSet> for &'_ i64 {
    type Output = i64;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        meos!(distance_set_bigint(receiver, i))
    }
}

impl Distance<DateSet> for &'_ DateSet {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(distance_dateset_dateset(receiver, s2.inner()))
    }
}

impl Distance<DateSet> for &'_ DateSpan {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        meos!(distance_dateset_datespan(receiver, s.inner()))
    }
}

impl Distance<DateSet> for &'_ DateSpanSet {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        meos!(distance_dateset_datespanset(receiver, ss.inner()))
    }
}

impl Distance<DateSet> for NaiveDate {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        meos!(distance_set_date(receiver, d))
    }
}

impl Distance<DateSet> for &'_ NaiveDate {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        meos!(distance_set_date(receiver, d))
    }
}

impl Distance<FloatSet> for &'_ FloatSet {
    type Output = f64;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(distance_floatset_floatset(receiver, s2.inner()))
    }
}

impl Distance<FloatSet> for &'_ FloatSpan {
    type Output = f64;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        meos!(distance_floatset_floatspan(receiver, s.inner()))
    }
}

impl Distance<FloatSet> for &'_ FloatSpanSet {
    type Output = f64;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        meos!(distance_floatset_floatspanset(receiver, ss.inner()))
    }
}

impl Distance<FloatSet> for f64 {
    type Output = f64;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        meos!(distance_set_float(receiver, d))
    }
}

impl Distance<FloatSet> for &'_ f64 {
    type Output = f64;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        meos!(distance_set_float(receiver, d))
    }
}

impl Distance<IntSet> for &'_ IntSet {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(distance_intset_intset(receiver, s2.inner()))
    }
}

impl Distance<IntSet> for &'_ IntSpan {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        meos!(distance_intset_intspan(receiver, s.inner()))
    }
}

impl Distance<IntSet> for &'_ IntSpanSet {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        meos!(distance_intset_intspanset(receiver, ss.inner()))
    }
}

impl Distance<IntSet> for i32 {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        meos!(distance_set_int(receiver, i))
    }
}

impl Distance<IntSet> for &'_ i32 {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        meos!(distance_set_int(receiver, i))
    }
}

impl Distance<TsTzSet> for DateTime<Utc> {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = other;
        meos!(distance_set_timestamptz(receiver, t))
    }
}

impl Distance<TsTzSet> for &'_ DateTime<Utc> {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = *other;
        meos!(distance_set_timestamptz(receiver, t))
    }
}

impl Distance<TsTzSet> for &'_ TsTzSet {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(distance_tstzset_tstzset(receiver, s2.inner()))
    }
}

impl Distance<TsTzSet> for &'_ TsTzSpan {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        meos!(distance_tstzset_tstzspan(receiver, s.inner()))
    }
}

impl Distance<TsTzSet> for &'_ TsTzSpanSet {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        meos!(distance_tstzset_tstzspanset(receiver, ss.inner()))
    }
}

impl Distance<BigIntSpan> for &'_ BigIntSpan {
    type Output = i64;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(distance_bigintspan_bigintspan(receiver, s2.inner()))
    }
}

impl Distance<BigIntSpan> for i64 {
    type Output = i64;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        meos!(distance_span_bigint(receiver, i))
    }
}

impl Distance<BigIntSpan> for &'_ i64 {
    type Output = i64;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        meos!(distance_span_bigint(receiver, i))
    }
}

impl Distance<DateSpan> for &'_ DateSpan {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(distance_datespan_datespan(receiver, s2.inner()))
    }
}

impl Distance<DateSpan> for NaiveDate {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        meos!(distance_span_date(receiver, d))
    }
}

impl Distance<DateSpan> for &'_ NaiveDate {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        meos!(distance_span_date(receiver, d))
    }
}

impl Distance<FloatSpan> for &'_ FloatSpan {
    type Output = f64;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(distance_floatspan_floatspan(receiver, s2.inner()))
    }
}

impl Distance<FloatSpan> for f64 {
    type Output = f64;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        meos!(distance_span_float(receiver, d))
    }
}

impl Distance<FloatSpan> for &'_ f64 {
    type Output = f64;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        meos!(distance_span_float(receiver, d))
    }
}

impl Distance<IntSpan> for &'_ IntSpan {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(distance_intspan_intspan(receiver, s2.inner()))
    }
}

impl Distance<IntSpan> for i32 {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        meos!(distance_span_int(receiver, i))
    }
}

impl Distance<IntSpan> for &'_ i32 {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        meos!(distance_span_int(receiver, i))
    }
}

impl Distance<TsTzSpan> for DateTime<Utc> {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = other;
        meos!(distance_span_timestamptz(receiver, t))
    }
}

impl Distance<TsTzSpan> for &'_ DateTime<Utc> {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = *other;
        meos!(distance_span_timestamptz(receiver, t))
    }
}

impl Distance<TsTzSpan> for &'_ TsTzSpan {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(distance_tstzspan_tstzspan(receiver, s2.inner()))
    }
}

impl Distance<TsTzSpan> for &'_ TBox {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        meos!(distance_tstzspan_tbox(receiver, bbox.inner()))
    }
}

impl Distance<TsTzSpan> for &'_ STBox {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        meos!(distance_tstzspan_stbox(receiver, bbox.inner()))
    }
}

impl Distance<BigIntSpanSet> for &'_ BigIntSpan {
    type Output = i64;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(distance_bigintspanset_bigintspan(receiver, s.inner()))
    }
}

impl Distance<BigIntSpanSet> for &'_ BigIntSpanSet {
    type Output = i64;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(distance_bigintspanset_bigintspanset(receiver, ss2.inner()))
    }
}

impl Distance<BigIntSpanSet> for i64 {
    type Output = i64;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        meos!(distance_spanset_bigint(receiver, i))
    }
}

impl Distance<BigIntSpanSet> for &'_ i64 {
    type Output = i64;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        meos!(distance_spanset_bigint(receiver, i))
    }
}

impl Distance<DateSpanSet> for &'_ DateSpan {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(distance_datespanset_datespan(receiver, s.inner()))
    }
}

impl Distance<DateSpanSet> for &'_ DateSpanSet {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(distance_datespanset_datespanset(receiver, ss2.inner()))
    }
}

impl Distance<DateSpanSet> for NaiveDate {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        meos!(distance_spanset_date(receiver, d))
    }
}

impl Distance<DateSpanSet> for &'_ NaiveDate {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        meos!(distance_spanset_date(receiver, d))
    }
}

impl Distance<FloatSpanSet> for &'_ FloatSpan {
    type Output = f64;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(distance_floatspanset_floatspan(receiver, s.inner()))
    }
}

impl Distance<FloatSpanSet> for &'_ FloatSpanSet {
    type Output = f64;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(distance_floatspanset_floatspanset(receiver, ss2.inner()))
    }
}

impl Distance<FloatSpanSet> for f64 {
    type Output = f64;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        meos!(distance_spanset_float(receiver, d))
    }
}

impl Distance<FloatSpanSet> for &'_ f64 {
    type Output = f64;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        meos!(distance_spanset_float(receiver, d))
    }
}

impl Distance<IntSpanSet> for &'_ IntSpan {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(distance_intspanset_intspan(receiver, s.inner()))
    }
}

impl Distance<IntSpanSet> for &'_ IntSpanSet {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(distance_intspanset_intspanset(receiver, ss2.inner()))
    }
}

impl Distance<IntSpanSet> for i32 {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        meos!(distance_spanset_int(receiver, i))
    }
}

impl Distance<IntSpanSet> for &'_ i32 {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        meos!(distance_spanset_int(receiver, i))
    }
}

impl Distance<TsTzSpanSet> for DateTime<Utc> {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = other;
        meos!(distance_spanset_timestamptz(receiver, t))
    }
}

impl Distance<TsTzSpanSet> for &'_ DateTime<Utc> {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = *other;
        meos!(distance_spanset_timestamptz(receiver, t))
    }
}

impl Distance<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(distance_tstzspanset_tstzspan(receiver, s.inner()))
    }
}

impl Distance<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(distance_tstzspanset_tstzspanset(receiver, ss2.inner()))
    }
}

impl Distance<TsTzSpanSet> for &'_ TBox {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        meos!(distance_tstzspanset_tbox(receiver, bbox.inner()))
    }
}

impl Distance<TsTzSpanSet> for &'_ STBox {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        meos!(distance_tstzspanset_stbox(receiver, bbox.inner()))
    }
}

/// The operand types `e_contains` takes, each with its own answer.
pub trait EContains<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `e_contains` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn e_contains_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl EContains<TGeometry> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn e_contains_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(econtains_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EContains<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn e_contains_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(econtains_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EContains<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn e_contains_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(econtains_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EContains<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn e_contains_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(econtains_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EContains<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn e_contains_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(econtains_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `e_covers` takes, each with its own answer.
pub trait ECovers<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `e_covers` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn e_covers_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl ECovers<TGeometry> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn e_covers_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(ecovers_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ECovers<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn e_covers_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ecovers_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ECovers<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn e_covers_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ecovers_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ECovers<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn e_covers_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ecovers_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ECovers<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn e_covers_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ecovers_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `e_disjoint` takes, each with its own answer.
pub trait EDisjoint<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `e_disjoint` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn e_disjoint_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl EDisjoint<TGeomPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn e_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(edisjoint_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EDisjoint<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<bool>;
    unsafe fn e_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EDisjoint<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<bool>;
    unsafe fn e_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EDisjoint<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<bool>;
    unsafe fn e_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EDisjoint<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EDisjoint<TGeogPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn e_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(edisjoint_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EDisjoint<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<bool>;
    unsafe fn e_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EDisjoint<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<bool>;
    unsafe fn e_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EDisjoint<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<bool>;
    unsafe fn e_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EDisjoint<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EDisjoint<TGeometry> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn e_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(edisjoint_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EDisjoint<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn e_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EDisjoint<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn e_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EDisjoint<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn e_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EDisjoint<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn e_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EDisjoint<TGeography> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn e_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(edisjoint_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EDisjoint<TGeography> for &'_ TGeography {
    type Output = Option<bool>;
    unsafe fn e_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EDisjoint<TGeography> for &'_ TGeographyInstant {
    type Output = Option<bool>;
    unsafe fn e_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EDisjoint<TGeography> for &'_ TGeographySequence {
    type Output = Option<bool>;
    unsafe fn e_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EDisjoint<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<bool>;
    unsafe fn e_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `e_equal` takes, each with its own answer.
pub trait EEqual<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `e_equal` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn e_equal_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl EEqual<TBool> for bool {
    type Output = bool;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let b = other;
        meos!(ever_eq_tbool_bool(receiver, b))
    }
}

impl EEqual<TBool> for &'_ bool {
    type Output = bool;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let b = *other;
        meos!(ever_eq_tbool_bool(receiver, b))
    }
}

impl EEqual<TBool> for &'_ TBool {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EEqual<TBool> for &'_ TBoolInstant {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EEqual<TBool> for &'_ TBoolSequence {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EEqual<TBool> for &'_ TBoolSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EEqual<TText> for &'_ str {
    type Output = bool;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(ever_eq_ttext_text(receiver, txt))
    }
}

impl EEqual<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EEqual<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EEqual<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EEqual<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EEqual<TInt> for i32 {
    type Output = bool;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(ever_eq_tint_int(receiver, i))
    }
}

impl EEqual<TInt> for &'_ i32 {
    type Output = bool;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(ever_eq_tint_int(receiver, i))
    }
}

impl EEqual<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EEqual<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EEqual<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EEqual<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EEqual<TFloat> for f64 {
    type Output = bool;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(ever_eq_tfloat_float(receiver, d))
    }
}

impl EEqual<TFloat> for &'_ f64 {
    type Output = bool;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(ever_eq_tfloat_float(receiver, d))
    }
}

impl EEqual<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EEqual<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EEqual<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EEqual<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EEqual<TGeomPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(ever_eq_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EEqual<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EEqual<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EEqual<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EEqual<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EEqual<TGeogPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(ever_eq_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EEqual<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EEqual<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EEqual<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EEqual<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EEqual<TGeometry> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(ever_eq_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EEqual<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EEqual<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EEqual<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EEqual<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EEqual<TGeography> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(ever_eq_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EEqual<TGeography> for &'_ TGeography {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EEqual<TGeography> for &'_ TGeographyInstant {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EEqual<TGeography> for &'_ TGeographySequence {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EEqual<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<bool>;
    unsafe fn e_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `e_greater_equal` takes, each with its own answer.
pub trait EGreaterEqual<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `e_greater_equal` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn e_greater_equal_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl EGreaterEqual<TText> for &'_ str {
    type Output = bool;
    unsafe fn e_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(ever_ge_ttext_text(receiver, txt))
    }
}

impl EGreaterEqual<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn e_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EGreaterEqual<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn e_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EGreaterEqual<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn e_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EGreaterEqual<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EGreaterEqual<TInt> for i32 {
    type Output = bool;
    unsafe fn e_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(ever_ge_tint_int(receiver, i))
    }
}

impl EGreaterEqual<TInt> for &'_ i32 {
    type Output = bool;
    unsafe fn e_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(ever_ge_tint_int(receiver, i))
    }
}

impl EGreaterEqual<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn e_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EGreaterEqual<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn e_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EGreaterEqual<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn e_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EGreaterEqual<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EGreaterEqual<TFloat> for f64 {
    type Output = bool;
    unsafe fn e_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(ever_ge_tfloat_float(receiver, d))
    }
}

impl EGreaterEqual<TFloat> for &'_ f64 {
    type Output = bool;
    unsafe fn e_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(ever_ge_tfloat_float(receiver, d))
    }
}

impl EGreaterEqual<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn e_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EGreaterEqual<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn e_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EGreaterEqual<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn e_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EGreaterEqual<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `e_greater_than` takes, each with its own answer.
pub trait EGreaterThan<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `e_greater_than` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn e_greater_than_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl EGreaterThan<TText> for &'_ str {
    type Output = bool;
    unsafe fn e_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(ever_gt_ttext_text(receiver, txt))
    }
}

impl EGreaterThan<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn e_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EGreaterThan<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn e_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EGreaterThan<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn e_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EGreaterThan<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EGreaterThan<TInt> for i32 {
    type Output = bool;
    unsafe fn e_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(ever_gt_tint_int(receiver, i))
    }
}

impl EGreaterThan<TInt> for &'_ i32 {
    type Output = bool;
    unsafe fn e_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(ever_gt_tint_int(receiver, i))
    }
}

impl EGreaterThan<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn e_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EGreaterThan<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn e_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EGreaterThan<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn e_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EGreaterThan<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EGreaterThan<TFloat> for f64 {
    type Output = bool;
    unsafe fn e_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(ever_gt_tfloat_float(receiver, d))
    }
}

impl EGreaterThan<TFloat> for &'_ f64 {
    type Output = bool;
    unsafe fn e_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(ever_gt_tfloat_float(receiver, d))
    }
}

impl EGreaterThan<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn e_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EGreaterThan<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn e_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EGreaterThan<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn e_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EGreaterThan<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `e_intersects` takes, each with its own answer.
pub trait EIntersects<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `e_intersects` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn e_intersects_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl EIntersects<TGeomPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn e_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(eintersects_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EIntersects<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<bool>;
    unsafe fn e_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(eintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EIntersects<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<bool>;
    unsafe fn e_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(eintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EIntersects<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<bool>;
    unsafe fn e_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(eintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EIntersects<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(eintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EIntersects<TGeogPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn e_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(eintersects_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EIntersects<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<bool>;
    unsafe fn e_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(eintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EIntersects<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<bool>;
    unsafe fn e_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(eintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EIntersects<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<bool>;
    unsafe fn e_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(eintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EIntersects<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(eintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EIntersects<TGeometry> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn e_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(eintersects_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EIntersects<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn e_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(eintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EIntersects<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn e_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(eintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EIntersects<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn e_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(eintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EIntersects<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn e_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(eintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EIntersects<TGeography> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn e_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(eintersects_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EIntersects<TGeography> for &'_ TGeography {
    type Output = Option<bool>;
    unsafe fn e_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(eintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EIntersects<TGeography> for &'_ TGeographyInstant {
    type Output = Option<bool>;
    unsafe fn e_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(eintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EIntersects<TGeography> for &'_ TGeographySequence {
    type Output = Option<bool>;
    unsafe fn e_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(eintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EIntersects<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<bool>;
    unsafe fn e_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(eintersects_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `e_less_equal` takes, each with its own answer.
pub trait ELessEqual<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `e_less_equal` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn e_less_equal_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl ELessEqual<TText> for &'_ str {
    type Output = bool;
    unsafe fn e_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(ever_le_ttext_text(receiver, txt))
    }
}

impl ELessEqual<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn e_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ELessEqual<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn e_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ELessEqual<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn e_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ELessEqual<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ELessEqual<TInt> for i32 {
    type Output = bool;
    unsafe fn e_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(ever_le_tint_int(receiver, i))
    }
}

impl ELessEqual<TInt> for &'_ i32 {
    type Output = bool;
    unsafe fn e_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(ever_le_tint_int(receiver, i))
    }
}

impl ELessEqual<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn e_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ELessEqual<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn e_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ELessEqual<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn e_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ELessEqual<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ELessEqual<TFloat> for f64 {
    type Output = bool;
    unsafe fn e_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(ever_le_tfloat_float(receiver, d))
    }
}

impl ELessEqual<TFloat> for &'_ f64 {
    type Output = bool;
    unsafe fn e_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(ever_le_tfloat_float(receiver, d))
    }
}

impl ELessEqual<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn e_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ELessEqual<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn e_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ELessEqual<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn e_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ELessEqual<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `e_less_than` takes, each with its own answer.
pub trait ELessThan<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `e_less_than` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn e_less_than_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl ELessThan<TText> for &'_ str {
    type Output = bool;
    unsafe fn e_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(ever_lt_ttext_text(receiver, txt))
    }
}

impl ELessThan<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn e_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ELessThan<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn e_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ELessThan<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn e_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ELessThan<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ELessThan<TInt> for i32 {
    type Output = bool;
    unsafe fn e_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(ever_lt_tint_int(receiver, i))
    }
}

impl ELessThan<TInt> for &'_ i32 {
    type Output = bool;
    unsafe fn e_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(ever_lt_tint_int(receiver, i))
    }
}

impl ELessThan<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn e_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ELessThan<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn e_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ELessThan<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn e_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ELessThan<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ELessThan<TFloat> for f64 {
    type Output = bool;
    unsafe fn e_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(ever_lt_tfloat_float(receiver, d))
    }
}

impl ELessThan<TFloat> for &'_ f64 {
    type Output = bool;
    unsafe fn e_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(ever_lt_tfloat_float(receiver, d))
    }
}

impl ELessThan<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn e_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ELessThan<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn e_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ELessThan<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn e_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ELessThan<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `e_not_equal` takes, each with its own answer.
pub trait ENotEqual<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `e_not_equal` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn e_not_equal_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl ENotEqual<TBool> for bool {
    type Output = bool;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let b = other;
        meos!(ever_ne_tbool_bool(receiver, b))
    }
}

impl ENotEqual<TBool> for &'_ bool {
    type Output = bool;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let b = *other;
        meos!(ever_ne_tbool_bool(receiver, b))
    }
}

impl ENotEqual<TBool> for &'_ TBool {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ENotEqual<TBool> for &'_ TBoolInstant {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ENotEqual<TBool> for &'_ TBoolSequence {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ENotEqual<TBool> for &'_ TBoolSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ENotEqual<TText> for &'_ str {
    type Output = bool;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(ever_ne_ttext_text(receiver, txt))
    }
}

impl ENotEqual<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ENotEqual<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ENotEqual<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ENotEqual<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ENotEqual<TInt> for i32 {
    type Output = bool;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(ever_ne_tint_int(receiver, i))
    }
}

impl ENotEqual<TInt> for &'_ i32 {
    type Output = bool;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(ever_ne_tint_int(receiver, i))
    }
}

impl ENotEqual<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ENotEqual<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ENotEqual<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ENotEqual<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ENotEqual<TFloat> for f64 {
    type Output = bool;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(ever_ne_tfloat_float(receiver, d))
    }
}

impl ENotEqual<TFloat> for &'_ f64 {
    type Output = bool;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(ever_ne_tfloat_float(receiver, d))
    }
}

impl ENotEqual<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ENotEqual<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ENotEqual<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl ENotEqual<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ENotEqual<TGeomPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(ever_ne_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ENotEqual<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ENotEqual<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ENotEqual<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ENotEqual<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ENotEqual<TGeogPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(ever_ne_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ENotEqual<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ENotEqual<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ENotEqual<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ENotEqual<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ENotEqual<TGeometry> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(ever_ne_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ENotEqual<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ENotEqual<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ENotEqual<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ENotEqual<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ENotEqual<TGeography> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(ever_ne_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ENotEqual<TGeography> for &'_ TGeography {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ENotEqual<TGeography> for &'_ TGeographyInstant {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ENotEqual<TGeography> for &'_ TGeographySequence {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ENotEqual<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<bool>;
    unsafe fn e_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `e_overlaps` takes, each with its own answer.
pub trait EOverlaps<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `e_overlaps` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn e_overlaps_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl EOverlaps<TBool> for &'_ TsTzSpan {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(ever_overlaps_temporal_tstzspan(receiver, s.inner())[no_answer])
    }
}

impl EOverlaps<TBool> for &'_ TsTzSpanSet {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(ever_overlaps_temporal_tstzspanset(receiver, ss.inner())[no_answer])
    }
}

impl EOverlaps<TBool> for &'_ TBool {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EOverlaps<TBool> for &'_ TBoolInstant {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EOverlaps<TBool> for &'_ TBoolSequence {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EOverlaps<TBool> for &'_ TBoolSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EOverlaps<TText> for &'_ TsTzSpan {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(ever_overlaps_temporal_tstzspan(receiver, s.inner())[no_answer])
    }
}

impl EOverlaps<TText> for &'_ TsTzSpanSet {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(ever_overlaps_temporal_tstzspanset(receiver, ss.inner())[no_answer])
    }
}

impl EOverlaps<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EOverlaps<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EOverlaps<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EOverlaps<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EOverlaps<TInt> for &'_ TBox {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(ever_overlaps_tnumber_tbox(receiver, bbox.inner())[no_answer])
    }
}

impl EOverlaps<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EOverlaps<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EOverlaps<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EOverlaps<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EOverlaps<TFloat> for &'_ TBox {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(ever_overlaps_tnumber_tbox(receiver, bbox.inner())[no_answer])
    }
}

impl EOverlaps<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EOverlaps<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EOverlaps<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EOverlaps<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EOverlaps<TGeomPoint> for &'_ STBox {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(ever_overlaps_tgeo_stbox(receiver, bbox.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EOverlaps<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EOverlaps<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EOverlaps<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EOverlaps<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EOverlaps<TGeogPoint> for &'_ STBox {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(ever_overlaps_tgeo_stbox(receiver, bbox.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EOverlaps<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EOverlaps<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EOverlaps<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EOverlaps<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EOverlaps<TGeometry> for &'_ STBox {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(ever_overlaps_tgeo_stbox(receiver, bbox.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EOverlaps<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EOverlaps<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EOverlaps<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EOverlaps<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EOverlaps<TGeography> for &'_ STBox {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(ever_overlaps_tgeo_stbox(receiver, bbox.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EOverlaps<TGeography> for &'_ TGeography {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EOverlaps<TGeography> for &'_ TGeographyInstant {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EOverlaps<TGeography> for &'_ TGeographySequence {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EOverlaps<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<bool>;
    unsafe fn e_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `e_touches` takes, each with its own answer.
pub trait ETouches<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `e_touches` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn e_touches_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl ETouches<TGeometry> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn e_touches_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(etouches_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ETouches<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn e_touches_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(etouches_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ETouches<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn e_touches_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(etouches_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ETouches<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn e_touches_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(etouches_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl ETouches<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn e_touches_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(etouches_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `ever_disjoint` takes, each with its own answer.
pub trait EverDisjoint<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `ever_disjoint` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn ever_disjoint_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl EverDisjoint<TGeomPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn ever_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(edisjoint_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverDisjoint<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<bool>;
    unsafe fn ever_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverDisjoint<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<bool>;
    unsafe fn ever_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverDisjoint<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<bool>;
    unsafe fn ever_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverDisjoint<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverDisjoint<TGeogPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn ever_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(edisjoint_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverDisjoint<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<bool>;
    unsafe fn ever_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverDisjoint<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<bool>;
    unsafe fn ever_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverDisjoint<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<bool>;
    unsafe fn ever_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverDisjoint<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverDisjoint<TGeometry> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn ever_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(edisjoint_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverDisjoint<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn ever_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverDisjoint<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn ever_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverDisjoint<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn ever_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverDisjoint<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverDisjoint<TGeography> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn ever_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(edisjoint_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverDisjoint<TGeography> for &'_ TGeography {
    type Output = Option<bool>;
    unsafe fn ever_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverDisjoint<TGeography> for &'_ TGeographyInstant {
    type Output = Option<bool>;
    unsafe fn ever_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverDisjoint<TGeography> for &'_ TGeographySequence {
    type Output = Option<bool>;
    unsafe fn ever_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverDisjoint<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(edisjoint_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `ever_equal` takes, each with its own answer.
pub trait EverEqual<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `ever_equal` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn ever_equal_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl EverEqual<TBool> for bool {
    type Output = bool;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let b = other;
        meos!(ever_eq_tbool_bool(receiver, b))
    }
}

impl EverEqual<TBool> for &'_ bool {
    type Output = bool;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let b = *other;
        meos!(ever_eq_tbool_bool(receiver, b))
    }
}

impl EverEqual<TBool> for &'_ TBool {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverEqual<TBool> for &'_ TBoolInstant {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverEqual<TBool> for &'_ TBoolSequence {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverEqual<TBool> for &'_ TBoolSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverEqual<TText> for &'_ str {
    type Output = bool;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(ever_eq_ttext_text(receiver, txt))
    }
}

impl EverEqual<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverEqual<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverEqual<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverEqual<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverEqual<TInt> for i32 {
    type Output = bool;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(ever_eq_tint_int(receiver, i))
    }
}

impl EverEqual<TInt> for &'_ i32 {
    type Output = bool;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(ever_eq_tint_int(receiver, i))
    }
}

impl EverEqual<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverEqual<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverEqual<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverEqual<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverEqual<TFloat> for f64 {
    type Output = bool;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(ever_eq_tfloat_float(receiver, d))
    }
}

impl EverEqual<TFloat> for &'_ f64 {
    type Output = bool;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(ever_eq_tfloat_float(receiver, d))
    }
}

impl EverEqual<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverEqual<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverEqual<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverEqual<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverEqual<TGeomPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(ever_eq_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverEqual<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverEqual<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverEqual<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverEqual<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverEqual<TGeogPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(ever_eq_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverEqual<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverEqual<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverEqual<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverEqual<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverEqual<TGeometry> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(ever_eq_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverEqual<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverEqual<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverEqual<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverEqual<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverEqual<TGeography> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(ever_eq_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverEqual<TGeography> for &'_ TGeography {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverEqual<TGeography> for &'_ TGeographyInstant {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverEqual<TGeography> for &'_ TGeographySequence {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverEqual<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_eq_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `ever_greater_equal` takes, each with its own answer.
pub trait EverGreaterEqual<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `ever_greater_equal` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn ever_greater_equal_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl EverGreaterEqual<TText> for &'_ str {
    type Output = bool;
    unsafe fn ever_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let txt = other;
        meos!(ever_ge_ttext_text(receiver, txt))
    }
}

impl EverGreaterEqual<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn ever_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(ever_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverGreaterEqual<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn ever_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(ever_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverGreaterEqual<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn ever_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(ever_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverGreaterEqual<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(ever_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverGreaterEqual<TInt> for i32 {
    type Output = bool;
    unsafe fn ever_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let i = other;
        meos!(ever_ge_tint_int(receiver, i))
    }
}

impl EverGreaterEqual<TInt> for &'_ i32 {
    type Output = bool;
    unsafe fn ever_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let i = *other;
        meos!(ever_ge_tint_int(receiver, i))
    }
}

impl EverGreaterEqual<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn ever_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(ever_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverGreaterEqual<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn ever_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(ever_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverGreaterEqual<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn ever_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(ever_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverGreaterEqual<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(ever_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverGreaterEqual<TFloat> for f64 {
    type Output = bool;
    unsafe fn ever_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let d = other;
        meos!(ever_ge_tfloat_float(receiver, d))
    }
}

impl EverGreaterEqual<TFloat> for &'_ f64 {
    type Output = bool;
    unsafe fn ever_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let d = *other;
        meos!(ever_ge_tfloat_float(receiver, d))
    }
}

impl EverGreaterEqual<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn ever_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(ever_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverGreaterEqual<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn ever_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(ever_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverGreaterEqual<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn ever_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(ever_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverGreaterEqual<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(ever_ge_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `ever_greater_than` takes, each with its own answer.
pub trait EverGreaterThan<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `ever_greater_than` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn ever_greater_than_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl EverGreaterThan<TText> for &'_ str {
    type Output = bool;
    unsafe fn ever_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let txt = other;
        meos!(ever_gt_ttext_text(receiver, txt))
    }
}

impl EverGreaterThan<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn ever_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(ever_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverGreaterThan<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn ever_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(ever_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverGreaterThan<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn ever_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(ever_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverGreaterThan<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(ever_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverGreaterThan<TInt> for i32 {
    type Output = bool;
    unsafe fn ever_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let i = other;
        meos!(ever_gt_tint_int(receiver, i))
    }
}

impl EverGreaterThan<TInt> for &'_ i32 {
    type Output = bool;
    unsafe fn ever_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let i = *other;
        meos!(ever_gt_tint_int(receiver, i))
    }
}

impl EverGreaterThan<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn ever_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(ever_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverGreaterThan<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn ever_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(ever_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverGreaterThan<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn ever_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(ever_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverGreaterThan<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(ever_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverGreaterThan<TFloat> for f64 {
    type Output = bool;
    unsafe fn ever_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let d = other;
        meos!(ever_gt_tfloat_float(receiver, d))
    }
}

impl EverGreaterThan<TFloat> for &'_ f64 {
    type Output = bool;
    unsafe fn ever_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let d = *other;
        meos!(ever_gt_tfloat_float(receiver, d))
    }
}

impl EverGreaterThan<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn ever_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(ever_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverGreaterThan<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn ever_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(ever_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverGreaterThan<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn ever_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(ever_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverGreaterThan<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(ever_gt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `ever_less_equal` takes, each with its own answer.
pub trait EverLessEqual<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `ever_less_equal` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn ever_less_equal_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl EverLessEqual<TText> for &'_ str {
    type Output = bool;
    unsafe fn ever_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(ever_le_ttext_text(receiver, txt))
    }
}

impl EverLessEqual<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn ever_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverLessEqual<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn ever_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverLessEqual<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn ever_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverLessEqual<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverLessEqual<TInt> for i32 {
    type Output = bool;
    unsafe fn ever_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(ever_le_tint_int(receiver, i))
    }
}

impl EverLessEqual<TInt> for &'_ i32 {
    type Output = bool;
    unsafe fn ever_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(ever_le_tint_int(receiver, i))
    }
}

impl EverLessEqual<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn ever_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverLessEqual<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn ever_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverLessEqual<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn ever_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverLessEqual<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverLessEqual<TFloat> for f64 {
    type Output = bool;
    unsafe fn ever_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(ever_le_tfloat_float(receiver, d))
    }
}

impl EverLessEqual<TFloat> for &'_ f64 {
    type Output = bool;
    unsafe fn ever_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(ever_le_tfloat_float(receiver, d))
    }
}

impl EverLessEqual<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn ever_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverLessEqual<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn ever_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverLessEqual<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn ever_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverLessEqual<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_le_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `ever_less_than` takes, each with its own answer.
pub trait EverLessThan<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `ever_less_than` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn ever_less_than_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl EverLessThan<TText> for &'_ str {
    type Output = bool;
    unsafe fn ever_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(ever_lt_ttext_text(receiver, txt))
    }
}

impl EverLessThan<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn ever_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverLessThan<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn ever_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverLessThan<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn ever_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverLessThan<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverLessThan<TInt> for i32 {
    type Output = bool;
    unsafe fn ever_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(ever_lt_tint_int(receiver, i))
    }
}

impl EverLessThan<TInt> for &'_ i32 {
    type Output = bool;
    unsafe fn ever_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(ever_lt_tint_int(receiver, i))
    }
}

impl EverLessThan<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn ever_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverLessThan<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn ever_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverLessThan<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn ever_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverLessThan<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverLessThan<TFloat> for f64 {
    type Output = bool;
    unsafe fn ever_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(ever_lt_tfloat_float(receiver, d))
    }
}

impl EverLessThan<TFloat> for &'_ f64 {
    type Output = bool;
    unsafe fn ever_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(ever_lt_tfloat_float(receiver, d))
    }
}

impl EverLessThan<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn ever_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverLessThan<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn ever_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverLessThan<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn ever_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverLessThan<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_lt_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `ever_not_equal` takes, each with its own answer.
pub trait EverNotEqual<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `ever_not_equal` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn ever_not_equal_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl EverNotEqual<TBool> for bool {
    type Output = bool;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let b = other;
        meos!(ever_ne_tbool_bool(receiver, b))
    }
}

impl EverNotEqual<TBool> for &'_ bool {
    type Output = bool;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let b = *other;
        meos!(ever_ne_tbool_bool(receiver, b))
    }
}

impl EverNotEqual<TBool> for &'_ TBool {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverNotEqual<TBool> for &'_ TBoolInstant {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverNotEqual<TBool> for &'_ TBoolSequence {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverNotEqual<TBool> for &'_ TBoolSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverNotEqual<TText> for &'_ str {
    type Output = bool;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(ever_ne_ttext_text(receiver, txt))
    }
}

impl EverNotEqual<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverNotEqual<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverNotEqual<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverNotEqual<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverNotEqual<TInt> for i32 {
    type Output = bool;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(ever_ne_tint_int(receiver, i))
    }
}

impl EverNotEqual<TInt> for &'_ i32 {
    type Output = bool;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(ever_ne_tint_int(receiver, i))
    }
}

impl EverNotEqual<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverNotEqual<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverNotEqual<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverNotEqual<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverNotEqual<TFloat> for f64 {
    type Output = bool;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(ever_ne_tfloat_float(receiver, d))
    }
}

impl EverNotEqual<TFloat> for &'_ f64 {
    type Output = bool;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(ever_ne_tfloat_float(receiver, d))
    }
}

impl EverNotEqual<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverNotEqual<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverNotEqual<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverNotEqual<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverNotEqual<TGeomPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(ever_ne_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverNotEqual<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverNotEqual<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverNotEqual<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverNotEqual<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverNotEqual<TGeogPoint> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(ever_ne_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverNotEqual<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverNotEqual<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverNotEqual<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverNotEqual<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverNotEqual<TGeometry> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(ever_ne_tgeo_geo(receiver, crate::call::Geometry(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverNotEqual<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverNotEqual<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverNotEqual<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverNotEqual<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverNotEqual<TGeography> for &'_ geos::Geometry {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(ever_ne_tgeo_geo(receiver, crate::call::Geography(gs))[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverNotEqual<TGeography> for &'_ TGeography {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverNotEqual<TGeography> for &'_ TGeographyInstant {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverNotEqual<TGeography> for &'_ TGeographySequence {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverNotEqual<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_ne_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `ever_overlaps` takes, each with its own answer.
pub trait EverOverlaps<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `ever_overlaps` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn ever_overlaps_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl EverOverlaps<TBool> for &'_ TsTzSpan {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(ever_overlaps_temporal_tstzspan(receiver, s.inner())[no_answer])
    }
}

impl EverOverlaps<TBool> for &'_ TsTzSpanSet {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(ever_overlaps_temporal_tstzspanset(receiver, ss.inner())[no_answer])
    }
}

impl EverOverlaps<TBool> for &'_ TBool {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverOverlaps<TBool> for &'_ TBoolInstant {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverOverlaps<TBool> for &'_ TBoolSequence {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverOverlaps<TBool> for &'_ TBoolSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverOverlaps<TText> for &'_ TsTzSpan {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(ever_overlaps_temporal_tstzspan(receiver, s.inner())[no_answer])
    }
}

impl EverOverlaps<TText> for &'_ TsTzSpanSet {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(ever_overlaps_temporal_tstzspanset(receiver, ss.inner())[no_answer])
    }
}

impl EverOverlaps<TText> for &'_ TText {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverOverlaps<TText> for &'_ TTextInstant {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverOverlaps<TText> for &'_ TTextSequence {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverOverlaps<TText> for &'_ TTextSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverOverlaps<TInt> for &'_ TBox {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(ever_overlaps_tnumber_tbox(receiver, bbox.inner())[no_answer])
    }
}

impl EverOverlaps<TInt> for &'_ TInt {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverOverlaps<TInt> for &'_ TIntInstant {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverOverlaps<TInt> for &'_ TIntSequence {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverOverlaps<TInt> for &'_ TIntSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverOverlaps<TFloat> for &'_ TBox {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(ever_overlaps_tnumber_tbox(receiver, bbox.inner())[no_answer])
    }
}

impl EverOverlaps<TFloat> for &'_ TFloat {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverOverlaps<TFloat> for &'_ TFloatInstant {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverOverlaps<TFloat> for &'_ TFloatSequence {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

impl EverOverlaps<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_temporal_temporal(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverOverlaps<TGeomPoint> for &'_ STBox {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(ever_overlaps_tgeo_stbox(receiver, bbox.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverOverlaps<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverOverlaps<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverOverlaps<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverOverlaps<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverOverlaps<TGeogPoint> for &'_ STBox {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(ever_overlaps_tgeo_stbox(receiver, bbox.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverOverlaps<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverOverlaps<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverOverlaps<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverOverlaps<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverOverlaps<TGeometry> for &'_ STBox {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(ever_overlaps_tgeo_stbox(receiver, bbox.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverOverlaps<TGeometry> for &'_ TGeometry {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverOverlaps<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverOverlaps<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverOverlaps<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverOverlaps<TGeography> for &'_ STBox {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(ever_overlaps_tgeo_stbox(receiver, bbox.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverOverlaps<TGeography> for &'_ TGeography {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverOverlaps<TGeography> for &'_ TGeographyInstant {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverOverlaps<TGeography> for &'_ TGeographySequence {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl EverOverlaps<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<bool>;
    unsafe fn ever_overlaps_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ever_overlaps_tgeo_tgeo(receiver, temp2.inner())[no_answer])
    }
}

/// The operand types `front` takes, each with its own answer.
pub trait Front<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `front` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn front_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl Front<TGeomPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn front_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(front_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Front<TGeomPoint> for &'_ TGeomPoint {
    type Output = bool;
    unsafe fn front_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(front_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Front<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = bool;
    unsafe fn front_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(front_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Front<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = bool;
    unsafe fn front_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(front_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Front<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = bool;
    unsafe fn front_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(front_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Front<TGeometry> for &'_ STBox {
    type Output = bool;
    unsafe fn front_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(front_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Front<TGeometry> for &'_ TGeometry {
    type Output = bool;
    unsafe fn front_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(front_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Front<TGeometry> for &'_ TGeometryInstant {
    type Output = bool;
    unsafe fn front_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(front_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Front<TGeometry> for &'_ TGeometrySequence {
    type Output = bool;
    unsafe fn front_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(front_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Front<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = bool;
    unsafe fn front_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(front_tspatial_tspatial(receiver, temp2.inner()))
    }
}

/// The operand types `intersection` takes, each with its own answer.
pub trait Intersection<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `intersection` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn intersection_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl Intersection<BigIntSet> for i64 {
    type Output = Option<BigIntSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        meos!(intersection_set_bigint(receiver, i))
    }
}

impl Intersection<BigIntSet> for &'_ i64 {
    type Output = Option<BigIntSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        meos!(intersection_set_bigint(receiver, i))
    }
}

impl Intersection<BigIntSet> for &'_ BigIntSet {
    type Output = Option<BigIntSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(intersection_set_set(receiver, s2.inner()))
    }
}

impl Intersection<BigIntSet> for &'_ BigIntSpan {
    type Output = Option<BigIntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        meos!(intersection_set_span(receiver, s.inner()))
    }
}

impl Intersection<BigIntSet> for &'_ BigIntSpanSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        meos!(intersection_set_spanset(receiver, ss.inner()))
    }
}

impl Intersection<DateSet> for NaiveDate {
    type Output = Option<DateSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        meos!(intersection_set_date(receiver, d))
    }
}

impl Intersection<DateSet> for &'_ NaiveDate {
    type Output = Option<DateSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        meos!(intersection_set_date(receiver, d))
    }
}

impl Intersection<DateSet> for &'_ DateSet {
    type Output = Option<DateSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(intersection_set_set(receiver, s2.inner()))
    }
}

impl Intersection<DateSet> for &'_ DateSpan {
    type Output = Option<DateSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        meos!(intersection_set_span(receiver, s.inner()))
    }
}

impl Intersection<DateSet> for &'_ DateSpanSet {
    type Output = Option<DateSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        meos!(intersection_set_spanset(receiver, ss.inner()))
    }
}

impl Intersection<FloatSet> for f64 {
    type Output = Option<FloatSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        meos!(intersection_set_float(receiver, d))
    }
}

impl Intersection<FloatSet> for &'_ f64 {
    type Output = Option<FloatSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        meos!(intersection_set_float(receiver, d))
    }
}

impl Intersection<FloatSet> for &'_ FloatSet {
    type Output = Option<FloatSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(intersection_set_set(receiver, s2.inner()))
    }
}

impl Intersection<FloatSet> for &'_ FloatSpan {
    type Output = Option<FloatSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        meos!(intersection_set_span(receiver, s.inner()))
    }
}

impl Intersection<FloatSet> for &'_ FloatSpanSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        meos!(intersection_set_spanset(receiver, ss.inner()))
    }
}

impl Intersection<IntSet> for i32 {
    type Output = Option<IntSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        meos!(intersection_set_int(receiver, i))
    }
}

impl Intersection<IntSet> for &'_ i32 {
    type Output = Option<IntSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        meos!(intersection_set_int(receiver, i))
    }
}

impl Intersection<IntSet> for &'_ IntSet {
    type Output = Option<IntSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(intersection_set_set(receiver, s2.inner()))
    }
}

impl Intersection<IntSet> for &'_ IntSpan {
    type Output = Option<IntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        meos!(intersection_set_span(receiver, s.inner()))
    }
}

impl Intersection<IntSet> for &'_ IntSpanSet {
    type Output = Option<IntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        meos!(intersection_set_spanset(receiver, ss.inner()))
    }
}

impl Intersection<TextSet> for &'_ str {
    type Output = Option<TextSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let txt = other;
        meos!(intersection_set_text(receiver, txt))
    }
}

impl Intersection<TextSet> for &'_ TextSet {
    type Output = Option<TextSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(intersection_set_set(receiver, s2.inner()))
    }
}

impl Intersection<TsTzSet> for DateTime<Utc> {
    type Output = Option<TsTzSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = other;
        meos!(intersection_set_timestamptz(receiver, t))
    }
}

impl Intersection<TsTzSet> for &'_ DateTime<Utc> {
    type Output = Option<TsTzSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = *other;
        meos!(intersection_set_timestamptz(receiver, t))
    }
}

impl Intersection<TsTzSet> for &'_ TsTzSet {
    type Output = Option<TsTzSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(intersection_set_set(receiver, s2.inner()))
    }
}

impl Intersection<TsTzSet> for &'_ TsTzSpan {
    type Output = Option<TsTzSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        meos!(intersection_set_span(receiver, s.inner()))
    }
}

impl Intersection<TsTzSet> for &'_ TsTzSpanSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        meos!(intersection_set_spanset(receiver, ss.inner()))
    }
}

impl Intersection<BigIntSpan> for i64 {
    type Output = Option<BigIntSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        meos!(intersection_span_bigint(receiver, i))
    }
}

impl Intersection<BigIntSpan> for &'_ i64 {
    type Output = Option<BigIntSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        meos!(intersection_span_bigint(receiver, i))
    }
}

impl Intersection<BigIntSpan> for &'_ BigIntSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        meos!(intersection_span_set(receiver, set.inner()))
    }
}

impl Intersection<BigIntSpan> for &'_ BigIntSpan {
    type Output = Option<BigIntSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(intersection_span_span(receiver, s2.inner()))
    }
}

impl Intersection<BigIntSpan> for &'_ BigIntSpanSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(intersection_span_spanset(receiver, ss.inner()))
    }
}

impl Intersection<DateSpan> for NaiveDate {
    type Output = Option<DateSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        meos!(intersection_span_date(receiver, d))
    }
}

impl Intersection<DateSpan> for &'_ NaiveDate {
    type Output = Option<DateSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        meos!(intersection_span_date(receiver, d))
    }
}

impl Intersection<DateSpan> for &'_ DateSet {
    type Output = Option<DateSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        meos!(intersection_span_set(receiver, set.inner()))
    }
}

impl Intersection<DateSpan> for &'_ DateSpan {
    type Output = Option<DateSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(intersection_span_span(receiver, s2.inner()))
    }
}

impl Intersection<DateSpan> for &'_ DateSpanSet {
    type Output = Option<DateSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(intersection_span_spanset(receiver, ss.inner()))
    }
}

impl Intersection<FloatSpan> for f64 {
    type Output = Option<FloatSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        meos!(intersection_span_float(receiver, d))
    }
}

impl Intersection<FloatSpan> for &'_ f64 {
    type Output = Option<FloatSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        meos!(intersection_span_float(receiver, d))
    }
}

impl Intersection<FloatSpan> for &'_ FloatSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        meos!(intersection_span_set(receiver, set.inner()))
    }
}

impl Intersection<FloatSpan> for &'_ FloatSpan {
    type Output = Option<FloatSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(intersection_span_span(receiver, s2.inner()))
    }
}

impl Intersection<FloatSpan> for &'_ FloatSpanSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(intersection_span_spanset(receiver, ss.inner()))
    }
}

impl Intersection<IntSpan> for i32 {
    type Output = Option<IntSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        meos!(intersection_span_int(receiver, i))
    }
}

impl Intersection<IntSpan> for &'_ i32 {
    type Output = Option<IntSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        meos!(intersection_span_int(receiver, i))
    }
}

impl Intersection<IntSpan> for &'_ IntSet {
    type Output = Option<IntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        meos!(intersection_span_set(receiver, set.inner()))
    }
}

impl Intersection<IntSpan> for &'_ IntSpan {
    type Output = Option<IntSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(intersection_span_span(receiver, s2.inner()))
    }
}

impl Intersection<IntSpan> for &'_ IntSpanSet {
    type Output = Option<IntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(intersection_span_spanset(receiver, ss.inner()))
    }
}

impl Intersection<TsTzSpan> for DateTime<Utc> {
    type Output = Option<TsTzSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = other;
        meos!(intersection_span_timestamptz(receiver, t))
    }
}

impl Intersection<TsTzSpan> for &'_ DateTime<Utc> {
    type Output = Option<TsTzSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = *other;
        meos!(intersection_span_timestamptz(receiver, t))
    }
}

impl Intersection<TsTzSpan> for &'_ TsTzSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        meos!(intersection_span_set(receiver, set.inner()))
    }
}

impl Intersection<TsTzSpan> for &'_ TsTzSpan {
    type Output = Option<TsTzSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(intersection_span_span(receiver, s2.inner()))
    }
}

impl Intersection<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(intersection_span_spanset(receiver, ss.inner()))
    }
}

impl Intersection<BigIntSpanSet> for i64 {
    type Output = Option<BigIntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        meos!(intersection_spanset_bigint(receiver, i))
    }
}

impl Intersection<BigIntSpanSet> for &'_ i64 {
    type Output = Option<BigIntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        meos!(intersection_spanset_bigint(receiver, i))
    }
}

impl Intersection<BigIntSpanSet> for &'_ BigIntSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        meos!(intersection_spanset_set(receiver, set.inner()))
    }
}

impl Intersection<BigIntSpanSet> for &'_ BigIntSpan {
    type Output = Option<BigIntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(intersection_spanset_span(receiver, s.inner()))
    }
}

impl Intersection<BigIntSpanSet> for &'_ BigIntSpanSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(intersection_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Intersection<DateSpanSet> for NaiveDate {
    type Output = Option<DateSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        meos!(intersection_spanset_date(receiver, d))
    }
}

impl Intersection<DateSpanSet> for &'_ NaiveDate {
    type Output = Option<DateSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        meos!(intersection_spanset_date(receiver, d))
    }
}

impl Intersection<DateSpanSet> for &'_ DateSet {
    type Output = Option<DateSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        meos!(intersection_spanset_set(receiver, set.inner()))
    }
}

impl Intersection<DateSpanSet> for &'_ DateSpan {
    type Output = Option<DateSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(intersection_spanset_span(receiver, s.inner()))
    }
}

impl Intersection<DateSpanSet> for &'_ DateSpanSet {
    type Output = Option<DateSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(intersection_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Intersection<FloatSpanSet> for f64 {
    type Output = Option<FloatSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        meos!(intersection_spanset_float(receiver, d))
    }
}

impl Intersection<FloatSpanSet> for &'_ f64 {
    type Output = Option<FloatSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        meos!(intersection_spanset_float(receiver, d))
    }
}

impl Intersection<FloatSpanSet> for &'_ FloatSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        meos!(intersection_spanset_set(receiver, set.inner()))
    }
}

impl Intersection<FloatSpanSet> for &'_ FloatSpan {
    type Output = Option<FloatSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(intersection_spanset_span(receiver, s.inner()))
    }
}

impl Intersection<FloatSpanSet> for &'_ FloatSpanSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(intersection_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Intersection<IntSpanSet> for i32 {
    type Output = Option<IntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        meos!(intersection_spanset_int(receiver, i))
    }
}

impl Intersection<IntSpanSet> for &'_ i32 {
    type Output = Option<IntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        meos!(intersection_spanset_int(receiver, i))
    }
}

impl Intersection<IntSpanSet> for &'_ IntSet {
    type Output = Option<IntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        meos!(intersection_spanset_set(receiver, set.inner()))
    }
}

impl Intersection<IntSpanSet> for &'_ IntSpan {
    type Output = Option<IntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(intersection_spanset_span(receiver, s.inner()))
    }
}

impl Intersection<IntSpanSet> for &'_ IntSpanSet {
    type Output = Option<IntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(intersection_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Intersection<TsTzSpanSet> for DateTime<Utc> {
    type Output = Option<TsTzSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = other;
        meos!(intersection_spanset_timestamptz(receiver, t))
    }
}

impl Intersection<TsTzSpanSet> for &'_ DateTime<Utc> {
    type Output = Option<TsTzSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = *other;
        meos!(intersection_spanset_timestamptz(receiver, t))
    }
}

impl Intersection<TsTzSpanSet> for &'_ TsTzSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        meos!(intersection_spanset_set(receiver, set.inner()))
    }
}

impl Intersection<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = Option<TsTzSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(intersection_spanset_span(receiver, s.inner()))
    }
}

impl Intersection<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(intersection_spanset_spanset(receiver, ss2.inner()))
    }
}

/// The operand types `left` takes, each with its own answer.
pub trait Left<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `left` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn left_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl Left<BigIntSet> for i64 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        meos!(left_set_bigint(receiver, i))
    }
}

impl Left<BigIntSet> for &'_ i64 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        meos!(left_set_bigint(receiver, i))
    }
}

impl Left<BigIntSet> for &'_ BigIntSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(left_set_set(receiver, s2.inner()))
    }
}

impl Left<FloatSet> for f64 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        meos!(left_set_float(receiver, d))
    }
}

impl Left<FloatSet> for &'_ f64 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        meos!(left_set_float(receiver, d))
    }
}

impl Left<FloatSet> for &'_ FloatSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(left_set_set(receiver, s2.inner()))
    }
}

impl Left<IntSet> for i32 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        meos!(left_set_int(receiver, i))
    }
}

impl Left<IntSet> for &'_ i32 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        meos!(left_set_int(receiver, i))
    }
}

impl Left<IntSet> for &'_ IntSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(left_set_set(receiver, s2.inner()))
    }
}

impl Left<TextSet> for &'_ str {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let txt = other;
        meos!(left_set_text(receiver, txt))
    }
}

impl Left<TextSet> for &'_ TextSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(left_set_set(receiver, s2.inner()))
    }
}

impl Left<BigIntSpan> for i64 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        meos!(left_span_bigint(receiver, i))
    }
}

impl Left<BigIntSpan> for &'_ i64 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        meos!(left_span_bigint(receiver, i))
    }
}

impl Left<BigIntSpan> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(left_span_span(receiver, s2.inner()))
    }
}

impl Left<BigIntSpan> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(left_span_spanset(receiver, ss.inner()))
    }
}

impl Left<DateSpan> for &'_ DateSpan {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(left_span_span(receiver, s2.inner()))
    }
}

impl Left<DateSpan> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(left_span_spanset(receiver, ss.inner()))
    }
}

impl Left<FloatSpan> for f64 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        meos!(left_span_float(receiver, d))
    }
}

impl Left<FloatSpan> for &'_ f64 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        meos!(left_span_float(receiver, d))
    }
}

impl Left<FloatSpan> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(left_span_span(receiver, s2.inner()))
    }
}

impl Left<FloatSpan> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(left_span_spanset(receiver, ss.inner()))
    }
}

impl Left<IntSpan> for i32 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        meos!(left_span_int(receiver, i))
    }
}

impl Left<IntSpan> for &'_ i32 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        meos!(left_span_int(receiver, i))
    }
}

impl Left<IntSpan> for &'_ IntSpan {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(left_span_span(receiver, s2.inner()))
    }
}

impl Left<IntSpan> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(left_span_spanset(receiver, ss.inner()))
    }
}

impl Left<TsTzSpan> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(left_span_span(receiver, s2.inner()))
    }
}

impl Left<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(left_span_spanset(receiver, ss.inner()))
    }
}

impl Left<BigIntSpanSet> for i64 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        meos!(left_spanset_bigint(receiver, i))
    }
}

impl Left<BigIntSpanSet> for &'_ i64 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        meos!(left_spanset_bigint(receiver, i))
    }
}

impl Left<BigIntSpanSet> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(left_spanset_span(receiver, s.inner()))
    }
}

impl Left<BigIntSpanSet> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(left_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Left<DateSpanSet> for &'_ DateSpan {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(left_spanset_span(receiver, s.inner()))
    }
}

impl Left<DateSpanSet> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(left_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Left<FloatSpanSet> for f64 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        meos!(left_spanset_float(receiver, d))
    }
}

impl Left<FloatSpanSet> for &'_ f64 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        meos!(left_spanset_float(receiver, d))
    }
}

impl Left<FloatSpanSet> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(left_spanset_span(receiver, s.inner()))
    }
}

impl Left<FloatSpanSet> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(left_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Left<IntSpanSet> for i32 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        meos!(left_spanset_int(receiver, i))
    }
}

impl Left<IntSpanSet> for &'_ i32 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        meos!(left_spanset_int(receiver, i))
    }
}

impl Left<IntSpanSet> for &'_ IntSpan {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(left_spanset_span(receiver, s.inner()))
    }
}

impl Left<IntSpanSet> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(left_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Left<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(left_spanset_span(receiver, s.inner()))
    }
}

impl Left<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(left_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Left<TInt> for &'_ IntSpan {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(left_tnumber_numspan(receiver, s.inner()))
    }
}

impl Left<TInt> for &'_ TBox {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(left_tnumber_tbox(receiver, bbox.inner()))
    }
}

impl Left<TInt> for &'_ TInt {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(left_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Left<TInt> for &'_ TIntInstant {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(left_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Left<TInt> for &'_ TIntSequence {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(left_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Left<TInt> for &'_ TIntSequenceSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(left_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Left<TFloat> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(left_tnumber_numspan(receiver, s.inner()))
    }
}

impl Left<TFloat> for &'_ TBox {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(left_tnumber_tbox(receiver, bbox.inner()))
    }
}

impl Left<TFloat> for &'_ TFloat {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(left_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Left<TFloat> for &'_ TFloatInstant {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(left_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Left<TFloat> for &'_ TFloatSequence {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(left_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Left<TFloat> for &'_ TFloatSequenceSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(left_tnumber_tnumber(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Left<TGeomPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(left_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Left<TGeomPoint> for &'_ TGeomPoint {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(left_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Left<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(left_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Left<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(left_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Left<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(left_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Left<TGeometry> for &'_ STBox {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(left_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Left<TGeometry> for &'_ TGeometry {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(left_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Left<TGeometry> for &'_ TGeometryInstant {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(left_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Left<TGeometry> for &'_ TGeometrySequence {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(left_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Left<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(left_tspatial_tspatial(receiver, temp2.inner()))
    }
}

/// The operand types `minus` takes, each with its own answer.
pub trait Minus<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `minus` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn minus_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl Minus<BigIntSet> for i64 {
    type Output = Option<BigIntSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        meos!(minus_set_bigint(receiver, i))
    }
}

impl Minus<BigIntSet> for &'_ i64 {
    type Output = Option<BigIntSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        meos!(minus_set_bigint(receiver, i))
    }
}

impl Minus<BigIntSet> for &'_ BigIntSet {
    type Output = Option<BigIntSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(minus_set_set(receiver, s2.inner()))
    }
}

impl Minus<BigIntSet> for &'_ BigIntSpan {
    type Output = Option<BigIntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        meos!(minus_set_span(receiver, s.inner()))
    }
}

impl Minus<BigIntSet> for &'_ BigIntSpanSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        meos!(minus_set_spanset(receiver, ss.inner()))
    }
}

impl Minus<DateSet> for NaiveDate {
    type Output = Option<DateSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        meos!(minus_set_date(receiver, d))
    }
}

impl Minus<DateSet> for &'_ NaiveDate {
    type Output = Option<DateSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        meos!(minus_set_date(receiver, d))
    }
}

impl Minus<DateSet> for &'_ DateSet {
    type Output = Option<DateSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(minus_set_set(receiver, s2.inner()))
    }
}

impl Minus<DateSet> for &'_ DateSpan {
    type Output = Option<DateSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        meos!(minus_set_span(receiver, s.inner()))
    }
}

impl Minus<DateSet> for &'_ DateSpanSet {
    type Output = Option<DateSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        meos!(minus_set_spanset(receiver, ss.inner()))
    }
}

impl Minus<FloatSet> for f64 {
    type Output = Option<FloatSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        meos!(minus_set_float(receiver, d))
    }
}

impl Minus<FloatSet> for &'_ f64 {
    type Output = Option<FloatSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        meos!(minus_set_float(receiver, d))
    }
}

impl Minus<FloatSet> for &'_ FloatSet {
    type Output = Option<FloatSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(minus_set_set(receiver, s2.inner()))
    }
}

impl Minus<FloatSet> for &'_ FloatSpan {
    type Output = Option<FloatSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        meos!(minus_set_span(receiver, s.inner()))
    }
}

impl Minus<FloatSet> for &'_ FloatSpanSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        meos!(minus_set_spanset(receiver, ss.inner()))
    }
}

impl Minus<IntSet> for i32 {
    type Output = Option<IntSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        meos!(minus_set_int(receiver, i))
    }
}

impl Minus<IntSet> for &'_ i32 {
    type Output = Option<IntSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        meos!(minus_set_int(receiver, i))
    }
}

impl Minus<IntSet> for &'_ IntSet {
    type Output = Option<IntSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(minus_set_set(receiver, s2.inner()))
    }
}

impl Minus<IntSet> for &'_ IntSpan {
    type Output = Option<IntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        meos!(minus_set_span(receiver, s.inner()))
    }
}

impl Minus<IntSet> for &'_ IntSpanSet {
    type Output = Option<IntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        meos!(minus_set_spanset(receiver, ss.inner()))
    }
}

impl Minus<TextSet> for &'_ str {
    type Output = Option<TextSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let txt = other;
        meos!(minus_set_text(receiver, txt))
    }
}

impl Minus<TextSet> for &'_ TextSet {
    type Output = Option<TextSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(minus_set_set(receiver, s2.inner()))
    }
}

impl Minus<TsTzSet> for DateTime<Utc> {
    type Output = Option<TsTzSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = other;
        meos!(minus_set_timestamptz(receiver, t))
    }
}

impl Minus<TsTzSet> for &'_ DateTime<Utc> {
    type Output = Option<TsTzSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = *other;
        meos!(minus_set_timestamptz(receiver, t))
    }
}

impl Minus<TsTzSet> for &'_ TsTzSet {
    type Output = Option<TsTzSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(minus_set_set(receiver, s2.inner()))
    }
}

impl Minus<TsTzSet> for &'_ TsTzSpan {
    type Output = Option<TsTzSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        meos!(minus_set_span(receiver, s.inner()))
    }
}

impl Minus<TsTzSet> for &'_ TsTzSpanSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        meos!(minus_set_spanset(receiver, ss.inner()))
    }
}

impl Minus<BigIntSpan> for i64 {
    type Output = Option<BigIntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        meos!(minus_span_bigint(receiver, i))
    }
}

impl Minus<BigIntSpan> for &'_ i64 {
    type Output = Option<BigIntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        meos!(minus_span_bigint(receiver, i))
    }
}

impl Minus<BigIntSpan> for &'_ BigIntSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        meos!(minus_span_set(receiver, set.inner()))
    }
}

impl Minus<BigIntSpan> for &'_ BigIntSpan {
    type Output = Option<BigIntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(minus_span_span(receiver, s2.inner()))
    }
}

impl Minus<BigIntSpan> for &'_ BigIntSpanSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(minus_span_spanset(receiver, ss.inner()))
    }
}

impl Minus<DateSpan> for NaiveDate {
    type Output = Option<DateSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        meos!(minus_span_date(receiver, d))
    }
}

impl Minus<DateSpan> for &'_ NaiveDate {
    type Output = Option<DateSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        meos!(minus_span_date(receiver, d))
    }
}

impl Minus<DateSpan> for &'_ DateSet {
    type Output = Option<DateSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        meos!(minus_span_set(receiver, set.inner()))
    }
}

impl Minus<DateSpan> for &'_ DateSpan {
    type Output = Option<DateSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(minus_span_span(receiver, s2.inner()))
    }
}

impl Minus<DateSpan> for &'_ DateSpanSet {
    type Output = Option<DateSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(minus_span_spanset(receiver, ss.inner()))
    }
}

impl Minus<FloatSpan> for f64 {
    type Output = Option<FloatSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        meos!(minus_span_float(receiver, d))
    }
}

impl Minus<FloatSpan> for &'_ f64 {
    type Output = Option<FloatSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        meos!(minus_span_float(receiver, d))
    }
}

impl Minus<FloatSpan> for &'_ FloatSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        meos!(minus_span_set(receiver, set.inner()))
    }
}

impl Minus<FloatSpan> for &'_ FloatSpan {
    type Output = Option<FloatSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(minus_span_span(receiver, s2.inner()))
    }
}

impl Minus<FloatSpan> for &'_ FloatSpanSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(minus_span_spanset(receiver, ss.inner()))
    }
}

impl Minus<IntSpan> for i32 {
    type Output = Option<IntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        meos!(minus_span_int(receiver, i))
    }
}

impl Minus<IntSpan> for &'_ i32 {
    type Output = Option<IntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        meos!(minus_span_int(receiver, i))
    }
}

impl Minus<IntSpan> for &'_ IntSet {
    type Output = Option<IntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        meos!(minus_span_set(receiver, set.inner()))
    }
}

impl Minus<IntSpan> for &'_ IntSpan {
    type Output = Option<IntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(minus_span_span(receiver, s2.inner()))
    }
}

impl Minus<IntSpan> for &'_ IntSpanSet {
    type Output = Option<IntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(minus_span_spanset(receiver, ss.inner()))
    }
}

impl Minus<TsTzSpan> for DateTime<Utc> {
    type Output = Option<TsTzSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = other;
        meos!(minus_span_timestamptz(receiver, t))
    }
}

impl Minus<TsTzSpan> for &'_ DateTime<Utc> {
    type Output = Option<TsTzSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = *other;
        meos!(minus_span_timestamptz(receiver, t))
    }
}

impl Minus<TsTzSpan> for &'_ TsTzSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        meos!(minus_span_set(receiver, set.inner()))
    }
}

impl Minus<TsTzSpan> for &'_ TsTzSpan {
    type Output = Option<TsTzSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(minus_span_span(receiver, s2.inner()))
    }
}

impl Minus<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(minus_span_spanset(receiver, ss.inner()))
    }
}

impl Minus<BigIntSpanSet> for i64 {
    type Output = Option<BigIntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        meos!(minus_spanset_bigint(receiver, i))
    }
}

impl Minus<BigIntSpanSet> for &'_ i64 {
    type Output = Option<BigIntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        meos!(minus_spanset_bigint(receiver, i))
    }
}

impl Minus<BigIntSpanSet> for &'_ BigIntSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        meos!(minus_spanset_set(receiver, set.inner()))
    }
}

impl Minus<BigIntSpanSet> for &'_ BigIntSpan {
    type Output = Option<BigIntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(minus_spanset_span(receiver, s.inner()))
    }
}

impl Minus<BigIntSpanSet> for &'_ BigIntSpanSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(minus_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Minus<DateSpanSet> for NaiveDate {
    type Output = Option<DateSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        meos!(minus_spanset_date(receiver, d))
    }
}

impl Minus<DateSpanSet> for &'_ NaiveDate {
    type Output = Option<DateSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        meos!(minus_spanset_date(receiver, d))
    }
}

impl Minus<DateSpanSet> for &'_ DateSet {
    type Output = Option<DateSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        meos!(minus_spanset_set(receiver, set.inner()))
    }
}

impl Minus<DateSpanSet> for &'_ DateSpan {
    type Output = Option<DateSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(minus_spanset_span(receiver, s.inner()))
    }
}

impl Minus<DateSpanSet> for &'_ DateSpanSet {
    type Output = Option<DateSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(minus_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Minus<FloatSpanSet> for f64 {
    type Output = Option<FloatSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        meos!(minus_spanset_float(receiver, d))
    }
}

impl Minus<FloatSpanSet> for &'_ f64 {
    type Output = Option<FloatSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        meos!(minus_spanset_float(receiver, d))
    }
}

impl Minus<FloatSpanSet> for &'_ FloatSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        meos!(minus_spanset_set(receiver, set.inner()))
    }
}

impl Minus<FloatSpanSet> for &'_ FloatSpan {
    type Output = Option<FloatSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(minus_spanset_span(receiver, s.inner()))
    }
}

impl Minus<FloatSpanSet> for &'_ FloatSpanSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(minus_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Minus<IntSpanSet> for i32 {
    type Output = Option<IntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        meos!(minus_spanset_int(receiver, i))
    }
}

impl Minus<IntSpanSet> for &'_ i32 {
    type Output = Option<IntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        meos!(minus_spanset_int(receiver, i))
    }
}

impl Minus<IntSpanSet> for &'_ IntSet {
    type Output = Option<IntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        meos!(minus_spanset_set(receiver, set.inner()))
    }
}

impl Minus<IntSpanSet> for &'_ IntSpan {
    type Output = Option<IntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(minus_spanset_span(receiver, s.inner()))
    }
}

impl Minus<IntSpanSet> for &'_ IntSpanSet {
    type Output = Option<IntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(minus_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Minus<TsTzSpanSet> for DateTime<Utc> {
    type Output = Option<TsTzSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = other;
        meos!(minus_spanset_timestamptz(receiver, t))
    }
}

impl Minus<TsTzSpanSet> for &'_ DateTime<Utc> {
    type Output = Option<TsTzSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = *other;
        meos!(minus_spanset_timestamptz(receiver, t))
    }
}

impl Minus<TsTzSpanSet> for &'_ TsTzSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        meos!(minus_spanset_set(receiver, set.inner()))
    }
}

impl Minus<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = Option<TsTzSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(minus_spanset_span(receiver, s.inner()))
    }
}

impl Minus<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(minus_spanset_spanset(receiver, ss2.inner()))
    }
}

/// The operand types `nad` takes, each with its own answer.
pub trait Nad<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `nad` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn nad_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl Nad<TInt> for i32 {
    type Output = i32;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(nad_tint_int(receiver, i))
    }
}

impl Nad<TInt> for &'_ i32 {
    type Output = i32;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(nad_tint_int(receiver, i))
    }
}

impl Nad<TInt> for &'_ IntSpan {
    type Output = i32;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(nad_tint_intspan(receiver, s.inner()))
    }
}

impl Nad<TInt> for &'_ TBox {
    type Output = Option<i32>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(nad_tint_tbox(receiver, bbox.inner())[no_answer])
    }
}

impl Nad<TInt> for &'_ TInt {
    type Output = Option<i32>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nad_tint_tint(receiver, temp2.inner())[no_answer])
    }
}

impl Nad<TInt> for &'_ TIntInstant {
    type Output = Option<i32>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nad_tint_tint(receiver, temp2.inner())[no_answer])
    }
}

impl Nad<TInt> for &'_ TIntSequence {
    type Output = Option<i32>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nad_tint_tint(receiver, temp2.inner())[no_answer])
    }
}

impl Nad<TInt> for &'_ TIntSequenceSet {
    type Output = Option<i32>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nad_tint_tint(receiver, temp2.inner())[no_answer])
    }
}

impl Nad<TFloat> for f64 {
    type Output = f64;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(nad_tfloat_float(receiver, d))
    }
}

impl Nad<TFloat> for &'_ f64 {
    type Output = f64;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(nad_tfloat_float(receiver, d))
    }
}

impl Nad<TFloat> for &'_ FloatSpan {
    type Output = f64;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(nad_tfloat_floatspan(receiver, s.inner()))
    }
}

impl Nad<TFloat> for &'_ TFloat {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nad_tfloat_tfloat(receiver, temp2.inner())[no_answer])
    }
}

impl Nad<TFloat> for &'_ TFloatInstant {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nad_tfloat_tfloat(receiver, temp2.inner())[no_answer])
    }
}

impl Nad<TFloat> for &'_ TFloatSequence {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nad_tfloat_tfloat(receiver, temp2.inner())[no_answer])
    }
}

impl Nad<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nad_tfloat_tfloat(receiver, temp2.inner())[no_answer])
    }
}

impl Nad<TFloat> for &'_ TBox {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(nad_tfloat_tbox(receiver, bbox.inner())[no_answer])
    }
}

#[cfg(feature = "geos")]
impl Nad<TGeomPoint> for &'_ geos::Geometry {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(nad_tgeo_geo(receiver, crate::call::Geometry(gs), true)[no_answer])
    }
}

#[cfg(feature = "geos")]
impl Nad<TGeomPoint> for &'_ STBox {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(nad_tgeo_stbox(receiver, bbox.inner(), true)[no_answer])
    }
}

#[cfg(feature = "geos")]
impl Nad<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nad_tgeo_tgeo(receiver, temp2.inner(), true)[no_answer])
    }
}

#[cfg(feature = "geos")]
impl Nad<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nad_tgeo_tgeo(receiver, temp2.inner(), true)[no_answer])
    }
}

#[cfg(feature = "geos")]
impl Nad<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nad_tgeo_tgeo(receiver, temp2.inner(), true)[no_answer])
    }
}

#[cfg(feature = "geos")]
impl Nad<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nad_tgeo_tgeo(receiver, temp2.inner(), true)[no_answer])
    }
}

#[cfg(feature = "geos")]
impl Nad<TGeogPoint> for &'_ geos::Geometry {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(nad_tgeo_geo(receiver, crate::call::Geography(gs), true)[no_answer])
    }
}

#[cfg(feature = "geos")]
impl Nad<TGeogPoint> for &'_ STBox {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(nad_tgeo_stbox(receiver, bbox.inner(), true)[no_answer])
    }
}

#[cfg(feature = "geos")]
impl Nad<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nad_tgeo_tgeo(receiver, temp2.inner(), true)[no_answer])
    }
}

#[cfg(feature = "geos")]
impl Nad<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nad_tgeo_tgeo(receiver, temp2.inner(), true)[no_answer])
    }
}

#[cfg(feature = "geos")]
impl Nad<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nad_tgeo_tgeo(receiver, temp2.inner(), true)[no_answer])
    }
}

#[cfg(feature = "geos")]
impl Nad<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nad_tgeo_tgeo(receiver, temp2.inner(), true)[no_answer])
    }
}

#[cfg(feature = "geos")]
impl Nad<TGeometry> for &'_ geos::Geometry {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(nad_tgeo_geo(receiver, crate::call::Geometry(gs), true)[no_answer])
    }
}

#[cfg(feature = "geos")]
impl Nad<TGeometry> for &'_ STBox {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(nad_tgeo_stbox(receiver, bbox.inner(), true)[no_answer])
    }
}

#[cfg(feature = "geos")]
impl Nad<TGeometry> for &'_ TGeometry {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nad_tgeo_tgeo(receiver, temp2.inner(), true)[no_answer])
    }
}

#[cfg(feature = "geos")]
impl Nad<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nad_tgeo_tgeo(receiver, temp2.inner(), true)[no_answer])
    }
}

#[cfg(feature = "geos")]
impl Nad<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nad_tgeo_tgeo(receiver, temp2.inner(), true)[no_answer])
    }
}

#[cfg(feature = "geos")]
impl Nad<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nad_tgeo_tgeo(receiver, temp2.inner(), true)[no_answer])
    }
}

#[cfg(feature = "geos")]
impl Nad<TGeography> for &'_ geos::Geometry {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(nad_tgeo_geo(receiver, crate::call::Geography(gs), true)[no_answer])
    }
}

#[cfg(feature = "geos")]
impl Nad<TGeography> for &'_ STBox {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(nad_tgeo_stbox(receiver, bbox.inner(), true)[no_answer])
    }
}

#[cfg(feature = "geos")]
impl Nad<TGeography> for &'_ TGeography {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nad_tgeo_tgeo(receiver, temp2.inner(), true)[no_answer])
    }
}

#[cfg(feature = "geos")]
impl Nad<TGeography> for &'_ TGeographyInstant {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nad_tgeo_tgeo(receiver, temp2.inner(), true)[no_answer])
    }
}

#[cfg(feature = "geos")]
impl Nad<TGeography> for &'_ TGeographySequence {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nad_tgeo_tgeo(receiver, temp2.inner(), true)[no_answer])
    }
}

#[cfg(feature = "geos")]
impl Nad<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<f64>;
    unsafe fn nad_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nad_tgeo_tgeo(receiver, temp2.inner(), true)[no_answer])
    }
}

/// The operand types `nai` takes, each with its own answer.
pub trait Nai<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `nai` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn nai_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl Nai<TGeomPoint> for &'_ geos::Geometry {
    type Output = Option<TGeomPointInstant>;
    unsafe fn nai_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(nai_tgeo_geo(receiver, crate::call::Geometry(gs), true))
    }
}

#[cfg(feature = "geos")]
impl Nai<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<TGeomPointInstant>;
    unsafe fn nai_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nai_tgeo_tgeo(receiver, temp2.inner(), true))
    }
}

#[cfg(feature = "geos")]
impl Nai<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<TGeomPointInstant>;
    unsafe fn nai_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nai_tgeo_tgeo(receiver, temp2.inner(), true))
    }
}

#[cfg(feature = "geos")]
impl Nai<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<TGeomPointInstant>;
    unsafe fn nai_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nai_tgeo_tgeo(receiver, temp2.inner(), true))
    }
}

#[cfg(feature = "geos")]
impl Nai<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<TGeomPointInstant>;
    unsafe fn nai_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nai_tgeo_tgeo(receiver, temp2.inner(), true))
    }
}

#[cfg(feature = "geos")]
impl Nai<TGeogPoint> for &'_ geos::Geometry {
    type Output = Option<TGeogPointInstant>;
    unsafe fn nai_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(nai_tgeo_geo(receiver, crate::call::Geography(gs), true))
    }
}

#[cfg(feature = "geos")]
impl Nai<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<TGeogPointInstant>;
    unsafe fn nai_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nai_tgeo_tgeo(receiver, temp2.inner(), true))
    }
}

#[cfg(feature = "geos")]
impl Nai<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<TGeogPointInstant>;
    unsafe fn nai_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nai_tgeo_tgeo(receiver, temp2.inner(), true))
    }
}

#[cfg(feature = "geos")]
impl Nai<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<TGeogPointInstant>;
    unsafe fn nai_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nai_tgeo_tgeo(receiver, temp2.inner(), true))
    }
}

#[cfg(feature = "geos")]
impl Nai<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<TGeogPointInstant>;
    unsafe fn nai_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nai_tgeo_tgeo(receiver, temp2.inner(), true))
    }
}

#[cfg(feature = "geos")]
impl Nai<TGeometry> for &'_ geos::Geometry {
    type Output = Option<TGeometryInstant>;
    unsafe fn nai_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(nai_tgeo_geo(receiver, crate::call::Geometry(gs), true))
    }
}

#[cfg(feature = "geos")]
impl Nai<TGeometry> for &'_ TGeometry {
    type Output = Option<TGeometryInstant>;
    unsafe fn nai_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nai_tgeo_tgeo(receiver, temp2.inner(), true))
    }
}

#[cfg(feature = "geos")]
impl Nai<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<TGeometryInstant>;
    unsafe fn nai_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nai_tgeo_tgeo(receiver, temp2.inner(), true))
    }
}

#[cfg(feature = "geos")]
impl Nai<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<TGeometryInstant>;
    unsafe fn nai_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nai_tgeo_tgeo(receiver, temp2.inner(), true))
    }
}

#[cfg(feature = "geos")]
impl Nai<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<TGeometryInstant>;
    unsafe fn nai_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nai_tgeo_tgeo(receiver, temp2.inner(), true))
    }
}

#[cfg(feature = "geos")]
impl Nai<TGeography> for &'_ geos::Geometry {
    type Output = Option<TGeographyInstant>;
    unsafe fn nai_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(nai_tgeo_geo(receiver, crate::call::Geography(gs), true))
    }
}

#[cfg(feature = "geos")]
impl Nai<TGeography> for &'_ TGeography {
    type Output = Option<TGeographyInstant>;
    unsafe fn nai_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nai_tgeo_tgeo(receiver, temp2.inner(), true))
    }
}

#[cfg(feature = "geos")]
impl Nai<TGeography> for &'_ TGeographyInstant {
    type Output = Option<TGeographyInstant>;
    unsafe fn nai_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nai_tgeo_tgeo(receiver, temp2.inner(), true))
    }
}

#[cfg(feature = "geos")]
impl Nai<TGeography> for &'_ TGeographySequence {
    type Output = Option<TGeographyInstant>;
    unsafe fn nai_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nai_tgeo_tgeo(receiver, temp2.inner(), true))
    }
}

#[cfg(feature = "geos")]
impl Nai<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<TGeographyInstant>;
    unsafe fn nai_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(nai_tgeo_tgeo(receiver, temp2.inner(), true))
    }
}

/// The operand types `overabove` takes, each with its own answer.
pub trait Overabove<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `overabove` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn overabove_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl Overabove<TGeomPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn overabove_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overabove_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overabove<TGeomPoint> for &'_ TGeomPoint {
    type Output = bool;
    unsafe fn overabove_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overabove_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overabove<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = bool;
    unsafe fn overabove_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overabove_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overabove<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = bool;
    unsafe fn overabove_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overabove_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overabove<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = bool;
    unsafe fn overabove_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overabove_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overabove<TGeogPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn overabove_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overabove_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overabove<TGeogPoint> for &'_ TGeogPoint {
    type Output = bool;
    unsafe fn overabove_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overabove_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overabove<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = bool;
    unsafe fn overabove_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overabove_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overabove<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = bool;
    unsafe fn overabove_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overabove_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overabove<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = bool;
    unsafe fn overabove_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overabove_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overabove<TGeometry> for &'_ STBox {
    type Output = bool;
    unsafe fn overabove_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overabove_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overabove<TGeometry> for &'_ TGeometry {
    type Output = bool;
    unsafe fn overabove_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overabove_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overabove<TGeometry> for &'_ TGeometryInstant {
    type Output = bool;
    unsafe fn overabove_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overabove_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overabove<TGeometry> for &'_ TGeometrySequence {
    type Output = bool;
    unsafe fn overabove_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overabove_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overabove<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = bool;
    unsafe fn overabove_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overabove_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overabove<TGeography> for &'_ STBox {
    type Output = bool;
    unsafe fn overabove_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overabove_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overabove<TGeography> for &'_ TGeography {
    type Output = bool;
    unsafe fn overabove_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overabove_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overabove<TGeography> for &'_ TGeographyInstant {
    type Output = bool;
    unsafe fn overabove_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overabove_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overabove<TGeography> for &'_ TGeographySequence {
    type Output = bool;
    unsafe fn overabove_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overabove_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overabove<TGeography> for &'_ TGeographySequenceSet {
    type Output = bool;
    unsafe fn overabove_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overabove_tspatial_tspatial(receiver, temp2.inner()))
    }
}

/// The operand types `overafter` takes, each with its own answer.
pub trait Overafter<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `overafter` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn overafter_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl Overafter<DateSet> for NaiveDate {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        meos!(overafter_set_date(receiver, d))
    }
}

impl Overafter<DateSet> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        meos!(overafter_set_date(receiver, d))
    }
}

impl Overafter<DateSet> for &'_ DateSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overright_set_set(receiver, s2.inner()))
    }
}

impl Overafter<TsTzSet> for DateTime<Utc> {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = other;
        meos!(overafter_set_timestamptz(receiver, t))
    }
}

impl Overafter<TsTzSet> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = *other;
        meos!(overafter_set_timestamptz(receiver, t))
    }
}

impl Overafter<TsTzSet> for &'_ TsTzSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overright_set_set(receiver, s2.inner()))
    }
}

impl Overafter<DateSpan> for NaiveDate {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        meos!(overafter_span_date(receiver, d))
    }
}

impl Overafter<DateSpan> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        meos!(overafter_span_date(receiver, d))
    }
}

impl Overafter<DateSpan> for &'_ DateSpan {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overright_span_span(receiver, s2.inner()))
    }
}

impl Overafter<DateSpan> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(overright_span_spanset(receiver, ss.inner()))
    }
}

impl Overafter<TsTzSpan> for DateTime<Utc> {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = other;
        meos!(overafter_span_timestamptz(receiver, t))
    }
}

impl Overafter<TsTzSpan> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = *other;
        meos!(overafter_span_timestamptz(receiver, t))
    }
}

impl Overafter<TsTzSpan> for &'_ TBox {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overafter_tstzspan_tbox(receiver, bbox.inner()))
    }
}

impl Overafter<TsTzSpan> for &'_ STBox {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overafter_tstzspan_stbox(receiver, bbox.inner()))
    }
}

impl Overafter<TsTzSpan> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overright_span_span(receiver, s2.inner()))
    }
}

impl Overafter<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(overright_span_spanset(receiver, ss.inner()))
    }
}

impl Overafter<DateSpanSet> for NaiveDate {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        meos!(overafter_spanset_date(receiver, d))
    }
}

impl Overafter<DateSpanSet> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        meos!(overafter_spanset_date(receiver, d))
    }
}

impl Overafter<DateSpanSet> for &'_ DateSpan {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(overright_spanset_span(receiver, s.inner()))
    }
}

impl Overafter<DateSpanSet> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(overright_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Overafter<TsTzSpanSet> for DateTime<Utc> {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = other;
        meos!(overafter_spanset_timestamptz(receiver, t))
    }
}

impl Overafter<TsTzSpanSet> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = *other;
        meos!(overafter_spanset_timestamptz(receiver, t))
    }
}

impl Overafter<TsTzSpanSet> for &'_ TBox {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overafter_tstzspanset_tbox(receiver, bbox.inner()))
    }
}

impl Overafter<TsTzSpanSet> for &'_ STBox {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overafter_tstzspanset_stbox(receiver, bbox.inner()))
    }
}

impl Overafter<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(overright_spanset_span(receiver, s.inner()))
    }
}

impl Overafter<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(overright_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Overafter<STBox> for &'_ STBox {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let box2 = other;
        meos!(overafter_stbox_stbox(receiver, box2.inner()))
    }
}

impl Overafter<STBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let s = other;
        meos!(overafter_stbox_tstzspan(receiver, s.inner()))
    }
}

impl Overafter<STBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let ss = other;
        meos!(overafter_stbox_tstzspanset(receiver, ss.inner()))
    }
}

impl Overafter<TBox> for &'_ TBox {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let box2 = other;
        meos!(overafter_tbox_tbox(receiver, box2.inner()))
    }
}

impl Overafter<TBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let s = other;
        meos!(overafter_tbox_tstzspan(receiver, s.inner()))
    }
}

impl Overafter<TBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let ss = other;
        meos!(overafter_tbox_tstzspanset(receiver, ss.inner()))
    }
}

impl Overafter<TBool> for &'_ TBool {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Overafter<TBool> for &'_ TBoolInstant {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Overafter<TBool> for &'_ TBoolSequence {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Overafter<TBool> for &'_ TBoolSequenceSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Overafter<TBool> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(overafter_temporal_tstzspan(receiver, s.inner()))
    }
}

impl Overafter<TBool> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(overafter_temporal_tstzspanset(receiver, ss.inner()))
    }
}

impl Overafter<TText> for &'_ TText {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Overafter<TText> for &'_ TTextInstant {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Overafter<TText> for &'_ TTextSequence {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Overafter<TText> for &'_ TTextSequenceSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Overafter<TText> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(overafter_temporal_tstzspan(receiver, s.inner()))
    }
}

impl Overafter<TText> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(overafter_temporal_tstzspanset(receiver, ss.inner()))
    }
}

impl Overafter<TInt> for &'_ TBox {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overafter_tnumber_tbox(receiver, bbox.inner()))
    }
}

impl Overafter<TInt> for &'_ TInt {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overafter<TInt> for &'_ TIntInstant {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overafter<TInt> for &'_ TIntSequence {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overafter<TInt> for &'_ TIntSequenceSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overafter<TInt> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(overafter_temporal_tstzspan(receiver, s.inner()))
    }
}

impl Overafter<TInt> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(overafter_temporal_tstzspanset(receiver, ss.inner()))
    }
}

impl Overafter<TFloat> for &'_ TBox {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overafter_tnumber_tbox(receiver, bbox.inner()))
    }
}

impl Overafter<TFloat> for &'_ TFloat {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overafter<TFloat> for &'_ TFloatInstant {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overafter<TFloat> for &'_ TFloatSequence {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overafter<TFloat> for &'_ TFloatSequenceSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overafter<TFloat> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(overafter_temporal_tstzspan(receiver, s.inner()))
    }
}

impl Overafter<TFloat> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(overafter_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeomPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overafter_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeomPoint> for &'_ TGeomPoint {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeomPoint> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(overafter_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeomPoint> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(overafter_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeogPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overafter_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeogPoint> for &'_ TGeogPoint {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeogPoint> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(overafter_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeogPoint> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(overafter_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeometry> for &'_ STBox {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overafter_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeometry> for &'_ TGeometry {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeometry> for &'_ TGeometryInstant {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeometry> for &'_ TGeometrySequence {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeometry> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(overafter_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeometry> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(overafter_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeography> for &'_ STBox {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overafter_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeography> for &'_ TGeography {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeography> for &'_ TGeographyInstant {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeography> for &'_ TGeographySequence {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeography> for &'_ TGeographySequenceSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overafter_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeography> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(overafter_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overafter<TGeography> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(overafter_temporal_tstzspanset(receiver, ss.inner()))
    }
}

/// The operand types `overback` takes, each with its own answer.
pub trait Overback<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `overback` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn overback_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl Overback<TGeomPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn overback_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overback_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overback<TGeomPoint> for &'_ TGeomPoint {
    type Output = bool;
    unsafe fn overback_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overback_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overback<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = bool;
    unsafe fn overback_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overback_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overback<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = bool;
    unsafe fn overback_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overback_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overback<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = bool;
    unsafe fn overback_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overback_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overback<TGeometry> for &'_ STBox {
    type Output = bool;
    unsafe fn overback_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overback_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overback<TGeometry> for &'_ TGeometry {
    type Output = bool;
    unsafe fn overback_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overback_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overback<TGeometry> for &'_ TGeometryInstant {
    type Output = bool;
    unsafe fn overback_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overback_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overback<TGeometry> for &'_ TGeometrySequence {
    type Output = bool;
    unsafe fn overback_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overback_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overback<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = bool;
    unsafe fn overback_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overback_tspatial_tspatial(receiver, temp2.inner()))
    }
}

/// The operand types `overbefore` takes, each with its own answer.
pub trait Overbefore<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `overbefore` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn overbefore_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl Overbefore<DateSet> for NaiveDate {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        meos!(overbefore_set_date(receiver, d))
    }
}

impl Overbefore<DateSet> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        meos!(overbefore_set_date(receiver, d))
    }
}

impl Overbefore<DateSet> for &'_ DateSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overleft_set_set(receiver, s2.inner()))
    }
}

impl Overbefore<TsTzSet> for DateTime<Utc> {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = other;
        meos!(overbefore_set_timestamptz(receiver, t))
    }
}

impl Overbefore<TsTzSet> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = *other;
        meos!(overbefore_set_timestamptz(receiver, t))
    }
}

impl Overbefore<TsTzSet> for &'_ TsTzSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overleft_set_set(receiver, s2.inner()))
    }
}

impl Overbefore<DateSpan> for NaiveDate {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        meos!(overbefore_span_date(receiver, d))
    }
}

impl Overbefore<DateSpan> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        meos!(overbefore_span_date(receiver, d))
    }
}

impl Overbefore<DateSpan> for &'_ DateSpan {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overleft_span_span(receiver, s2.inner()))
    }
}

impl Overbefore<DateSpan> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(overleft_span_spanset(receiver, ss.inner()))
    }
}

impl Overbefore<TsTzSpan> for DateTime<Utc> {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = other;
        meos!(overbefore_span_timestamptz(receiver, t))
    }
}

impl Overbefore<TsTzSpan> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = *other;
        meos!(overbefore_span_timestamptz(receiver, t))
    }
}

impl Overbefore<TsTzSpan> for &'_ TBox {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overbefore_tstzspan_tbox(receiver, bbox.inner()))
    }
}

impl Overbefore<TsTzSpan> for &'_ STBox {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overbefore_tstzspan_stbox(receiver, bbox.inner()))
    }
}

impl Overbefore<TsTzSpan> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overleft_span_span(receiver, s2.inner()))
    }
}

impl Overbefore<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(overleft_span_spanset(receiver, ss.inner()))
    }
}

impl Overbefore<DateSpanSet> for NaiveDate {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        meos!(overbefore_spanset_date(receiver, d))
    }
}

impl Overbefore<DateSpanSet> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        meos!(overbefore_spanset_date(receiver, d))
    }
}

impl Overbefore<DateSpanSet> for &'_ DateSpan {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(overleft_spanset_span(receiver, s.inner()))
    }
}

impl Overbefore<DateSpanSet> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(overleft_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Overbefore<TsTzSpanSet> for DateTime<Utc> {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = other;
        meos!(overbefore_spanset_timestamptz(receiver, t))
    }
}

impl Overbefore<TsTzSpanSet> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = *other;
        meos!(overbefore_spanset_timestamptz(receiver, t))
    }
}

impl Overbefore<TsTzSpanSet> for &'_ TBox {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overbefore_tstzspanset_tbox(receiver, bbox.inner()))
    }
}

impl Overbefore<TsTzSpanSet> for &'_ STBox {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overbefore_tstzspanset_stbox(receiver, bbox.inner()))
    }
}

impl Overbefore<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(overleft_spanset_span(receiver, s.inner()))
    }
}

impl Overbefore<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(overleft_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Overbefore<STBox> for &'_ STBox {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let box2 = other;
        meos!(overbefore_stbox_stbox(receiver, box2.inner()))
    }
}

impl Overbefore<STBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let s = other;
        meos!(overbefore_stbox_tstzspan(receiver, s.inner()))
    }
}

impl Overbefore<STBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let ss = other;
        meos!(overbefore_stbox_tstzspanset(receiver, ss.inner()))
    }
}

impl Overbefore<TBox> for &'_ TBox {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let box2 = other;
        meos!(overbefore_tbox_tbox(receiver, box2.inner()))
    }
}

impl Overbefore<TBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let s = other;
        meos!(overbefore_tbox_tstzspan(receiver, s.inner()))
    }
}

impl Overbefore<TBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let ss = other;
        meos!(overbefore_tbox_tstzspanset(receiver, ss.inner()))
    }
}

impl Overbefore<TBool> for &'_ TBool {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Overbefore<TBool> for &'_ TBoolInstant {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Overbefore<TBool> for &'_ TBoolSequence {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Overbefore<TBool> for &'_ TBoolSequenceSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Overbefore<TBool> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(overbefore_temporal_tstzspan(receiver, s.inner()))
    }
}

impl Overbefore<TBool> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(overbefore_temporal_tstzspanset(receiver, ss.inner()))
    }
}

impl Overbefore<TText> for &'_ TText {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Overbefore<TText> for &'_ TTextInstant {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Overbefore<TText> for &'_ TTextSequence {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Overbefore<TText> for &'_ TTextSequenceSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Overbefore<TText> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(overbefore_temporal_tstzspan(receiver, s.inner()))
    }
}

impl Overbefore<TText> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(overbefore_temporal_tstzspanset(receiver, ss.inner()))
    }
}

impl Overbefore<TInt> for &'_ TBox {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overbefore_tnumber_tbox(receiver, bbox.inner()))
    }
}

impl Overbefore<TInt> for &'_ TInt {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overbefore<TInt> for &'_ TIntInstant {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overbefore<TInt> for &'_ TIntSequence {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overbefore<TInt> for &'_ TIntSequenceSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overbefore<TInt> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(overbefore_temporal_tstzspan(receiver, s.inner()))
    }
}

impl Overbefore<TInt> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(overbefore_temporal_tstzspanset(receiver, ss.inner()))
    }
}

impl Overbefore<TFloat> for &'_ TBox {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overbefore_tnumber_tbox(receiver, bbox.inner()))
    }
}

impl Overbefore<TFloat> for &'_ TFloat {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overbefore<TFloat> for &'_ TFloatInstant {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overbefore<TFloat> for &'_ TFloatSequence {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overbefore<TFloat> for &'_ TFloatSequenceSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overbefore<TFloat> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(overbefore_temporal_tstzspan(receiver, s.inner()))
    }
}

impl Overbefore<TFloat> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(overbefore_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeomPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overbefore_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeomPoint> for &'_ TGeomPoint {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeomPoint> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(overbefore_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeomPoint> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(overbefore_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeogPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overbefore_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeogPoint> for &'_ TGeogPoint {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeogPoint> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(overbefore_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeogPoint> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(overbefore_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeometry> for &'_ STBox {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overbefore_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeometry> for &'_ TGeometry {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeometry> for &'_ TGeometryInstant {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeometry> for &'_ TGeometrySequence {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeometry> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(overbefore_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeometry> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(overbefore_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeography> for &'_ STBox {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overbefore_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeography> for &'_ TGeography {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeography> for &'_ TGeographyInstant {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeography> for &'_ TGeographySequence {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeography> for &'_ TGeographySequenceSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbefore_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeography> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(overbefore_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbefore<TGeography> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(overbefore_temporal_tstzspanset(receiver, ss.inner()))
    }
}

/// The operand types `overbelow` takes, each with its own answer.
pub trait Overbelow<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `overbelow` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn overbelow_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl Overbelow<TGeomPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn overbelow_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overbelow_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbelow<TGeomPoint> for &'_ TGeomPoint {
    type Output = bool;
    unsafe fn overbelow_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbelow_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbelow<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = bool;
    unsafe fn overbelow_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbelow_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbelow<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = bool;
    unsafe fn overbelow_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbelow_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbelow<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = bool;
    unsafe fn overbelow_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbelow_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbelow<TGeogPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn overbelow_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overbelow_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbelow<TGeogPoint> for &'_ TGeogPoint {
    type Output = bool;
    unsafe fn overbelow_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbelow_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbelow<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = bool;
    unsafe fn overbelow_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbelow_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbelow<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = bool;
    unsafe fn overbelow_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbelow_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbelow<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = bool;
    unsafe fn overbelow_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbelow_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbelow<TGeometry> for &'_ STBox {
    type Output = bool;
    unsafe fn overbelow_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overbelow_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbelow<TGeometry> for &'_ TGeometry {
    type Output = bool;
    unsafe fn overbelow_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbelow_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbelow<TGeometry> for &'_ TGeometryInstant {
    type Output = bool;
    unsafe fn overbelow_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbelow_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbelow<TGeometry> for &'_ TGeometrySequence {
    type Output = bool;
    unsafe fn overbelow_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbelow_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbelow<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = bool;
    unsafe fn overbelow_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbelow_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbelow<TGeography> for &'_ STBox {
    type Output = bool;
    unsafe fn overbelow_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overbelow_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbelow<TGeography> for &'_ TGeography {
    type Output = bool;
    unsafe fn overbelow_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbelow_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbelow<TGeography> for &'_ TGeographyInstant {
    type Output = bool;
    unsafe fn overbelow_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbelow_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbelow<TGeography> for &'_ TGeographySequence {
    type Output = bool;
    unsafe fn overbelow_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbelow_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overbelow<TGeography> for &'_ TGeographySequenceSet {
    type Output = bool;
    unsafe fn overbelow_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overbelow_tspatial_tspatial(receiver, temp2.inner()))
    }
}

/// The operand types `overfront` takes, each with its own answer.
pub trait Overfront<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `overfront` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn overfront_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl Overfront<TGeomPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn overfront_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overfront_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overfront<TGeomPoint> for &'_ TGeomPoint {
    type Output = bool;
    unsafe fn overfront_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overfront_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overfront<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = bool;
    unsafe fn overfront_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overfront_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overfront<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = bool;
    unsafe fn overfront_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overfront_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overfront<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = bool;
    unsafe fn overfront_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overfront_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overfront<TGeometry> for &'_ STBox {
    type Output = bool;
    unsafe fn overfront_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overfront_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overfront<TGeometry> for &'_ TGeometry {
    type Output = bool;
    unsafe fn overfront_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overfront_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overfront<TGeometry> for &'_ TGeometryInstant {
    type Output = bool;
    unsafe fn overfront_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overfront_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overfront<TGeometry> for &'_ TGeometrySequence {
    type Output = bool;
    unsafe fn overfront_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overfront_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overfront<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = bool;
    unsafe fn overfront_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overfront_tspatial_tspatial(receiver, temp2.inner()))
    }
}

/// The operand types `overlaps` takes, each with its own answer.
pub trait Overlaps<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `overlaps` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn overlaps_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl Overlaps<BigIntSpan> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overlaps_span_span(receiver, s2.inner()))
    }
}

impl Overlaps<BigIntSpan> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(overlaps_span_spanset(receiver, ss.inner()))
    }
}

impl Overlaps<DateSpan> for &'_ DateSpan {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overlaps_span_span(receiver, s2.inner()))
    }
}

impl Overlaps<DateSpan> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(overlaps_span_spanset(receiver, ss.inner()))
    }
}

impl Overlaps<FloatSpan> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overlaps_span_span(receiver, s2.inner()))
    }
}

impl Overlaps<FloatSpan> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(overlaps_span_spanset(receiver, ss.inner()))
    }
}

impl Overlaps<IntSpan> for &'_ IntSpan {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overlaps_span_span(receiver, s2.inner()))
    }
}

impl Overlaps<IntSpan> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(overlaps_span_spanset(receiver, ss.inner()))
    }
}

impl Overlaps<TsTzSpan> for &'_ TBox {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overlaps_tstzspan_tbox(receiver, bbox.inner()))
    }
}

impl Overlaps<TsTzSpan> for &'_ STBox {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overlaps_tstzspan_stbox(receiver, bbox.inner()))
    }
}

impl Overlaps<TsTzSpan> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overlaps_span_span(receiver, s2.inner()))
    }
}

impl Overlaps<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(overlaps_span_spanset(receiver, ss.inner()))
    }
}

impl Overlaps<BigIntSpanSet> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(overlaps_spanset_span(receiver, s.inner()))
    }
}

impl Overlaps<BigIntSpanSet> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(overlaps_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Overlaps<DateSpanSet> for &'_ DateSpan {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(overlaps_spanset_span(receiver, s.inner()))
    }
}

impl Overlaps<DateSpanSet> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(overlaps_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Overlaps<FloatSpanSet> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(overlaps_spanset_span(receiver, s.inner()))
    }
}

impl Overlaps<FloatSpanSet> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(overlaps_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Overlaps<IntSpanSet> for &'_ IntSpan {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(overlaps_spanset_span(receiver, s.inner()))
    }
}

impl Overlaps<IntSpanSet> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(overlaps_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Overlaps<TsTzSpanSet> for &'_ TBox {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overlaps_tstzspanset_tbox(receiver, bbox.inner()))
    }
}

impl Overlaps<TsTzSpanSet> for &'_ STBox {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overlaps_tstzspanset_stbox(receiver, bbox.inner()))
    }
}

impl Overlaps<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(overlaps_spanset_span(receiver, s.inner()))
    }
}

impl Overlaps<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(overlaps_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Overlaps<STBox> for &'_ STBox {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let box2 = other;
        meos!(overlaps_stbox_stbox(receiver, box2.inner()))
    }
}

impl Overlaps<STBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let s = other;
        meos!(overlaps_stbox_tstzspan(receiver, s.inner()))
    }
}

impl Overlaps<STBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let ss = other;
        meos!(overlaps_stbox_tstzspanset(receiver, ss.inner()))
    }
}

impl Overlaps<TBox> for &'_ TBox {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let box2 = other;
        meos!(overlaps_tbox_tbox(receiver, box2.inner()))
    }
}

impl Overlaps<TBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let s = other;
        meos!(overlaps_tbox_tstzspan(receiver, s.inner()))
    }
}

impl Overlaps<TBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let ss = other;
        meos!(overlaps_tbox_tstzspanset(receiver, ss.inner()))
    }
}

/// The operand types `overleft` takes, each with its own answer.
pub trait Overleft<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `overleft` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn overleft_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl Overleft<BigIntSet> for i64 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        meos!(overleft_set_bigint(receiver, i))
    }
}

impl Overleft<BigIntSet> for &'_ i64 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        meos!(overleft_set_bigint(receiver, i))
    }
}

impl Overleft<BigIntSet> for &'_ BigIntSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overleft_set_set(receiver, s2.inner()))
    }
}

impl Overleft<FloatSet> for f64 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        meos!(overleft_set_float(receiver, d))
    }
}

impl Overleft<FloatSet> for &'_ f64 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        meos!(overleft_set_float(receiver, d))
    }
}

impl Overleft<FloatSet> for &'_ FloatSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overleft_set_set(receiver, s2.inner()))
    }
}

impl Overleft<IntSet> for i32 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        meos!(overleft_set_int(receiver, i))
    }
}

impl Overleft<IntSet> for &'_ i32 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        meos!(overleft_set_int(receiver, i))
    }
}

impl Overleft<IntSet> for &'_ IntSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overleft_set_set(receiver, s2.inner()))
    }
}

impl Overleft<TextSet> for &'_ str {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let txt = other;
        meos!(overleft_set_text(receiver, txt))
    }
}

impl Overleft<TextSet> for &'_ TextSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overleft_set_set(receiver, s2.inner()))
    }
}

impl Overleft<BigIntSpan> for i64 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        meos!(overleft_span_bigint(receiver, i))
    }
}

impl Overleft<BigIntSpan> for &'_ i64 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        meos!(overleft_span_bigint(receiver, i))
    }
}

impl Overleft<BigIntSpan> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overleft_span_span(receiver, s2.inner()))
    }
}

impl Overleft<BigIntSpan> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(overleft_span_spanset(receiver, ss.inner()))
    }
}

impl Overleft<DateSpan> for &'_ DateSpan {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overleft_span_span(receiver, s2.inner()))
    }
}

impl Overleft<DateSpan> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(overleft_span_spanset(receiver, ss.inner()))
    }
}

impl Overleft<FloatSpan> for f64 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        meos!(overleft_span_float(receiver, d))
    }
}

impl Overleft<FloatSpan> for &'_ f64 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        meos!(overleft_span_float(receiver, d))
    }
}

impl Overleft<FloatSpan> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overleft_span_span(receiver, s2.inner()))
    }
}

impl Overleft<FloatSpan> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(overleft_span_spanset(receiver, ss.inner()))
    }
}

impl Overleft<IntSpan> for i32 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        meos!(overleft_span_int(receiver, i))
    }
}

impl Overleft<IntSpan> for &'_ i32 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        meos!(overleft_span_int(receiver, i))
    }
}

impl Overleft<IntSpan> for &'_ IntSpan {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overleft_span_span(receiver, s2.inner()))
    }
}

impl Overleft<IntSpan> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(overleft_span_spanset(receiver, ss.inner()))
    }
}

impl Overleft<TsTzSpan> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overleft_span_span(receiver, s2.inner()))
    }
}

impl Overleft<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(overleft_span_spanset(receiver, ss.inner()))
    }
}

impl Overleft<BigIntSpanSet> for i64 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        meos!(overleft_spanset_bigint(receiver, i))
    }
}

impl Overleft<BigIntSpanSet> for &'_ i64 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        meos!(overleft_spanset_bigint(receiver, i))
    }
}

impl Overleft<BigIntSpanSet> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(overleft_spanset_span(receiver, s.inner()))
    }
}

impl Overleft<BigIntSpanSet> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(overleft_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Overleft<DateSpanSet> for &'_ DateSpan {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(overleft_spanset_span(receiver, s.inner()))
    }
}

impl Overleft<DateSpanSet> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(overleft_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Overleft<FloatSpanSet> for f64 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        meos!(overleft_spanset_float(receiver, d))
    }
}

impl Overleft<FloatSpanSet> for &'_ f64 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        meos!(overleft_spanset_float(receiver, d))
    }
}

impl Overleft<FloatSpanSet> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(overleft_spanset_span(receiver, s.inner()))
    }
}

impl Overleft<FloatSpanSet> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(overleft_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Overleft<IntSpanSet> for i32 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        meos!(overleft_spanset_int(receiver, i))
    }
}

impl Overleft<IntSpanSet> for &'_ i32 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        meos!(overleft_spanset_int(receiver, i))
    }
}

impl Overleft<IntSpanSet> for &'_ IntSpan {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(overleft_spanset_span(receiver, s.inner()))
    }
}

impl Overleft<IntSpanSet> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(overleft_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Overleft<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(overleft_spanset_span(receiver, s.inner()))
    }
}

impl Overleft<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(overleft_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Overleft<TInt> for &'_ IntSpan {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(overleft_tnumber_numspan(receiver, s.inner()))
    }
}

impl Overleft<TInt> for &'_ TBox {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overleft_tnumber_tbox(receiver, bbox.inner()))
    }
}

impl Overleft<TInt> for &'_ TInt {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overleft_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overleft<TInt> for &'_ TIntInstant {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overleft_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overleft<TInt> for &'_ TIntSequence {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overleft_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overleft<TInt> for &'_ TIntSequenceSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overleft_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overleft<TFloat> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(overleft_tnumber_numspan(receiver, s.inner()))
    }
}

impl Overleft<TFloat> for &'_ TBox {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overleft_tnumber_tbox(receiver, bbox.inner()))
    }
}

impl Overleft<TFloat> for &'_ TFloat {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overleft_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overleft<TFloat> for &'_ TFloatInstant {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overleft_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overleft<TFloat> for &'_ TFloatSequence {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overleft_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overleft<TFloat> for &'_ TFloatSequenceSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overleft_tnumber_tnumber(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overleft<TGeomPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overleft_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overleft<TGeomPoint> for &'_ TGeomPoint {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overleft_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overleft<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overleft_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overleft<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overleft_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overleft<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overleft_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overleft<TGeometry> for &'_ STBox {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overleft_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overleft<TGeometry> for &'_ TGeometry {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overleft_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overleft<TGeometry> for &'_ TGeometryInstant {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overleft_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overleft<TGeometry> for &'_ TGeometrySequence {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overleft_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overleft<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overleft_tspatial_tspatial(receiver, temp2.inner()))
    }
}

/// The operand types `overright` takes, each with its own answer.
pub trait Overright<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `overright` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn overright_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl Overright<BigIntSet> for i64 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        meos!(overright_set_bigint(receiver, i))
    }
}

impl Overright<BigIntSet> for &'_ i64 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        meos!(overright_set_bigint(receiver, i))
    }
}

impl Overright<BigIntSet> for &'_ BigIntSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overright_set_set(receiver, s2.inner()))
    }
}

impl Overright<FloatSet> for f64 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        meos!(overright_set_float(receiver, d))
    }
}

impl Overright<FloatSet> for &'_ f64 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        meos!(overright_set_float(receiver, d))
    }
}

impl Overright<FloatSet> for &'_ FloatSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overright_set_set(receiver, s2.inner()))
    }
}

impl Overright<IntSet> for i32 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        meos!(overright_set_int(receiver, i))
    }
}

impl Overright<IntSet> for &'_ i32 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        meos!(overright_set_int(receiver, i))
    }
}

impl Overright<IntSet> for &'_ IntSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overright_set_set(receiver, s2.inner()))
    }
}

impl Overright<TextSet> for &'_ str {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let txt = other;
        meos!(overright_set_text(receiver, txt))
    }
}

impl Overright<TextSet> for &'_ TextSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overright_set_set(receiver, s2.inner()))
    }
}

impl Overright<BigIntSpan> for i64 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        meos!(overright_span_bigint(receiver, i))
    }
}

impl Overright<BigIntSpan> for &'_ i64 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        meos!(overright_span_bigint(receiver, i))
    }
}

impl Overright<BigIntSpan> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overright_span_span(receiver, s2.inner()))
    }
}

impl Overright<BigIntSpan> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(overright_span_spanset(receiver, ss.inner()))
    }
}

impl Overright<DateSpan> for &'_ DateSpan {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overright_span_span(receiver, s2.inner()))
    }
}

impl Overright<DateSpan> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(overright_span_spanset(receiver, ss.inner()))
    }
}

impl Overright<FloatSpan> for f64 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        meos!(overright_span_float(receiver, d))
    }
}

impl Overright<FloatSpan> for &'_ f64 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        meos!(overright_span_float(receiver, d))
    }
}

impl Overright<FloatSpan> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overright_span_span(receiver, s2.inner()))
    }
}

impl Overright<FloatSpan> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(overright_span_spanset(receiver, ss.inner()))
    }
}

impl Overright<IntSpan> for i32 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        meos!(overright_span_int(receiver, i))
    }
}

impl Overright<IntSpan> for &'_ i32 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        meos!(overright_span_int(receiver, i))
    }
}

impl Overright<IntSpan> for &'_ IntSpan {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overright_span_span(receiver, s2.inner()))
    }
}

impl Overright<IntSpan> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(overright_span_spanset(receiver, ss.inner()))
    }
}

impl Overright<TsTzSpan> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(overright_span_span(receiver, s2.inner()))
    }
}

impl Overright<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(overright_span_spanset(receiver, ss.inner()))
    }
}

impl Overright<BigIntSpanSet> for i64 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        meos!(overright_spanset_bigint(receiver, i))
    }
}

impl Overright<BigIntSpanSet> for &'_ i64 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        meos!(overright_spanset_bigint(receiver, i))
    }
}

impl Overright<BigIntSpanSet> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(overright_spanset_span(receiver, s.inner()))
    }
}

impl Overright<BigIntSpanSet> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(overright_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Overright<DateSpanSet> for &'_ DateSpan {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(overright_spanset_span(receiver, s.inner()))
    }
}

impl Overright<DateSpanSet> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(overright_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Overright<FloatSpanSet> for f64 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        meos!(overright_spanset_float(receiver, d))
    }
}

impl Overright<FloatSpanSet> for &'_ f64 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        meos!(overright_spanset_float(receiver, d))
    }
}

impl Overright<FloatSpanSet> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(overright_spanset_span(receiver, s.inner()))
    }
}

impl Overright<FloatSpanSet> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(overright_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Overright<IntSpanSet> for i32 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        meos!(overright_spanset_int(receiver, i))
    }
}

impl Overright<IntSpanSet> for &'_ i32 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        meos!(overright_spanset_int(receiver, i))
    }
}

impl Overright<IntSpanSet> for &'_ IntSpan {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(overright_spanset_span(receiver, s.inner()))
    }
}

impl Overright<IntSpanSet> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(overright_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Overright<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(overright_spanset_span(receiver, s.inner()))
    }
}

impl Overright<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(overright_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Overright<TInt> for &'_ IntSpan {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(overright_tnumber_numspan(receiver, s.inner()))
    }
}

impl Overright<TInt> for &'_ TBox {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overright_tnumber_tbox(receiver, bbox.inner()))
    }
}

impl Overright<TInt> for &'_ TInt {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overright_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overright<TInt> for &'_ TIntInstant {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overright_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overright<TInt> for &'_ TIntSequence {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overright_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overright<TInt> for &'_ TIntSequenceSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overright_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overright<TFloat> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(overright_tnumber_numspan(receiver, s.inner()))
    }
}

impl Overright<TFloat> for &'_ TBox {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overright_tnumber_tbox(receiver, bbox.inner()))
    }
}

impl Overright<TFloat> for &'_ TFloat {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overright_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overright<TFloat> for &'_ TFloatInstant {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overright_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overright<TFloat> for &'_ TFloatSequence {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overright_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Overright<TFloat> for &'_ TFloatSequenceSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overright_tnumber_tnumber(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overright<TGeomPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overright_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overright<TGeomPoint> for &'_ TGeomPoint {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overright_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overright<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overright_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overright<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overright_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overright<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overright_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overright<TGeometry> for &'_ STBox {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(overright_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overright<TGeometry> for &'_ TGeometry {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overright_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overright<TGeometry> for &'_ TGeometryInstant {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overright_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overright<TGeometry> for &'_ TGeometrySequence {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overright_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Overright<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(overright_tspatial_tspatial(receiver, temp2.inner()))
    }
}

/// The operand types `right` takes, each with its own answer.
pub trait Right<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `right` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn right_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl Right<BigIntSet> for i64 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        meos!(right_set_bigint(receiver, i))
    }
}

impl Right<BigIntSet> for &'_ i64 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        meos!(right_set_bigint(receiver, i))
    }
}

impl Right<BigIntSet> for &'_ BigIntSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(right_set_set(receiver, s2.inner()))
    }
}

impl Right<FloatSet> for f64 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        meos!(right_set_float(receiver, d))
    }
}

impl Right<FloatSet> for &'_ f64 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        meos!(right_set_float(receiver, d))
    }
}

impl Right<FloatSet> for &'_ FloatSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(right_set_set(receiver, s2.inner()))
    }
}

impl Right<IntSet> for i32 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        meos!(right_set_int(receiver, i))
    }
}

impl Right<IntSet> for &'_ i32 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        meos!(right_set_int(receiver, i))
    }
}

impl Right<IntSet> for &'_ IntSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(right_set_set(receiver, s2.inner()))
    }
}

impl Right<TextSet> for &'_ str {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let txt = other;
        meos!(right_set_text(receiver, txt))
    }
}

impl Right<TextSet> for &'_ TextSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(right_set_set(receiver, s2.inner()))
    }
}

impl Right<BigIntSpan> for i64 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        meos!(right_span_bigint(receiver, i))
    }
}

impl Right<BigIntSpan> for &'_ i64 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        meos!(right_span_bigint(receiver, i))
    }
}

impl Right<BigIntSpan> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(right_span_span(receiver, s2.inner()))
    }
}

impl Right<BigIntSpan> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(right_span_spanset(receiver, ss.inner()))
    }
}

impl Right<DateSpan> for &'_ DateSpan {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(right_span_span(receiver, s2.inner()))
    }
}

impl Right<DateSpan> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(right_span_spanset(receiver, ss.inner()))
    }
}

impl Right<FloatSpan> for f64 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        meos!(right_span_float(receiver, d))
    }
}

impl Right<FloatSpan> for &'_ f64 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        meos!(right_span_float(receiver, d))
    }
}

impl Right<FloatSpan> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(right_span_span(receiver, s2.inner()))
    }
}

impl Right<FloatSpan> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(right_span_spanset(receiver, ss.inner()))
    }
}

impl Right<IntSpan> for i32 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        meos!(right_span_int(receiver, i))
    }
}

impl Right<IntSpan> for &'_ i32 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        meos!(right_span_int(receiver, i))
    }
}

impl Right<IntSpan> for &'_ IntSpan {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(right_span_span(receiver, s2.inner()))
    }
}

impl Right<IntSpan> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(right_span_spanset(receiver, ss.inner()))
    }
}

impl Right<TsTzSpan> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(right_span_span(receiver, s2.inner()))
    }
}

impl Right<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(right_span_spanset(receiver, ss.inner()))
    }
}

impl Right<BigIntSpanSet> for i64 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        meos!(right_spanset_bigint(receiver, i))
    }
}

impl Right<BigIntSpanSet> for &'_ i64 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        meos!(right_spanset_bigint(receiver, i))
    }
}

impl Right<BigIntSpanSet> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(right_spanset_span(receiver, s.inner()))
    }
}

impl Right<BigIntSpanSet> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(right_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Right<DateSpanSet> for &'_ DateSpan {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(right_spanset_span(receiver, s.inner()))
    }
}

impl Right<DateSpanSet> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(right_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Right<FloatSpanSet> for f64 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        meos!(right_spanset_float(receiver, d))
    }
}

impl Right<FloatSpanSet> for &'_ f64 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        meos!(right_spanset_float(receiver, d))
    }
}

impl Right<FloatSpanSet> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(right_spanset_span(receiver, s.inner()))
    }
}

impl Right<FloatSpanSet> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(right_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Right<IntSpanSet> for i32 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        meos!(right_spanset_int(receiver, i))
    }
}

impl Right<IntSpanSet> for &'_ i32 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        meos!(right_spanset_int(receiver, i))
    }
}

impl Right<IntSpanSet> for &'_ IntSpan {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(right_spanset_span(receiver, s.inner()))
    }
}

impl Right<IntSpanSet> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(right_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Right<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(right_spanset_span(receiver, s.inner()))
    }
}

impl Right<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(right_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Right<TInt> for &'_ IntSpan {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(right_tnumber_numspan(receiver, s.inner()))
    }
}

impl Right<TInt> for &'_ TBox {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(right_tnumber_tbox(receiver, bbox.inner()))
    }
}

impl Right<TInt> for &'_ TInt {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(right_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Right<TInt> for &'_ TIntInstant {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(right_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Right<TInt> for &'_ TIntSequence {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(right_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Right<TInt> for &'_ TIntSequenceSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(right_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Right<TFloat> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(right_tnumber_numspan(receiver, s.inner()))
    }
}

impl Right<TFloat> for &'_ TBox {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(right_tnumber_tbox(receiver, bbox.inner()))
    }
}

impl Right<TFloat> for &'_ TFloat {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(right_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Right<TFloat> for &'_ TFloatInstant {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(right_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Right<TFloat> for &'_ TFloatSequence {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(right_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Right<TFloat> for &'_ TFloatSequenceSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(right_tnumber_tnumber(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Right<TGeomPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(right_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Right<TGeomPoint> for &'_ TGeomPoint {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(right_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Right<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(right_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Right<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(right_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Right<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(right_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Right<TGeometry> for &'_ STBox {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(right_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Right<TGeometry> for &'_ TGeometry {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(right_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Right<TGeometry> for &'_ TGeometryInstant {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(right_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Right<TGeometry> for &'_ TGeometrySequence {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(right_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Right<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(right_tspatial_tspatial(receiver, temp2.inner()))
    }
}

/// The operand types `same` takes, each with its own answer.
pub trait Same<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `same` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn same_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl Same<TsTzSpan> for &'_ TBox {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        meos!(same_tstzspan_tbox(receiver, bbox.inner()))
    }
}

impl Same<TsTzSpan> for &'_ STBox {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        meos!(same_tstzspan_stbox(receiver, bbox.inner()))
    }
}

impl Same<TsTzSpanSet> for &'_ TBox {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        meos!(same_tstzspanset_tbox(receiver, bbox.inner()))
    }
}

impl Same<TsTzSpanSet> for &'_ STBox {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        meos!(same_tstzspanset_stbox(receiver, bbox.inner()))
    }
}

impl Same<STBox> for &'_ STBox {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let box2 = other;
        meos!(same_stbox_stbox(receiver, box2.inner()))
    }
}

impl Same<STBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let s = other;
        meos!(same_stbox_tstzspan(receiver, s.inner()))
    }
}

impl Same<STBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let ss = other;
        meos!(same_stbox_tstzspanset(receiver, ss.inner()))
    }
}

impl Same<TBox> for &'_ TBox {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let box2 = other;
        meos!(same_tbox_tbox(receiver, box2.inner()))
    }
}

impl Same<TBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let s = other;
        meos!(same_tbox_tstzspan(receiver, s.inner()))
    }
}

impl Same<TBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let ss = other;
        meos!(same_tbox_tstzspanset(receiver, ss.inner()))
    }
}

impl Same<TBool> for &'_ TBool {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Same<TBool> for &'_ TBoolInstant {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Same<TBool> for &'_ TBoolSequence {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Same<TBool> for &'_ TBoolSequenceSet {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Same<TBool> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(same_temporal_tstzspan(receiver, s.inner()))
    }
}

impl Same<TBool> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(same_temporal_tstzspanset(receiver, ss.inner()))
    }
}

impl Same<TText> for &'_ TText {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Same<TText> for &'_ TTextInstant {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Same<TText> for &'_ TTextSequence {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Same<TText> for &'_ TTextSequenceSet {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_temporal_temporal(receiver, temp2.inner()))
    }
}

impl Same<TText> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(same_temporal_tstzspan(receiver, s.inner()))
    }
}

impl Same<TText> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(same_temporal_tstzspanset(receiver, ss.inner()))
    }
}

impl Same<TInt> for &'_ IntSpan {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(same_tnumber_numspan(receiver, s.inner()))
    }
}

impl Same<TInt> for &'_ TBox {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(same_tnumber_tbox(receiver, bbox.inner()))
    }
}

impl Same<TInt> for &'_ TInt {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Same<TInt> for &'_ TIntInstant {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Same<TInt> for &'_ TIntSequence {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Same<TInt> for &'_ TIntSequenceSet {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Same<TInt> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(same_temporal_tstzspan(receiver, s.inner()))
    }
}

impl Same<TInt> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(same_temporal_tstzspanset(receiver, ss.inner()))
    }
}

impl Same<TFloat> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(same_tnumber_numspan(receiver, s.inner()))
    }
}

impl Same<TFloat> for &'_ TBox {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(same_tnumber_tbox(receiver, bbox.inner()))
    }
}

impl Same<TFloat> for &'_ TFloat {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Same<TFloat> for &'_ TFloatInstant {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Same<TFloat> for &'_ TFloatSequence {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Same<TFloat> for &'_ TFloatSequenceSet {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl Same<TFloat> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(same_temporal_tstzspan(receiver, s.inner()))
    }
}

impl Same<TFloat> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(same_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeomPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(same_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeomPoint> for &'_ TGeomPoint {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeomPoint> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(same_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeomPoint> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(same_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeogPoint> for &'_ STBox {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(same_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeogPoint> for &'_ TGeogPoint {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeogPoint> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(same_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeogPoint> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(same_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeometry> for &'_ STBox {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(same_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeometry> for &'_ TGeometry {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeometry> for &'_ TGeometryInstant {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeometry> for &'_ TGeometrySequence {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeometry> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(same_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeometry> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(same_temporal_tstzspanset(receiver, ss.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeography> for &'_ STBox {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let bbox = other;
        meos!(same_tspatial_stbox(receiver, bbox.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeography> for &'_ TGeography {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeography> for &'_ TGeographyInstant {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeography> for &'_ TGeographySequence {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeography> for &'_ TGeographySequenceSet {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(same_tspatial_tspatial(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeography> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let s = other;
        meos!(same_temporal_tstzspan(receiver, s.inner()))
    }
}

#[cfg(feature = "geos")]
impl Same<TGeography> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let ss = other;
        meos!(same_temporal_tstzspanset(receiver, ss.inner()))
    }
}

/// The operand types `t_add` takes, each with its own answer.
pub trait TAdd<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `t_add` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn t_add_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl TAdd<TInt> for i32 {
    type Output = TInt;
    unsafe fn t_add_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(add_tint_int(receiver, i))
    }
}

impl TAdd<TInt> for &'_ i32 {
    type Output = TInt;
    unsafe fn t_add_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(add_tint_int(receiver, i))
    }
}

impl TAdd<TInt> for &'_ TInt {
    type Output = Option<TInt>;
    unsafe fn t_add_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(add_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TAdd<TInt> for &'_ TIntInstant {
    type Output = Option<TInt>;
    unsafe fn t_add_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(add_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TAdd<TInt> for &'_ TIntSequence {
    type Output = Option<TInt>;
    unsafe fn t_add_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(add_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TAdd<TInt> for &'_ TIntSequenceSet {
    type Output = Option<TInt>;
    unsafe fn t_add_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(add_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TAdd<TFloat> for f64 {
    type Output = TFloat;
    unsafe fn t_add_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(add_tfloat_float(receiver, d))
    }
}

impl TAdd<TFloat> for &'_ f64 {
    type Output = TFloat;
    unsafe fn t_add_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(add_tfloat_float(receiver, d))
    }
}

impl TAdd<TFloat> for &'_ TFloat {
    type Output = Option<TFloat>;
    unsafe fn t_add_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(add_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TAdd<TFloat> for &'_ TFloatInstant {
    type Output = Option<TFloat>;
    unsafe fn t_add_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(add_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TAdd<TFloat> for &'_ TFloatSequence {
    type Output = Option<TFloat>;
    unsafe fn t_add_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(add_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TAdd<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<TFloat>;
    unsafe fn t_add_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(add_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

/// The operand types `t_and` takes, each with its own answer.
pub trait TAnd<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `t_and` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn t_and_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl TAnd<TBool> for bool {
    type Output = TBool;
    unsafe fn t_and_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let b = other;
        meos!(tand_tbool_bool(receiver, b))
    }
}

impl TAnd<TBool> for &'_ bool {
    type Output = TBool;
    unsafe fn t_and_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let b = *other;
        meos!(tand_tbool_bool(receiver, b))
    }
}

impl TAnd<TBool> for &'_ TBool {
    type Output = Option<TBool>;
    unsafe fn t_and_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tand_tbool_tbool(receiver, temp2.inner()))
    }
}

impl TAnd<TBool> for &'_ TBoolInstant {
    type Output = Option<TBool>;
    unsafe fn t_and_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tand_tbool_tbool(receiver, temp2.inner()))
    }
}

impl TAnd<TBool> for &'_ TBoolSequence {
    type Output = Option<TBool>;
    unsafe fn t_and_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tand_tbool_tbool(receiver, temp2.inner()))
    }
}

impl TAnd<TBool> for &'_ TBoolSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_and_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tand_tbool_tbool(receiver, temp2.inner()))
    }
}

/// The operand types `t_concat` takes, each with its own answer.
pub trait TConcat<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `t_concat` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn t_concat_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl TConcat<TText> for &'_ str {
    type Output = TText;
    unsafe fn t_concat_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(textcat_ttext_text(receiver, txt))
    }
}

impl TConcat<TText> for &'_ TText {
    type Output = Option<TText>;
    unsafe fn t_concat_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(textcat_ttext_ttext(receiver, temp2.inner()))
    }
}

impl TConcat<TText> for &'_ TTextInstant {
    type Output = Option<TText>;
    unsafe fn t_concat_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(textcat_ttext_ttext(receiver, temp2.inner()))
    }
}

impl TConcat<TText> for &'_ TTextSequence {
    type Output = Option<TText>;
    unsafe fn t_concat_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(textcat_ttext_ttext(receiver, temp2.inner()))
    }
}

impl TConcat<TText> for &'_ TTextSequenceSet {
    type Output = Option<TText>;
    unsafe fn t_concat_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(textcat_ttext_ttext(receiver, temp2.inner()))
    }
}

/// The operand types `t_contains` takes, each with its own answer.
pub trait TContains<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `t_contains` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn t_contains_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl TContains<TGeometry> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn t_contains_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(tcontains_tgeo_geo(receiver, crate::call::Geometry(gs)))
    }
}

#[cfg(feature = "geos")]
impl TContains<TGeometry> for &'_ TGeometry {
    type Output = Option<TBool>;
    unsafe fn t_contains_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tcontains_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TContains<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<TBool>;
    unsafe fn t_contains_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tcontains_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TContains<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<TBool>;
    unsafe fn t_contains_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tcontains_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TContains<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_contains_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tcontains_tgeo_tgeo(receiver, temp2.inner()))
    }
}

/// The operand types `t_covers` takes, each with its own answer.
pub trait TCovers<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `t_covers` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn t_covers_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl TCovers<TGeometry> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn t_covers_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(tcovers_tgeo_geo(receiver, crate::call::Geometry(gs)))
    }
}

#[cfg(feature = "geos")]
impl TCovers<TGeometry> for &'_ TGeometry {
    type Output = Option<TBool>;
    unsafe fn t_covers_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tcovers_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TCovers<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<TBool>;
    unsafe fn t_covers_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tcovers_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TCovers<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<TBool>;
    unsafe fn t_covers_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tcovers_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TCovers<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_covers_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tcovers_tgeo_tgeo(receiver, temp2.inner()))
    }
}

/// The operand types `t_disjoint` takes, each with its own answer.
pub trait TDisjoint<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `t_disjoint` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn t_disjoint_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl TDisjoint<TGeomPoint> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn t_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(tdisjoint_tgeo_geo(receiver, crate::call::Geometry(gs)))
    }
}

#[cfg(feature = "geos")]
impl TDisjoint<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<TBool>;
    unsafe fn t_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdisjoint_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TDisjoint<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<TBool>;
    unsafe fn t_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdisjoint_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TDisjoint<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<TBool>;
    unsafe fn t_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdisjoint_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TDisjoint<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdisjoint_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TDisjoint<TGeogPoint> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn t_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(tdisjoint_tgeo_geo(receiver, crate::call::Geography(gs)))
    }
}

#[cfg(feature = "geos")]
impl TDisjoint<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<TBool>;
    unsafe fn t_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdisjoint_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TDisjoint<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<TBool>;
    unsafe fn t_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdisjoint_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TDisjoint<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<TBool>;
    unsafe fn t_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdisjoint_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TDisjoint<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdisjoint_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TDisjoint<TGeometry> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn t_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(tdisjoint_tgeo_geo(receiver, crate::call::Geometry(gs)))
    }
}

#[cfg(feature = "geos")]
impl TDisjoint<TGeometry> for &'_ TGeometry {
    type Output = Option<TBool>;
    unsafe fn t_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdisjoint_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TDisjoint<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<TBool>;
    unsafe fn t_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdisjoint_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TDisjoint<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<TBool>;
    unsafe fn t_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdisjoint_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TDisjoint<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdisjoint_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TDisjoint<TGeography> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn t_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(tdisjoint_tgeo_geo(receiver, crate::call::Geography(gs)))
    }
}

#[cfg(feature = "geos")]
impl TDisjoint<TGeography> for &'_ TGeography {
    type Output = Option<TBool>;
    unsafe fn t_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdisjoint_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TDisjoint<TGeography> for &'_ TGeographyInstant {
    type Output = Option<TBool>;
    unsafe fn t_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdisjoint_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TDisjoint<TGeography> for &'_ TGeographySequence {
    type Output = Option<TBool>;
    unsafe fn t_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdisjoint_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TDisjoint<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_disjoint_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdisjoint_tgeo_tgeo(receiver, temp2.inner()))
    }
}

/// The operand types `t_distance` takes, each with its own answer.
pub trait TDistance<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `t_distance` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn t_distance_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl TDistance<TInt> for i32 {
    type Output = Option<TInt>;
    unsafe fn t_distance_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(tdistance_tint_int(receiver, i))
    }
}

impl TDistance<TInt> for &'_ i32 {
    type Output = Option<TInt>;
    unsafe fn t_distance_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(tdistance_tint_int(receiver, i))
    }
}

impl TDistance<TInt> for &'_ TInt {
    type Output = Option<TInt>;
    unsafe fn t_distance_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdistance_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl TDistance<TInt> for &'_ TIntInstant {
    type Output = Option<TInt>;
    unsafe fn t_distance_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdistance_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl TDistance<TInt> for &'_ TIntSequence {
    type Output = Option<TInt>;
    unsafe fn t_distance_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdistance_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl TDistance<TInt> for &'_ TIntSequenceSet {
    type Output = Option<TInt>;
    unsafe fn t_distance_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdistance_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl TDistance<TFloat> for f64 {
    type Output = Option<TFloat>;
    unsafe fn t_distance_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(tdistance_tfloat_float(receiver, d))
    }
}

impl TDistance<TFloat> for &'_ f64 {
    type Output = Option<TFloat>;
    unsafe fn t_distance_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(tdistance_tfloat_float(receiver, d))
    }
}

impl TDistance<TFloat> for &'_ TFloat {
    type Output = Option<TFloat>;
    unsafe fn t_distance_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdistance_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl TDistance<TFloat> for &'_ TFloatInstant {
    type Output = Option<TFloat>;
    unsafe fn t_distance_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdistance_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl TDistance<TFloat> for &'_ TFloatSequence {
    type Output = Option<TFloat>;
    unsafe fn t_distance_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdistance_tnumber_tnumber(receiver, temp2.inner()))
    }
}

impl TDistance<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<TFloat>;
    unsafe fn t_distance_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdistance_tnumber_tnumber(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TDistance<TGeometry> for &'_ geos::Geometry {
    type Output = Option<TFloat>;
    unsafe fn t_distance_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(tdistance_tgeo_geo(
            receiver,
            crate::call::Geometry(gs),
            true
        ))
    }
}

#[cfg(feature = "geos")]
impl TDistance<TGeometry> for &'_ TGeometry {
    type Output = Option<TFloat>;
    unsafe fn t_distance_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdistance_tgeo_tgeo(receiver, temp2.inner(), true))
    }
}

#[cfg(feature = "geos")]
impl TDistance<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<TFloat>;
    unsafe fn t_distance_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdistance_tgeo_tgeo(receiver, temp2.inner(), true))
    }
}

#[cfg(feature = "geos")]
impl TDistance<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<TFloat>;
    unsafe fn t_distance_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdistance_tgeo_tgeo(receiver, temp2.inner(), true))
    }
}

#[cfg(feature = "geos")]
impl TDistance<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<TFloat>;
    unsafe fn t_distance_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdistance_tgeo_tgeo(receiver, temp2.inner(), true))
    }
}

#[cfg(feature = "geos")]
impl TDistance<TGeography> for &'_ geos::Geometry {
    type Output = Option<TFloat>;
    unsafe fn t_distance_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(tdistance_tgeo_geo(
            receiver,
            crate::call::Geography(gs),
            true
        ))
    }
}

#[cfg(feature = "geos")]
impl TDistance<TGeography> for &'_ TGeography {
    type Output = Option<TFloat>;
    unsafe fn t_distance_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdistance_tgeo_tgeo(receiver, temp2.inner(), true))
    }
}

#[cfg(feature = "geos")]
impl TDistance<TGeography> for &'_ TGeographyInstant {
    type Output = Option<TFloat>;
    unsafe fn t_distance_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdistance_tgeo_tgeo(receiver, temp2.inner(), true))
    }
}

#[cfg(feature = "geos")]
impl TDistance<TGeography> for &'_ TGeographySequence {
    type Output = Option<TFloat>;
    unsafe fn t_distance_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdistance_tgeo_tgeo(receiver, temp2.inner(), true))
    }
}

#[cfg(feature = "geos")]
impl TDistance<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<TFloat>;
    unsafe fn t_distance_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tdistance_tgeo_tgeo(receiver, temp2.inner(), true))
    }
}

/// The operand types `t_div` takes, each with its own answer.
pub trait TDiv<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `t_div` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn t_div_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl TDiv<TInt> for i32 {
    type Output = TInt;
    unsafe fn t_div_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(div_tint_int(receiver, i))
    }
}

impl TDiv<TInt> for &'_ i32 {
    type Output = TInt;
    unsafe fn t_div_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(div_tint_int(receiver, i))
    }
}

impl TDiv<TInt> for &'_ TInt {
    type Output = Option<TInt>;
    unsafe fn t_div_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(div_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TDiv<TInt> for &'_ TIntInstant {
    type Output = Option<TInt>;
    unsafe fn t_div_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(div_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TDiv<TInt> for &'_ TIntSequence {
    type Output = Option<TInt>;
    unsafe fn t_div_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(div_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TDiv<TInt> for &'_ TIntSequenceSet {
    type Output = Option<TInt>;
    unsafe fn t_div_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(div_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TDiv<TFloat> for f64 {
    type Output = TFloat;
    unsafe fn t_div_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(div_tfloat_float(receiver, d))
    }
}

impl TDiv<TFloat> for &'_ f64 {
    type Output = TFloat;
    unsafe fn t_div_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(div_tfloat_float(receiver, d))
    }
}

impl TDiv<TFloat> for &'_ TFloat {
    type Output = Option<TFloat>;
    unsafe fn t_div_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(div_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TDiv<TFloat> for &'_ TFloatInstant {
    type Output = Option<TFloat>;
    unsafe fn t_div_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(div_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TDiv<TFloat> for &'_ TFloatSequence {
    type Output = Option<TFloat>;
    unsafe fn t_div_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(div_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TDiv<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<TFloat>;
    unsafe fn t_div_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(div_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

/// The operand types `t_equal` takes, each with its own answer.
pub trait TEqual<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `t_equal` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn t_equal_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl TEqual<TBool> for bool {
    type Output = TBool;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let b = other;
        meos!(teq_tbool_bool(receiver, b))
    }
}

impl TEqual<TBool> for &'_ bool {
    type Output = TBool;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let b = *other;
        meos!(teq_tbool_bool(receiver, b))
    }
}

impl TEqual<TBool> for &'_ TBool {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TEqual<TBool> for &'_ TBoolInstant {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TEqual<TBool> for &'_ TBoolSequence {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TEqual<TBool> for &'_ TBoolSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TEqual<TText> for &'_ str {
    type Output = TBool;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(teq_ttext_text(receiver, txt))
    }
}

impl TEqual<TText> for &'_ TText {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TEqual<TText> for &'_ TTextInstant {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TEqual<TText> for &'_ TTextSequence {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TEqual<TText> for &'_ TTextSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TEqual<TInt> for i32 {
    type Output = TBool;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(teq_tint_int(receiver, i))
    }
}

impl TEqual<TInt> for &'_ i32 {
    type Output = TBool;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(teq_tint_int(receiver, i))
    }
}

impl TEqual<TInt> for &'_ TInt {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TEqual<TInt> for &'_ TIntInstant {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TEqual<TInt> for &'_ TIntSequence {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TEqual<TInt> for &'_ TIntSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TEqual<TFloat> for f64 {
    type Output = TBool;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(teq_tfloat_float(receiver, d))
    }
}

impl TEqual<TFloat> for &'_ f64 {
    type Output = TBool;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(teq_tfloat_float(receiver, d))
    }
}

impl TEqual<TFloat> for &'_ TFloat {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TEqual<TFloat> for &'_ TFloatInstant {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TEqual<TFloat> for &'_ TFloatSequence {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TEqual<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TEqual<TGeomPoint> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(teq_tgeo_geo(receiver, crate::call::Geometry(gs)))
    }
}

#[cfg(feature = "geos")]
impl TEqual<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TEqual<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TEqual<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TEqual<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TEqual<TGeogPoint> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(teq_tgeo_geo(receiver, crate::call::Geography(gs)))
    }
}

#[cfg(feature = "geos")]
impl TEqual<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TEqual<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TEqual<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TEqual<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TEqual<TGeometry> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(teq_tgeo_geo(receiver, crate::call::Geometry(gs)))
    }
}

#[cfg(feature = "geos")]
impl TEqual<TGeometry> for &'_ TGeometry {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TEqual<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TEqual<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TEqual<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TEqual<TGeography> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(teq_tgeo_geo(receiver, crate::call::Geography(gs)))
    }
}

#[cfg(feature = "geos")]
impl TEqual<TGeography> for &'_ TGeography {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TEqual<TGeography> for &'_ TGeographyInstant {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TEqual<TGeography> for &'_ TGeographySequence {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TEqual<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

/// The operand types `t_greater_equal` takes, each with its own answer.
pub trait TGreaterEqual<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `t_greater_equal` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn t_greater_equal_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl TGreaterEqual<TText> for &'_ str {
    type Output = TBool;
    unsafe fn t_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(tge_ttext_text(receiver, txt))
    }
}

impl TGreaterEqual<TText> for &'_ TText {
    type Output = Option<TBool>;
    unsafe fn t_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tge_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TGreaterEqual<TText> for &'_ TTextInstant {
    type Output = Option<TBool>;
    unsafe fn t_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tge_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TGreaterEqual<TText> for &'_ TTextSequence {
    type Output = Option<TBool>;
    unsafe fn t_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tge_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TGreaterEqual<TText> for &'_ TTextSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tge_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TGreaterEqual<TInt> for i32 {
    type Output = TBool;
    unsafe fn t_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(tge_tint_int(receiver, i))
    }
}

impl TGreaterEqual<TInt> for &'_ i32 {
    type Output = TBool;
    unsafe fn t_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(tge_tint_int(receiver, i))
    }
}

impl TGreaterEqual<TInt> for &'_ TInt {
    type Output = Option<TBool>;
    unsafe fn t_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tge_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TGreaterEqual<TInt> for &'_ TIntInstant {
    type Output = Option<TBool>;
    unsafe fn t_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tge_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TGreaterEqual<TInt> for &'_ TIntSequence {
    type Output = Option<TBool>;
    unsafe fn t_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tge_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TGreaterEqual<TInt> for &'_ TIntSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tge_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TGreaterEqual<TFloat> for f64 {
    type Output = TBool;
    unsafe fn t_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(tge_tfloat_float(receiver, d))
    }
}

impl TGreaterEqual<TFloat> for &'_ f64 {
    type Output = TBool;
    unsafe fn t_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(tge_tfloat_float(receiver, d))
    }
}

impl TGreaterEqual<TFloat> for &'_ TFloat {
    type Output = Option<TBool>;
    unsafe fn t_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tge_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TGreaterEqual<TFloat> for &'_ TFloatInstant {
    type Output = Option<TBool>;
    unsafe fn t_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tge_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TGreaterEqual<TFloat> for &'_ TFloatSequence {
    type Output = Option<TBool>;
    unsafe fn t_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tge_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TGreaterEqual<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_greater_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tge_temporal_temporal(receiver, temp2.inner()))
    }
}

/// The operand types `t_greater_than` takes, each with its own answer.
pub trait TGreaterThan<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `t_greater_than` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn t_greater_than_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl TGreaterThan<TText> for &'_ str {
    type Output = TBool;
    unsafe fn t_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(tgt_ttext_text(receiver, txt))
    }
}

impl TGreaterThan<TText> for &'_ TText {
    type Output = Option<TBool>;
    unsafe fn t_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tgt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TGreaterThan<TText> for &'_ TTextInstant {
    type Output = Option<TBool>;
    unsafe fn t_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tgt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TGreaterThan<TText> for &'_ TTextSequence {
    type Output = Option<TBool>;
    unsafe fn t_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tgt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TGreaterThan<TText> for &'_ TTextSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tgt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TGreaterThan<TInt> for i32 {
    type Output = TBool;
    unsafe fn t_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(tgt_tint_int(receiver, i))
    }
}

impl TGreaterThan<TInt> for &'_ i32 {
    type Output = TBool;
    unsafe fn t_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(tgt_tint_int(receiver, i))
    }
}

impl TGreaterThan<TInt> for &'_ TInt {
    type Output = Option<TBool>;
    unsafe fn t_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tgt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TGreaterThan<TInt> for &'_ TIntInstant {
    type Output = Option<TBool>;
    unsafe fn t_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tgt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TGreaterThan<TInt> for &'_ TIntSequence {
    type Output = Option<TBool>;
    unsafe fn t_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tgt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TGreaterThan<TInt> for &'_ TIntSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tgt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TGreaterThan<TFloat> for f64 {
    type Output = TBool;
    unsafe fn t_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(tgt_tfloat_float(receiver, d))
    }
}

impl TGreaterThan<TFloat> for &'_ f64 {
    type Output = TBool;
    unsafe fn t_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(tgt_tfloat_float(receiver, d))
    }
}

impl TGreaterThan<TFloat> for &'_ TFloat {
    type Output = Option<TBool>;
    unsafe fn t_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tgt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TGreaterThan<TFloat> for &'_ TFloatInstant {
    type Output = Option<TBool>;
    unsafe fn t_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tgt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TGreaterThan<TFloat> for &'_ TFloatSequence {
    type Output = Option<TBool>;
    unsafe fn t_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tgt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TGreaterThan<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_greater_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tgt_temporal_temporal(receiver, temp2.inner()))
    }
}

/// The operand types `t_intersects` takes, each with its own answer.
pub trait TIntersects<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `t_intersects` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn t_intersects_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl TIntersects<TGeomPoint> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn t_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(tintersects_tgeo_geo(receiver, crate::call::Geometry(gs)))
    }
}

#[cfg(feature = "geos")]
impl TIntersects<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<TBool>;
    unsafe fn t_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TIntersects<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<TBool>;
    unsafe fn t_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TIntersects<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<TBool>;
    unsafe fn t_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TIntersects<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TIntersects<TGeogPoint> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn t_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(tintersects_tgeo_geo(receiver, crate::call::Geography(gs)))
    }
}

#[cfg(feature = "geos")]
impl TIntersects<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<TBool>;
    unsafe fn t_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TIntersects<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<TBool>;
    unsafe fn t_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TIntersects<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<TBool>;
    unsafe fn t_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TIntersects<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TIntersects<TGeometry> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn t_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(tintersects_tgeo_geo(receiver, crate::call::Geometry(gs)))
    }
}

#[cfg(feature = "geos")]
impl TIntersects<TGeometry> for &'_ TGeometry {
    type Output = Option<TBool>;
    unsafe fn t_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TIntersects<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<TBool>;
    unsafe fn t_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TIntersects<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<TBool>;
    unsafe fn t_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TIntersects<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TIntersects<TGeography> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn t_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(tintersects_tgeo_geo(receiver, crate::call::Geography(gs)))
    }
}

#[cfg(feature = "geos")]
impl TIntersects<TGeography> for &'_ TGeography {
    type Output = Option<TBool>;
    unsafe fn t_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TIntersects<TGeography> for &'_ TGeographyInstant {
    type Output = Option<TBool>;
    unsafe fn t_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TIntersects<TGeography> for &'_ TGeographySequence {
    type Output = Option<TBool>;
    unsafe fn t_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TIntersects<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_intersects_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

/// The operand types `t_less_equal` takes, each with its own answer.
pub trait TLessEqual<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `t_less_equal` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn t_less_equal_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl TLessEqual<TText> for &'_ str {
    type Output = TBool;
    unsafe fn t_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(tle_ttext_text(receiver, txt))
    }
}

impl TLessEqual<TText> for &'_ TText {
    type Output = Option<TBool>;
    unsafe fn t_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tle_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TLessEqual<TText> for &'_ TTextInstant {
    type Output = Option<TBool>;
    unsafe fn t_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tle_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TLessEqual<TText> for &'_ TTextSequence {
    type Output = Option<TBool>;
    unsafe fn t_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tle_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TLessEqual<TText> for &'_ TTextSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tle_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TLessEqual<TInt> for i32 {
    type Output = TBool;
    unsafe fn t_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(tle_tint_int(receiver, i))
    }
}

impl TLessEqual<TInt> for &'_ i32 {
    type Output = TBool;
    unsafe fn t_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(tle_tint_int(receiver, i))
    }
}

impl TLessEqual<TInt> for &'_ TInt {
    type Output = Option<TBool>;
    unsafe fn t_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tle_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TLessEqual<TInt> for &'_ TIntInstant {
    type Output = Option<TBool>;
    unsafe fn t_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tle_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TLessEqual<TInt> for &'_ TIntSequence {
    type Output = Option<TBool>;
    unsafe fn t_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tle_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TLessEqual<TInt> for &'_ TIntSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tle_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TLessEqual<TFloat> for f64 {
    type Output = TBool;
    unsafe fn t_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(tle_tfloat_float(receiver, d))
    }
}

impl TLessEqual<TFloat> for &'_ f64 {
    type Output = TBool;
    unsafe fn t_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(tle_tfloat_float(receiver, d))
    }
}

impl TLessEqual<TFloat> for &'_ TFloat {
    type Output = Option<TBool>;
    unsafe fn t_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tle_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TLessEqual<TFloat> for &'_ TFloatInstant {
    type Output = Option<TBool>;
    unsafe fn t_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tle_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TLessEqual<TFloat> for &'_ TFloatSequence {
    type Output = Option<TBool>;
    unsafe fn t_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tle_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TLessEqual<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_less_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tle_temporal_temporal(receiver, temp2.inner()))
    }
}

/// The operand types `t_less_than` takes, each with its own answer.
pub trait TLessThan<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `t_less_than` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn t_less_than_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl TLessThan<TText> for &'_ str {
    type Output = TBool;
    unsafe fn t_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(tlt_ttext_text(receiver, txt))
    }
}

impl TLessThan<TText> for &'_ TText {
    type Output = Option<TBool>;
    unsafe fn t_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tlt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TLessThan<TText> for &'_ TTextInstant {
    type Output = Option<TBool>;
    unsafe fn t_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tlt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TLessThan<TText> for &'_ TTextSequence {
    type Output = Option<TBool>;
    unsafe fn t_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tlt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TLessThan<TText> for &'_ TTextSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tlt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TLessThan<TInt> for i32 {
    type Output = TBool;
    unsafe fn t_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(tlt_tint_int(receiver, i))
    }
}

impl TLessThan<TInt> for &'_ i32 {
    type Output = TBool;
    unsafe fn t_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(tlt_tint_int(receiver, i))
    }
}

impl TLessThan<TInt> for &'_ TInt {
    type Output = Option<TBool>;
    unsafe fn t_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tlt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TLessThan<TInt> for &'_ TIntInstant {
    type Output = Option<TBool>;
    unsafe fn t_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tlt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TLessThan<TInt> for &'_ TIntSequence {
    type Output = Option<TBool>;
    unsafe fn t_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tlt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TLessThan<TInt> for &'_ TIntSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tlt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TLessThan<TFloat> for f64 {
    type Output = TBool;
    unsafe fn t_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(tlt_tfloat_float(receiver, d))
    }
}

impl TLessThan<TFloat> for &'_ f64 {
    type Output = TBool;
    unsafe fn t_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(tlt_tfloat_float(receiver, d))
    }
}

impl TLessThan<TFloat> for &'_ TFloat {
    type Output = Option<TBool>;
    unsafe fn t_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tlt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TLessThan<TFloat> for &'_ TFloatInstant {
    type Output = Option<TBool>;
    unsafe fn t_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tlt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TLessThan<TFloat> for &'_ TFloatSequence {
    type Output = Option<TBool>;
    unsafe fn t_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tlt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TLessThan<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_less_than_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tlt_temporal_temporal(receiver, temp2.inner()))
    }
}

/// The operand types `t_mul` takes, each with its own answer.
pub trait TMul<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `t_mul` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn t_mul_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl TMul<TInt> for i32 {
    type Output = TInt;
    unsafe fn t_mul_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(mul_tint_int(receiver, i))
    }
}

impl TMul<TInt> for &'_ i32 {
    type Output = TInt;
    unsafe fn t_mul_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(mul_tint_int(receiver, i))
    }
}

impl TMul<TInt> for &'_ TInt {
    type Output = Option<TInt>;
    unsafe fn t_mul_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(mul_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TMul<TInt> for &'_ TIntInstant {
    type Output = Option<TInt>;
    unsafe fn t_mul_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(mul_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TMul<TInt> for &'_ TIntSequence {
    type Output = Option<TInt>;
    unsafe fn t_mul_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(mul_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TMul<TInt> for &'_ TIntSequenceSet {
    type Output = Option<TInt>;
    unsafe fn t_mul_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(mul_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TMul<TFloat> for f64 {
    type Output = TFloat;
    unsafe fn t_mul_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(mul_tfloat_float(receiver, d))
    }
}

impl TMul<TFloat> for &'_ f64 {
    type Output = TFloat;
    unsafe fn t_mul_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(mul_tfloat_float(receiver, d))
    }
}

impl TMul<TFloat> for &'_ TFloat {
    type Output = Option<TFloat>;
    unsafe fn t_mul_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(mul_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TMul<TFloat> for &'_ TFloatInstant {
    type Output = Option<TFloat>;
    unsafe fn t_mul_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(mul_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TMul<TFloat> for &'_ TFloatSequence {
    type Output = Option<TFloat>;
    unsafe fn t_mul_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(mul_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TMul<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<TFloat>;
    unsafe fn t_mul_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(mul_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

/// The operand types `t_not_equal` takes, each with its own answer.
pub trait TNotEqual<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `t_not_equal` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn t_not_equal_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl TNotEqual<TBool> for bool {
    type Output = TBool;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let b = other;
        meos!(tne_tbool_bool(receiver, b))
    }
}

impl TNotEqual<TBool> for &'_ bool {
    type Output = TBool;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let b = *other;
        meos!(tne_tbool_bool(receiver, b))
    }
}

impl TNotEqual<TBool> for &'_ TBool {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TNotEqual<TBool> for &'_ TBoolInstant {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TNotEqual<TBool> for &'_ TBoolSequence {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TNotEqual<TBool> for &'_ TBoolSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TNotEqual<TText> for &'_ str {
    type Output = TBool;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(tne_ttext_text(receiver, txt))
    }
}

impl TNotEqual<TText> for &'_ TText {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TNotEqual<TText> for &'_ TTextInstant {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TNotEqual<TText> for &'_ TTextSequence {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TNotEqual<TText> for &'_ TTextSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TNotEqual<TInt> for i32 {
    type Output = TBool;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(tne_tint_int(receiver, i))
    }
}

impl TNotEqual<TInt> for &'_ i32 {
    type Output = TBool;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(tne_tint_int(receiver, i))
    }
}

impl TNotEqual<TInt> for &'_ TInt {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TNotEqual<TInt> for &'_ TIntInstant {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TNotEqual<TInt> for &'_ TIntSequence {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TNotEqual<TInt> for &'_ TIntSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TNotEqual<TFloat> for f64 {
    type Output = TBool;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(tne_tfloat_float(receiver, d))
    }
}

impl TNotEqual<TFloat> for &'_ f64 {
    type Output = TBool;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(tne_tfloat_float(receiver, d))
    }
}

impl TNotEqual<TFloat> for &'_ TFloat {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TNotEqual<TFloat> for &'_ TFloatInstant {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TNotEqual<TFloat> for &'_ TFloatSequence {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TNotEqual<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TNotEqual<TGeomPoint> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(tne_tgeo_geo(receiver, crate::call::Geometry(gs)))
    }
}

#[cfg(feature = "geos")]
impl TNotEqual<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TNotEqual<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TNotEqual<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TNotEqual<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TNotEqual<TGeogPoint> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(tne_tgeo_geo(receiver, crate::call::Geography(gs)))
    }
}

#[cfg(feature = "geos")]
impl TNotEqual<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TNotEqual<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TNotEqual<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TNotEqual<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TNotEqual<TGeometry> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(tne_tgeo_geo(receiver, crate::call::Geometry(gs)))
    }
}

#[cfg(feature = "geos")]
impl TNotEqual<TGeometry> for &'_ TGeometry {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TNotEqual<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TNotEqual<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TNotEqual<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TNotEqual<TGeography> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(tne_tgeo_geo(receiver, crate::call::Geography(gs)))
    }
}

#[cfg(feature = "geos")]
impl TNotEqual<TGeography> for &'_ TGeography {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TNotEqual<TGeography> for &'_ TGeographyInstant {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TNotEqual<TGeography> for &'_ TGeographySequence {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TNotEqual<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_not_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

/// The operand types `t_or` takes, each with its own answer.
pub trait TOr<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `t_or` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn t_or_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl TOr<TBool> for bool {
    type Output = TBool;
    unsafe fn t_or_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let b = other;
        meos!(tor_tbool_bool(receiver, b))
    }
}

impl TOr<TBool> for &'_ bool {
    type Output = TBool;
    unsafe fn t_or_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let b = *other;
        meos!(tor_tbool_bool(receiver, b))
    }
}

impl TOr<TBool> for &'_ TBool {
    type Output = Option<TBool>;
    unsafe fn t_or_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tor_tbool_tbool(receiver, temp2.inner()))
    }
}

impl TOr<TBool> for &'_ TBoolInstant {
    type Output = Option<TBool>;
    unsafe fn t_or_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tor_tbool_tbool(receiver, temp2.inner()))
    }
}

impl TOr<TBool> for &'_ TBoolSequence {
    type Output = Option<TBool>;
    unsafe fn t_or_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tor_tbool_tbool(receiver, temp2.inner()))
    }
}

impl TOr<TBool> for &'_ TBoolSequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_or_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(tor_tbool_tbool(receiver, temp2.inner()))
    }
}

/// The operand types `t_sub` takes, each with its own answer.
pub trait TSub<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `t_sub` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn t_sub_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl TSub<TInt> for i32 {
    type Output = TInt;
    unsafe fn t_sub_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(sub_tint_int(receiver, i))
    }
}

impl TSub<TInt> for &'_ i32 {
    type Output = TInt;
    unsafe fn t_sub_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(sub_tint_int(receiver, i))
    }
}

impl TSub<TInt> for &'_ TInt {
    type Output = Option<TInt>;
    unsafe fn t_sub_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(sub_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TSub<TInt> for &'_ TIntInstant {
    type Output = Option<TInt>;
    unsafe fn t_sub_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(sub_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TSub<TInt> for &'_ TIntSequence {
    type Output = Option<TInt>;
    unsafe fn t_sub_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(sub_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TSub<TInt> for &'_ TIntSequenceSet {
    type Output = Option<TInt>;
    unsafe fn t_sub_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(sub_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TSub<TFloat> for f64 {
    type Output = TFloat;
    unsafe fn t_sub_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(sub_tfloat_float(receiver, d))
    }
}

impl TSub<TFloat> for &'_ f64 {
    type Output = TFloat;
    unsafe fn t_sub_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(sub_tfloat_float(receiver, d))
    }
}

impl TSub<TFloat> for &'_ TFloat {
    type Output = Option<TFloat>;
    unsafe fn t_sub_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(sub_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TSub<TFloat> for &'_ TFloatInstant {
    type Output = Option<TFloat>;
    unsafe fn t_sub_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(sub_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TSub<TFloat> for &'_ TFloatSequence {
    type Output = Option<TFloat>;
    unsafe fn t_sub_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(sub_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

impl TSub<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<TFloat>;
    unsafe fn t_sub_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let tnumber2 = other;
        meos!(sub_tnumber_tnumber(receiver, tnumber2.inner()))
    }
}

/// The operand types `t_touches` takes, each with its own answer.
pub trait TTouches<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `t_touches` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn t_touches_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl TTouches<TGeometry> for &'_ TGeometry {
    type Output = Option<TBool>;
    unsafe fn t_touches_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ttouches_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TTouches<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<TBool>;
    unsafe fn t_touches_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ttouches_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TTouches<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<TBool>;
    unsafe fn t_touches_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ttouches_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TTouches<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<TBool>;
    unsafe fn t_touches_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(ttouches_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TTouches<TGeometry> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn t_touches_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(ttouches_tgeo_geo(receiver, crate::call::Geometry(gs)))
    }
}

/// The operand types `temporal_equal` takes, each with its own answer.
pub trait TemporalEqual<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `temporal_equal` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn temporal_equal_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl TemporalEqual<TBool> for bool {
    type Output = TBool;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let b = other;
        meos!(teq_tbool_bool(receiver, b))
    }
}

impl TemporalEqual<TBool> for &'_ bool {
    type Output = TBool;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let b = *other;
        meos!(teq_tbool_bool(receiver, b))
    }
}

impl TemporalEqual<TBool> for &'_ TBool {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalEqual<TBool> for &'_ TBoolInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalEqual<TBool> for &'_ TBoolSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalEqual<TBool> for &'_ TBoolSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalEqual<TText> for &'_ str {
    type Output = TBool;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let txt = other;
        meos!(teq_ttext_text(receiver, txt))
    }
}

impl TemporalEqual<TText> for &'_ TText {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalEqual<TText> for &'_ TTextInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalEqual<TText> for &'_ TTextSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalEqual<TText> for &'_ TTextSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalEqual<TInt> for i32 {
    type Output = TBool;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = other;
        meos!(teq_tint_int(receiver, i))
    }
}

impl TemporalEqual<TInt> for &'_ i32 {
    type Output = TBool;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let i = *other;
        meos!(teq_tint_int(receiver, i))
    }
}

impl TemporalEqual<TInt> for &'_ TInt {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalEqual<TInt> for &'_ TIntInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalEqual<TInt> for &'_ TIntSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalEqual<TInt> for &'_ TIntSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalEqual<TFloat> for f64 {
    type Output = TBool;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = other;
        meos!(teq_tfloat_float(receiver, d))
    }
}

impl TemporalEqual<TFloat> for &'_ f64 {
    type Output = TBool;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let d = *other;
        meos!(teq_tfloat_float(receiver, d))
    }
}

impl TemporalEqual<TFloat> for &'_ TFloat {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalEqual<TFloat> for &'_ TFloatInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalEqual<TFloat> for &'_ TFloatSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalEqual<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalEqual<TGeomPoint> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(teq_tgeo_geo(receiver, crate::call::Geometry(gs)))
    }
}

#[cfg(feature = "geos")]
impl TemporalEqual<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalEqual<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalEqual<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalEqual<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalEqual<TGeogPoint> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(teq_tgeo_geo(receiver, crate::call::Geography(gs)))
    }
}

#[cfg(feature = "geos")]
impl TemporalEqual<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalEqual<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalEqual<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalEqual<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalEqual<TGeometry> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(teq_tgeo_geo(receiver, crate::call::Geometry(gs)))
    }
}

#[cfg(feature = "geos")]
impl TemporalEqual<TGeometry> for &'_ TGeometry {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalEqual<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalEqual<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalEqual<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalEqual<TGeography> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let gs = other;
        meos!(teq_tgeo_geo(receiver, crate::call::Geography(gs)))
    }
}

#[cfg(feature = "geos")]
impl TemporalEqual<TGeography> for &'_ TGeography {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalEqual<TGeography> for &'_ TGeographyInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalEqual<TGeography> for &'_ TGeographySequence {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalEqual<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_equal_of(receiver: *const meos_sys::Temporal, other: Self) -> Self::Output {
        let temp2 = other;
        meos!(teq_temporal_temporal(receiver, temp2.inner()))
    }
}

/// The operand types `temporal_greater_equal` takes, each with its own answer.
pub trait TemporalGreaterEqual<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `temporal_greater_equal` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn temporal_greater_equal_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl TemporalGreaterEqual<TText> for &'_ str {
    type Output = TBool;
    unsafe fn temporal_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let txt = other;
        meos!(tge_ttext_text(receiver, txt))
    }
}

impl TemporalGreaterEqual<TText> for &'_ TText {
    type Output = Option<TBool>;
    unsafe fn temporal_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tge_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalGreaterEqual<TText> for &'_ TTextInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tge_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalGreaterEqual<TText> for &'_ TTextSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tge_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalGreaterEqual<TText> for &'_ TTextSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tge_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalGreaterEqual<TInt> for i32 {
    type Output = TBool;
    unsafe fn temporal_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let i = other;
        meos!(tge_tint_int(receiver, i))
    }
}

impl TemporalGreaterEqual<TInt> for &'_ i32 {
    type Output = TBool;
    unsafe fn temporal_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let i = *other;
        meos!(tge_tint_int(receiver, i))
    }
}

impl TemporalGreaterEqual<TInt> for &'_ TInt {
    type Output = Option<TBool>;
    unsafe fn temporal_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tge_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalGreaterEqual<TInt> for &'_ TIntInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tge_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalGreaterEqual<TInt> for &'_ TIntSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tge_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalGreaterEqual<TInt> for &'_ TIntSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tge_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalGreaterEqual<TFloat> for f64 {
    type Output = TBool;
    unsafe fn temporal_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let d = other;
        meos!(tge_tfloat_float(receiver, d))
    }
}

impl TemporalGreaterEqual<TFloat> for &'_ f64 {
    type Output = TBool;
    unsafe fn temporal_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let d = *other;
        meos!(tge_tfloat_float(receiver, d))
    }
}

impl TemporalGreaterEqual<TFloat> for &'_ TFloat {
    type Output = Option<TBool>;
    unsafe fn temporal_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tge_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalGreaterEqual<TFloat> for &'_ TFloatInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tge_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalGreaterEqual<TFloat> for &'_ TFloatSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tge_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalGreaterEqual<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_greater_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tge_temporal_temporal(receiver, temp2.inner()))
    }
}

/// The operand types `temporal_greater_than` takes, each with its own answer.
pub trait TemporalGreaterThan<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `temporal_greater_than` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn temporal_greater_than_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl TemporalGreaterThan<TText> for &'_ str {
    type Output = TBool;
    unsafe fn temporal_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let txt = other;
        meos!(tgt_ttext_text(receiver, txt))
    }
}

impl TemporalGreaterThan<TText> for &'_ TText {
    type Output = Option<TBool>;
    unsafe fn temporal_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tgt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalGreaterThan<TText> for &'_ TTextInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tgt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalGreaterThan<TText> for &'_ TTextSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tgt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalGreaterThan<TText> for &'_ TTextSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tgt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalGreaterThan<TInt> for i32 {
    type Output = TBool;
    unsafe fn temporal_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let i = other;
        meos!(tgt_tint_int(receiver, i))
    }
}

impl TemporalGreaterThan<TInt> for &'_ i32 {
    type Output = TBool;
    unsafe fn temporal_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let i = *other;
        meos!(tgt_tint_int(receiver, i))
    }
}

impl TemporalGreaterThan<TInt> for &'_ TInt {
    type Output = Option<TBool>;
    unsafe fn temporal_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tgt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalGreaterThan<TInt> for &'_ TIntInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tgt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalGreaterThan<TInt> for &'_ TIntSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tgt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalGreaterThan<TInt> for &'_ TIntSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tgt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalGreaterThan<TFloat> for f64 {
    type Output = TBool;
    unsafe fn temporal_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let d = other;
        meos!(tgt_tfloat_float(receiver, d))
    }
}

impl TemporalGreaterThan<TFloat> for &'_ f64 {
    type Output = TBool;
    unsafe fn temporal_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let d = *other;
        meos!(tgt_tfloat_float(receiver, d))
    }
}

impl TemporalGreaterThan<TFloat> for &'_ TFloat {
    type Output = Option<TBool>;
    unsafe fn temporal_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tgt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalGreaterThan<TFloat> for &'_ TFloatInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tgt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalGreaterThan<TFloat> for &'_ TFloatSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tgt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalGreaterThan<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_greater_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tgt_temporal_temporal(receiver, temp2.inner()))
    }
}

/// The operand types `temporal_intersects` takes, each with its own answer.
pub trait TemporalIntersects<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `temporal_intersects` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn temporal_intersects_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

#[cfg(feature = "geos")]
impl TemporalIntersects<TGeomPoint> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn temporal_intersects_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let gs = other;
        meos!(tintersects_tgeo_geo(receiver, crate::call::Geometry(gs)))
    }
}

#[cfg(feature = "geos")]
impl TemporalIntersects<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<TBool>;
    unsafe fn temporal_intersects_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalIntersects<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_intersects_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalIntersects<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_intersects_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalIntersects<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_intersects_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalIntersects<TGeogPoint> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn temporal_intersects_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let gs = other;
        meos!(tintersects_tgeo_geo(receiver, crate::call::Geography(gs)))
    }
}

#[cfg(feature = "geos")]
impl TemporalIntersects<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<TBool>;
    unsafe fn temporal_intersects_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalIntersects<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_intersects_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalIntersects<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_intersects_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalIntersects<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_intersects_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalIntersects<TGeometry> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn temporal_intersects_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let gs = other;
        meos!(tintersects_tgeo_geo(receiver, crate::call::Geometry(gs)))
    }
}

#[cfg(feature = "geos")]
impl TemporalIntersects<TGeometry> for &'_ TGeometry {
    type Output = Option<TBool>;
    unsafe fn temporal_intersects_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalIntersects<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_intersects_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalIntersects<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<TBool>;
    unsafe fn temporal_intersects_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalIntersects<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_intersects_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalIntersects<TGeography> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn temporal_intersects_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let gs = other;
        meos!(tintersects_tgeo_geo(receiver, crate::call::Geography(gs)))
    }
}

#[cfg(feature = "geos")]
impl TemporalIntersects<TGeography> for &'_ TGeography {
    type Output = Option<TBool>;
    unsafe fn temporal_intersects_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalIntersects<TGeography> for &'_ TGeographyInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_intersects_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalIntersects<TGeography> for &'_ TGeographySequence {
    type Output = Option<TBool>;
    unsafe fn temporal_intersects_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalIntersects<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_intersects_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tintersects_tgeo_tgeo(receiver, temp2.inner()))
    }
}

/// The operand types `temporal_less_equal` takes, each with its own answer.
pub trait TemporalLessEqual<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `temporal_less_equal` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn temporal_less_equal_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl TemporalLessEqual<TText> for &'_ str {
    type Output = TBool;
    unsafe fn temporal_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let txt = other;
        meos!(tle_ttext_text(receiver, txt))
    }
}

impl TemporalLessEqual<TText> for &'_ TText {
    type Output = Option<TBool>;
    unsafe fn temporal_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tle_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalLessEqual<TText> for &'_ TTextInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tle_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalLessEqual<TText> for &'_ TTextSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tle_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalLessEqual<TText> for &'_ TTextSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tle_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalLessEqual<TInt> for i32 {
    type Output = TBool;
    unsafe fn temporal_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let i = other;
        meos!(tle_tint_int(receiver, i))
    }
}

impl TemporalLessEqual<TInt> for &'_ i32 {
    type Output = TBool;
    unsafe fn temporal_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let i = *other;
        meos!(tle_tint_int(receiver, i))
    }
}

impl TemporalLessEqual<TInt> for &'_ TInt {
    type Output = Option<TBool>;
    unsafe fn temporal_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tle_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalLessEqual<TInt> for &'_ TIntInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tle_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalLessEqual<TInt> for &'_ TIntSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tle_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalLessEqual<TInt> for &'_ TIntSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tle_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalLessEqual<TFloat> for f64 {
    type Output = TBool;
    unsafe fn temporal_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let d = other;
        meos!(tle_tfloat_float(receiver, d))
    }
}

impl TemporalLessEqual<TFloat> for &'_ f64 {
    type Output = TBool;
    unsafe fn temporal_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let d = *other;
        meos!(tle_tfloat_float(receiver, d))
    }
}

impl TemporalLessEqual<TFloat> for &'_ TFloat {
    type Output = Option<TBool>;
    unsafe fn temporal_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tle_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalLessEqual<TFloat> for &'_ TFloatInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tle_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalLessEqual<TFloat> for &'_ TFloatSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tle_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalLessEqual<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_less_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tle_temporal_temporal(receiver, temp2.inner()))
    }
}

/// The operand types `temporal_less_than` takes, each with its own answer.
pub trait TemporalLessThan<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `temporal_less_than` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn temporal_less_than_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl TemporalLessThan<TText> for &'_ str {
    type Output = TBool;
    unsafe fn temporal_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let txt = other;
        meos!(tlt_ttext_text(receiver, txt))
    }
}

impl TemporalLessThan<TText> for &'_ TText {
    type Output = Option<TBool>;
    unsafe fn temporal_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tlt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalLessThan<TText> for &'_ TTextInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tlt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalLessThan<TText> for &'_ TTextSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tlt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalLessThan<TText> for &'_ TTextSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tlt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalLessThan<TInt> for i32 {
    type Output = TBool;
    unsafe fn temporal_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let i = other;
        meos!(tlt_tint_int(receiver, i))
    }
}

impl TemporalLessThan<TInt> for &'_ i32 {
    type Output = TBool;
    unsafe fn temporal_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let i = *other;
        meos!(tlt_tint_int(receiver, i))
    }
}

impl TemporalLessThan<TInt> for &'_ TInt {
    type Output = Option<TBool>;
    unsafe fn temporal_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tlt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalLessThan<TInt> for &'_ TIntInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tlt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalLessThan<TInt> for &'_ TIntSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tlt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalLessThan<TInt> for &'_ TIntSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tlt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalLessThan<TFloat> for f64 {
    type Output = TBool;
    unsafe fn temporal_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let d = other;
        meos!(tlt_tfloat_float(receiver, d))
    }
}

impl TemporalLessThan<TFloat> for &'_ f64 {
    type Output = TBool;
    unsafe fn temporal_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let d = *other;
        meos!(tlt_tfloat_float(receiver, d))
    }
}

impl TemporalLessThan<TFloat> for &'_ TFloat {
    type Output = Option<TBool>;
    unsafe fn temporal_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tlt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalLessThan<TFloat> for &'_ TFloatInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tlt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalLessThan<TFloat> for &'_ TFloatSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tlt_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalLessThan<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_less_than_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tlt_temporal_temporal(receiver, temp2.inner()))
    }
}

/// The operand types `temporal_not_equal` takes, each with its own answer.
pub trait TemporalNotEqual<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `temporal_not_equal` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn temporal_not_equal_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl TemporalNotEqual<TBool> for bool {
    type Output = TBool;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let b = other;
        meos!(tne_tbool_bool(receiver, b))
    }
}

impl TemporalNotEqual<TBool> for &'_ bool {
    type Output = TBool;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let b = *other;
        meos!(tne_tbool_bool(receiver, b))
    }
}

impl TemporalNotEqual<TBool> for &'_ TBool {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalNotEqual<TBool> for &'_ TBoolInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalNotEqual<TBool> for &'_ TBoolSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalNotEqual<TBool> for &'_ TBoolSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalNotEqual<TText> for &'_ str {
    type Output = TBool;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let txt = other;
        meos!(tne_ttext_text(receiver, txt))
    }
}

impl TemporalNotEqual<TText> for &'_ TText {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalNotEqual<TText> for &'_ TTextInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalNotEqual<TText> for &'_ TTextSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalNotEqual<TText> for &'_ TTextSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalNotEqual<TInt> for i32 {
    type Output = TBool;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let i = other;
        meos!(tne_tint_int(receiver, i))
    }
}

impl TemporalNotEqual<TInt> for &'_ i32 {
    type Output = TBool;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let i = *other;
        meos!(tne_tint_int(receiver, i))
    }
}

impl TemporalNotEqual<TInt> for &'_ TInt {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalNotEqual<TInt> for &'_ TIntInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalNotEqual<TInt> for &'_ TIntSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalNotEqual<TInt> for &'_ TIntSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalNotEqual<TFloat> for f64 {
    type Output = TBool;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let d = other;
        meos!(tne_tfloat_float(receiver, d))
    }
}

impl TemporalNotEqual<TFloat> for &'_ f64 {
    type Output = TBool;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let d = *other;
        meos!(tne_tfloat_float(receiver, d))
    }
}

impl TemporalNotEqual<TFloat> for &'_ TFloat {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalNotEqual<TFloat> for &'_ TFloatInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalNotEqual<TFloat> for &'_ TFloatSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

impl TemporalNotEqual<TFloat> for &'_ TFloatSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalNotEqual<TGeomPoint> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let gs = other;
        meos!(tne_tgeo_geo(receiver, crate::call::Geometry(gs)))
    }
}

#[cfg(feature = "geos")]
impl TemporalNotEqual<TGeomPoint> for &'_ TGeomPoint {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalNotEqual<TGeomPoint> for &'_ TGeomPointInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalNotEqual<TGeomPoint> for &'_ TGeomPointSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalNotEqual<TGeomPoint> for &'_ TGeomPointSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalNotEqual<TGeogPoint> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let gs = other;
        meos!(tne_tgeo_geo(receiver, crate::call::Geography(gs)))
    }
}

#[cfg(feature = "geos")]
impl TemporalNotEqual<TGeogPoint> for &'_ TGeogPoint {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalNotEqual<TGeogPoint> for &'_ TGeogPointInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalNotEqual<TGeogPoint> for &'_ TGeogPointSequence {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalNotEqual<TGeogPoint> for &'_ TGeogPointSequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalNotEqual<TGeometry> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let gs = other;
        meos!(tne_tgeo_geo(receiver, crate::call::Geometry(gs)))
    }
}

#[cfg(feature = "geos")]
impl TemporalNotEqual<TGeometry> for &'_ TGeometry {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalNotEqual<TGeometry> for &'_ TGeometryInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalNotEqual<TGeometry> for &'_ TGeometrySequence {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalNotEqual<TGeometry> for &'_ TGeometrySequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalNotEqual<TGeography> for &'_ geos::Geometry {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let gs = other;
        meos!(tne_tgeo_geo(receiver, crate::call::Geography(gs)))
    }
}

#[cfg(feature = "geos")]
impl TemporalNotEqual<TGeography> for &'_ TGeography {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalNotEqual<TGeography> for &'_ TGeographyInstant {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalNotEqual<TGeography> for &'_ TGeographySequence {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

#[cfg(feature = "geos")]
impl TemporalNotEqual<TGeography> for &'_ TGeographySequenceSet {
    type Output = Option<TBool>;
    unsafe fn temporal_not_equal_of(
        receiver: *const meos_sys::Temporal,
        other: Self,
    ) -> Self::Output {
        let temp2 = other;
        meos!(tne_temporal_temporal(receiver, temp2.inner()))
    }
}

/// The operand types `union` takes, each with its own answer.
pub trait Union<R: Class> {
    /// The answer of the operation for this operand type.
    type Output;
    /// `union` of the value `receiver` points to and `other`.
    ///
    /// # Safety
    /// `receiver` points to a live value of the class `R`.
    unsafe fn union_of(receiver: R::Ptr, other: Self) -> Self::Output;
}

impl Union<BigIntSet> for i64 {
    type Output = Option<BigIntSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        meos!(union_set_bigint(receiver, i))
    }
}

impl Union<BigIntSet> for &'_ i64 {
    type Output = Option<BigIntSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        meos!(union_set_bigint(receiver, i))
    }
}

impl Union<BigIntSet> for &'_ BigIntSet {
    type Output = Option<BigIntSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(union_set_set(receiver, s2.inner()))
    }
}

impl Union<BigIntSet> for &'_ BigIntSpan {
    type Output = Option<BigIntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        meos!(union_set_span(receiver, s.inner()))
    }
}

impl Union<BigIntSet> for &'_ BigIntSpanSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        meos!(union_set_spanset(receiver, ss.inner()))
    }
}

impl Union<DateSet> for NaiveDate {
    type Output = Option<DateSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        meos!(union_set_date(receiver, d))
    }
}

impl Union<DateSet> for &'_ NaiveDate {
    type Output = Option<DateSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        meos!(union_set_date(receiver, d))
    }
}

impl Union<DateSet> for &'_ DateSet {
    type Output = Option<DateSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(union_set_set(receiver, s2.inner()))
    }
}

impl Union<DateSet> for &'_ DateSpan {
    type Output = Option<DateSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        meos!(union_set_span(receiver, s.inner()))
    }
}

impl Union<DateSet> for &'_ DateSpanSet {
    type Output = Option<DateSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        meos!(union_set_spanset(receiver, ss.inner()))
    }
}

impl Union<FloatSet> for f64 {
    type Output = Option<FloatSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        meos!(union_set_float(receiver, d))
    }
}

impl Union<FloatSet> for &'_ f64 {
    type Output = Option<FloatSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        meos!(union_set_float(receiver, d))
    }
}

impl Union<FloatSet> for &'_ FloatSet {
    type Output = Option<FloatSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(union_set_set(receiver, s2.inner()))
    }
}

impl Union<FloatSet> for &'_ FloatSpan {
    type Output = Option<FloatSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        meos!(union_set_span(receiver, s.inner()))
    }
}

impl Union<FloatSet> for &'_ FloatSpanSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        meos!(union_set_spanset(receiver, ss.inner()))
    }
}

impl Union<IntSet> for i32 {
    type Output = Option<IntSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        meos!(union_set_int(receiver, i))
    }
}

impl Union<IntSet> for &'_ i32 {
    type Output = Option<IntSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        meos!(union_set_int(receiver, i))
    }
}

impl Union<IntSet> for &'_ IntSet {
    type Output = Option<IntSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(union_set_set(receiver, s2.inner()))
    }
}

impl Union<IntSet> for &'_ IntSpan {
    type Output = Option<IntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        meos!(union_set_span(receiver, s.inner()))
    }
}

impl Union<IntSet> for &'_ IntSpanSet {
    type Output = Option<IntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        meos!(union_set_spanset(receiver, ss.inner()))
    }
}

impl Union<TextSet> for &'_ str {
    type Output = Option<TextSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let txt = other;
        meos!(union_set_text(receiver, txt))
    }
}

impl Union<TextSet> for &'_ TextSet {
    type Output = Option<TextSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(union_set_set(receiver, s2.inner()))
    }
}

impl Union<TsTzSet> for DateTime<Utc> {
    type Output = Option<TsTzSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = other;
        meos!(union_set_timestamptz(receiver, t))
    }
}

impl Union<TsTzSet> for &'_ DateTime<Utc> {
    type Output = Option<TsTzSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = *other;
        meos!(union_set_timestamptz(receiver, t))
    }
}

impl Union<TsTzSet> for &'_ TsTzSet {
    type Output = Option<TsTzSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        meos!(union_set_set(receiver, s2.inner()))
    }
}

impl Union<TsTzSet> for &'_ TsTzSpan {
    type Output = Option<TsTzSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        meos!(union_set_span(receiver, s.inner()))
    }
}

impl Union<TsTzSet> for &'_ TsTzSpanSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        meos!(union_set_spanset(receiver, ss.inner()))
    }
}

impl Union<BigIntSpan> for i64 {
    type Output = BigIntSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        meos!(union_span_bigint(receiver, i))
    }
}

impl Union<BigIntSpan> for &'_ i64 {
    type Output = BigIntSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        meos!(union_span_bigint(receiver, i))
    }
}

impl Union<BigIntSpan> for &'_ BigIntSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        meos!(union_span_set(receiver, set.inner()))
    }
}

impl Union<BigIntSpan> for &'_ BigIntSpan {
    type Output = BigIntSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(union_span_span(receiver, s2.inner()))
    }
}

impl Union<BigIntSpan> for &'_ BigIntSpanSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(union_span_spanset(receiver, ss.inner()))
    }
}

impl Union<DateSpan> for NaiveDate {
    type Output = DateSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        meos!(union_span_date(receiver, d))
    }
}

impl Union<DateSpan> for &'_ NaiveDate {
    type Output = DateSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        meos!(union_span_date(receiver, d))
    }
}

impl Union<DateSpan> for &'_ DateSet {
    type Output = Option<DateSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        meos!(union_span_set(receiver, set.inner()))
    }
}

impl Union<DateSpan> for &'_ DateSpan {
    type Output = DateSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(union_span_span(receiver, s2.inner()))
    }
}

impl Union<DateSpan> for &'_ DateSpanSet {
    type Output = Option<DateSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(union_span_spanset(receiver, ss.inner()))
    }
}

impl Union<FloatSpan> for f64 {
    type Output = FloatSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        meos!(union_span_float(receiver, d))
    }
}

impl Union<FloatSpan> for &'_ f64 {
    type Output = FloatSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        meos!(union_span_float(receiver, d))
    }
}

impl Union<FloatSpan> for &'_ FloatSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        meos!(union_span_set(receiver, set.inner()))
    }
}

impl Union<FloatSpan> for &'_ FloatSpan {
    type Output = FloatSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(union_span_span(receiver, s2.inner()))
    }
}

impl Union<FloatSpan> for &'_ FloatSpanSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(union_span_spanset(receiver, ss.inner()))
    }
}

impl Union<IntSpan> for i32 {
    type Output = IntSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        meos!(union_span_int(receiver, i))
    }
}

impl Union<IntSpan> for &'_ i32 {
    type Output = IntSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        meos!(union_span_int(receiver, i))
    }
}

impl Union<IntSpan> for &'_ IntSet {
    type Output = Option<IntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        meos!(union_span_set(receiver, set.inner()))
    }
}

impl Union<IntSpan> for &'_ IntSpan {
    type Output = IntSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(union_span_span(receiver, s2.inner()))
    }
}

impl Union<IntSpan> for &'_ IntSpanSet {
    type Output = Option<IntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(union_span_spanset(receiver, ss.inner()))
    }
}

impl Union<TsTzSpan> for DateTime<Utc> {
    type Output = TsTzSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = other;
        meos!(union_span_timestamptz(receiver, t))
    }
}

impl Union<TsTzSpan> for &'_ DateTime<Utc> {
    type Output = TsTzSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = *other;
        meos!(union_span_timestamptz(receiver, t))
    }
}

impl Union<TsTzSpan> for &'_ TsTzSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        meos!(union_span_set(receiver, set.inner()))
    }
}

impl Union<TsTzSpan> for &'_ TsTzSpan {
    type Output = TsTzSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        meos!(union_span_span(receiver, s2.inner()))
    }
}

impl Union<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        meos!(union_span_spanset(receiver, ss.inner()))
    }
}

impl Union<BigIntSpanSet> for i64 {
    type Output = Option<BigIntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        meos!(union_spanset_bigint(receiver, i))
    }
}

impl Union<BigIntSpanSet> for &'_ i64 {
    type Output = Option<BigIntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        meos!(union_spanset_bigint(receiver, i))
    }
}

impl Union<BigIntSpanSet> for &'_ BigIntSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        meos!(union_spanset_set(receiver, set.inner()))
    }
}

impl Union<BigIntSpanSet> for &'_ BigIntSpan {
    type Output = Option<BigIntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(union_spanset_span(receiver, s.inner()))
    }
}

impl Union<BigIntSpanSet> for &'_ BigIntSpanSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(union_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Union<DateSpanSet> for NaiveDate {
    type Output = Option<DateSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        meos!(union_spanset_date(receiver, d))
    }
}

impl Union<DateSpanSet> for &'_ NaiveDate {
    type Output = Option<DateSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        meos!(union_spanset_date(receiver, d))
    }
}

impl Union<DateSpanSet> for &'_ DateSet {
    type Output = Option<DateSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        meos!(union_spanset_set(receiver, set.inner()))
    }
}

impl Union<DateSpanSet> for &'_ DateSpan {
    type Output = Option<DateSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(union_spanset_span(receiver, s.inner()))
    }
}

impl Union<DateSpanSet> for &'_ DateSpanSet {
    type Output = Option<DateSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(union_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Union<FloatSpanSet> for f64 {
    type Output = Option<FloatSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        meos!(union_spanset_float(receiver, d))
    }
}

impl Union<FloatSpanSet> for &'_ f64 {
    type Output = Option<FloatSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        meos!(union_spanset_float(receiver, d))
    }
}

impl Union<FloatSpanSet> for &'_ FloatSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        meos!(union_spanset_set(receiver, set.inner()))
    }
}

impl Union<FloatSpanSet> for &'_ FloatSpan {
    type Output = Option<FloatSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(union_spanset_span(receiver, s.inner()))
    }
}

impl Union<FloatSpanSet> for &'_ FloatSpanSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(union_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Union<IntSpanSet> for i32 {
    type Output = Option<IntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        meos!(union_spanset_int(receiver, i))
    }
}

impl Union<IntSpanSet> for &'_ i32 {
    type Output = Option<IntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        meos!(union_spanset_int(receiver, i))
    }
}

impl Union<IntSpanSet> for &'_ IntSet {
    type Output = Option<IntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        meos!(union_spanset_set(receiver, set.inner()))
    }
}

impl Union<IntSpanSet> for &'_ IntSpan {
    type Output = Option<IntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(union_spanset_span(receiver, s.inner()))
    }
}

impl Union<IntSpanSet> for &'_ IntSpanSet {
    type Output = Option<IntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(union_spanset_spanset(receiver, ss2.inner()))
    }
}

impl Union<TsTzSpanSet> for DateTime<Utc> {
    type Output = Option<TsTzSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = other;
        meos!(union_spanset_timestamptz(receiver, t))
    }
}

impl Union<TsTzSpanSet> for &'_ DateTime<Utc> {
    type Output = Option<TsTzSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = *other;
        meos!(union_spanset_timestamptz(receiver, t))
    }
}

impl Union<TsTzSpanSet> for &'_ TsTzSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        meos!(union_spanset_set(receiver, set.inner()))
    }
}

impl Union<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = Option<TsTzSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        meos!(union_spanset_span(receiver, s.inner()))
    }
}

impl Union<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        meos!(union_spanset_spanset(receiver, ss2.inner()))
    }
}
