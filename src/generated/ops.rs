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

impl Class for TBox {
    type Ptr = *const meos_sys::TBox;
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
        unsafe { meos_call!(meos_sys::adjacent_span_bigint(receiver, i)) }
    }
}

impl Adjacent<BigIntSpan> for &'_ i64 {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::adjacent_span_bigint(receiver, i)) }
    }
}

impl Adjacent<BigIntSpan> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::adjacent_span_span(receiver, s2.inner())) }
    }
}

impl Adjacent<BigIntSpan> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::adjacent_span_spanset(receiver, ss.inner())) }
    }
}

impl Adjacent<DateSpan> for NaiveDate {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        unsafe {
            meos_call!(meos_sys::adjacent_span_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Adjacent<DateSpan> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        unsafe {
            meos_call!(meos_sys::adjacent_span_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Adjacent<DateSpan> for &'_ DateSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::adjacent_span_span(receiver, s2.inner())) }
    }
}

impl Adjacent<DateSpan> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::adjacent_span_spanset(receiver, ss.inner())) }
    }
}

impl Adjacent<FloatSpan> for f64 {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        unsafe { meos_call!(meos_sys::adjacent_span_float(receiver, d)) }
    }
}

impl Adjacent<FloatSpan> for &'_ f64 {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        unsafe { meos_call!(meos_sys::adjacent_span_float(receiver, d)) }
    }
}

impl Adjacent<FloatSpan> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::adjacent_span_span(receiver, s2.inner())) }
    }
}

impl Adjacent<FloatSpan> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::adjacent_span_spanset(receiver, ss.inner())) }
    }
}

impl Adjacent<IntSpan> for i32 {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::adjacent_span_int(receiver, i)) }
    }
}

impl Adjacent<IntSpan> for &'_ i32 {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::adjacent_span_int(receiver, i)) }
    }
}

impl Adjacent<IntSpan> for &'_ IntSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::adjacent_span_span(receiver, s2.inner())) }
    }
}

impl Adjacent<IntSpan> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::adjacent_span_spanset(receiver, ss.inner())) }
    }
}

impl Adjacent<TsTzSpan> for DateTime<Utc> {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = other;
        unsafe {
            meos_call!(meos_sys::adjacent_span_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Adjacent<TsTzSpan> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = *other;
        unsafe {
            meos_call!(meos_sys::adjacent_span_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Adjacent<TsTzSpan> for &'_ TBox {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::adjacent_tstzspan_tbox(receiver, bbox.inner())) }
    }
}

impl Adjacent<TsTzSpan> for &'_ STBox {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::adjacent_tstzspan_stbox(receiver, bbox.inner())) }
    }
}

impl Adjacent<TsTzSpan> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::adjacent_span_span(receiver, s2.inner())) }
    }
}

impl Adjacent<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::adjacent_span_spanset(receiver, ss.inner())) }
    }
}

impl Adjacent<BigIntSpanSet> for i64 {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::adjacent_spanset_bigint(receiver, i)) }
    }
}

impl Adjacent<BigIntSpanSet> for &'_ i64 {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::adjacent_spanset_bigint(receiver, i)) }
    }
}

impl Adjacent<BigIntSpanSet> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::adjacent_spanset_span(receiver, s.inner())) }
    }
}

impl Adjacent<BigIntSpanSet> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::adjacent_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Adjacent<DateSpanSet> for NaiveDate {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        unsafe {
            meos_call!(meos_sys::adjacent_spanset_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Adjacent<DateSpanSet> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        unsafe {
            meos_call!(meos_sys::adjacent_spanset_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Adjacent<DateSpanSet> for &'_ DateSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::adjacent_spanset_span(receiver, s.inner())) }
    }
}

impl Adjacent<DateSpanSet> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::adjacent_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Adjacent<FloatSpanSet> for f64 {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        unsafe { meos_call!(meos_sys::adjacent_spanset_float(receiver, d)) }
    }
}

impl Adjacent<FloatSpanSet> for &'_ f64 {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        unsafe { meos_call!(meos_sys::adjacent_spanset_float(receiver, d)) }
    }
}

impl Adjacent<FloatSpanSet> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::adjacent_spanset_span(receiver, s.inner())) }
    }
}

impl Adjacent<FloatSpanSet> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::adjacent_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Adjacent<IntSpanSet> for i32 {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::adjacent_spanset_int(receiver, i)) }
    }
}

impl Adjacent<IntSpanSet> for &'_ i32 {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::adjacent_spanset_int(receiver, i)) }
    }
}

impl Adjacent<IntSpanSet> for &'_ IntSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::adjacent_spanset_span(receiver, s.inner())) }
    }
}

impl Adjacent<IntSpanSet> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::adjacent_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Adjacent<TsTzSpanSet> for DateTime<Utc> {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = other;
        unsafe {
            meos_call!(meos_sys::adjacent_spanset_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Adjacent<TsTzSpanSet> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = *other;
        unsafe {
            meos_call!(meos_sys::adjacent_spanset_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Adjacent<TsTzSpanSet> for &'_ TBox {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::adjacent_tstzspanset_tbox(receiver, bbox.inner())) }
    }
}

impl Adjacent<TsTzSpanSet> for &'_ STBox {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::adjacent_tstzspanset_stbox(receiver, bbox.inner())) }
    }
}

impl Adjacent<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::adjacent_spanset_span(receiver, s.inner())) }
    }
}

impl Adjacent<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::adjacent_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Adjacent<STBox> for &'_ STBox {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let box2 = other;
        unsafe { meos_call!(meos_sys::adjacent_stbox_stbox(receiver, box2.inner())) }
    }
}

impl Adjacent<STBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::adjacent_stbox_tstzspan(receiver, s.inner())) }
    }
}

impl Adjacent<STBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::adjacent_stbox_tstzspanset(receiver, ss.inner())) }
    }
}

impl Adjacent<TBox> for &'_ TBox {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let box2 = other;
        unsafe { meos_call!(meos_sys::adjacent_tbox_tbox(receiver, box2.inner())) }
    }
}

impl Adjacent<TBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::adjacent_tbox_tstzspan(receiver, s.inner())) }
    }
}

impl Adjacent<TBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn adjacent_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::adjacent_tbox_tstzspanset(receiver, ss.inner())) }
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
        unsafe {
            meos_call!(meos_sys::after_set_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl After<DateSet> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        unsafe {
            meos_call!(meos_sys::after_set_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl After<DateSet> for &'_ DateSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::right_set_set(receiver, s2.inner())) }
    }
}

impl After<TsTzSet> for DateTime<Utc> {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = other;
        unsafe {
            meos_call!(meos_sys::after_set_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl After<TsTzSet> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = *other;
        unsafe {
            meos_call!(meos_sys::after_set_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl After<TsTzSet> for &'_ TsTzSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::right_set_set(receiver, s2.inner())) }
    }
}

impl After<DateSpan> for NaiveDate {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        unsafe {
            meos_call!(meos_sys::after_span_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl After<DateSpan> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        unsafe {
            meos_call!(meos_sys::after_span_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl After<DateSpan> for &'_ DateSpan {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::right_span_span(receiver, s2.inner())) }
    }
}

impl After<DateSpan> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::right_span_spanset(receiver, ss.inner())) }
    }
}

impl After<TsTzSpan> for DateTime<Utc> {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = other;
        unsafe {
            meos_call!(meos_sys::after_span_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl After<TsTzSpan> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = *other;
        unsafe {
            meos_call!(meos_sys::after_span_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl After<TsTzSpan> for &'_ TBox {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::after_tstzspan_tbox(receiver, bbox.inner())) }
    }
}

impl After<TsTzSpan> for &'_ STBox {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::after_tstzspan_stbox(receiver, bbox.inner())) }
    }
}

impl After<TsTzSpan> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::right_span_span(receiver, s2.inner())) }
    }
}

impl After<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::right_span_spanset(receiver, ss.inner())) }
    }
}

impl After<DateSpanSet> for NaiveDate {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        unsafe {
            meos_call!(meos_sys::after_spanset_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl After<DateSpanSet> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        unsafe {
            meos_call!(meos_sys::after_spanset_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl After<DateSpanSet> for &'_ DateSpan {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::right_spanset_span(receiver, s.inner())) }
    }
}

impl After<DateSpanSet> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::right_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl After<TsTzSpanSet> for DateTime<Utc> {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = other;
        unsafe {
            meos_call!(meos_sys::after_spanset_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl After<TsTzSpanSet> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = *other;
        unsafe {
            meos_call!(meos_sys::after_spanset_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl After<TsTzSpanSet> for &'_ TBox {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::after_tstzspanset_tbox(receiver, bbox.inner())) }
    }
}

impl After<TsTzSpanSet> for &'_ STBox {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::after_tstzspanset_stbox(receiver, bbox.inner())) }
    }
}

impl After<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::right_spanset_span(receiver, s.inner())) }
    }
}

impl After<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::right_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl After<STBox> for &'_ STBox {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let box2 = other;
        unsafe { meos_call!(meos_sys::after_stbox_stbox(receiver, box2.inner())) }
    }
}

impl After<STBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::after_stbox_tstzspan(receiver, s.inner())) }
    }
}

impl After<STBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::after_stbox_tstzspanset(receiver, ss.inner())) }
    }
}

impl After<TBox> for &'_ TBox {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let box2 = other;
        unsafe { meos_call!(meos_sys::after_tbox_tbox(receiver, box2.inner())) }
    }
}

impl After<TBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::after_tbox_tstzspan(receiver, s.inner())) }
    }
}

impl After<TBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn after_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::after_tbox_tstzspanset(receiver, ss.inner())) }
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
        unsafe {
            meos_call!(meos_sys::before_set_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Before<DateSet> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        unsafe {
            meos_call!(meos_sys::before_set_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Before<DateSet> for &'_ DateSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::left_set_set(receiver, s2.inner())) }
    }
}

impl Before<TsTzSet> for DateTime<Utc> {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = other;
        unsafe {
            meos_call!(meos_sys::before_set_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Before<TsTzSet> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = *other;
        unsafe {
            meos_call!(meos_sys::before_set_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Before<TsTzSet> for &'_ TsTzSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::left_set_set(receiver, s2.inner())) }
    }
}

impl Before<DateSpan> for NaiveDate {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        unsafe {
            meos_call!(meos_sys::before_span_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Before<DateSpan> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        unsafe {
            meos_call!(meos_sys::before_span_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Before<DateSpan> for &'_ DateSpan {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::left_span_span(receiver, s2.inner())) }
    }
}

impl Before<DateSpan> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::left_span_spanset(receiver, ss.inner())) }
    }
}

impl Before<TsTzSpan> for DateTime<Utc> {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = other;
        unsafe {
            meos_call!(meos_sys::before_span_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Before<TsTzSpan> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = *other;
        unsafe {
            meos_call!(meos_sys::before_span_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Before<TsTzSpan> for &'_ TBox {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::before_tstzspan_tbox(receiver, bbox.inner())) }
    }
}

impl Before<TsTzSpan> for &'_ STBox {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::before_tstzspan_stbox(receiver, bbox.inner())) }
    }
}

impl Before<TsTzSpan> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::left_span_span(receiver, s2.inner())) }
    }
}

impl Before<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::left_span_spanset(receiver, ss.inner())) }
    }
}

impl Before<DateSpanSet> for NaiveDate {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        unsafe {
            meos_call!(meos_sys::before_spanset_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Before<DateSpanSet> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        unsafe {
            meos_call!(meos_sys::before_spanset_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Before<DateSpanSet> for &'_ DateSpan {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::left_spanset_span(receiver, s.inner())) }
    }
}

impl Before<DateSpanSet> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::left_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Before<TsTzSpanSet> for DateTime<Utc> {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = other;
        unsafe {
            meos_call!(meos_sys::before_spanset_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Before<TsTzSpanSet> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = *other;
        unsafe {
            meos_call!(meos_sys::before_spanset_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Before<TsTzSpanSet> for &'_ TBox {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::before_tstzspanset_tbox(receiver, bbox.inner())) }
    }
}

impl Before<TsTzSpanSet> for &'_ STBox {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::before_tstzspanset_stbox(receiver, bbox.inner())) }
    }
}

impl Before<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::left_spanset_span(receiver, s.inner())) }
    }
}

impl Before<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::left_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Before<STBox> for &'_ STBox {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let box2 = other;
        unsafe { meos_call!(meos_sys::before_stbox_stbox(receiver, box2.inner())) }
    }
}

impl Before<STBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::before_stbox_tstzspan(receiver, s.inner())) }
    }
}

impl Before<STBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::before_stbox_tstzspanset(receiver, ss.inner())) }
    }
}

impl Before<TBox> for &'_ TBox {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let box2 = other;
        unsafe { meos_call!(meos_sys::before_tbox_tbox(receiver, box2.inner())) }
    }
}

impl Before<TBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::before_tbox_tstzspan(receiver, s.inner())) }
    }
}

impl Before<TBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn before_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::before_tbox_tstzspanset(receiver, ss.inner())) }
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
        unsafe { meos_call!(meos_sys::contained_span_span(receiver, s2.inner())) }
    }
}

impl Contained<BigIntSpan> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::contained_span_spanset(receiver, ss.inner())) }
    }
}

impl Contained<DateSpan> for &'_ DateSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::contained_span_span(receiver, s2.inner())) }
    }
}

impl Contained<DateSpan> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::contained_span_spanset(receiver, ss.inner())) }
    }
}

impl Contained<FloatSpan> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::contained_span_span(receiver, s2.inner())) }
    }
}

impl Contained<FloatSpan> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::contained_span_spanset(receiver, ss.inner())) }
    }
}

impl Contained<IntSpan> for &'_ IntSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::contained_span_span(receiver, s2.inner())) }
    }
}

impl Contained<IntSpan> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::contained_span_spanset(receiver, ss.inner())) }
    }
}

impl Contained<TsTzSpan> for &'_ TBox {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::contained_tstzspan_tbox(receiver, bbox.inner())) }
    }
}

impl Contained<TsTzSpan> for &'_ STBox {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::contained_tstzspan_stbox(receiver, bbox.inner())) }
    }
}

impl Contained<TsTzSpan> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::contained_span_span(receiver, s2.inner())) }
    }
}

impl Contained<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::contained_span_spanset(receiver, ss.inner())) }
    }
}

impl Contained<BigIntSpanSet> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::contained_spanset_span(receiver, s.inner())) }
    }
}

impl Contained<BigIntSpanSet> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::contained_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Contained<DateSpanSet> for &'_ DateSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::contained_spanset_span(receiver, s.inner())) }
    }
}

impl Contained<DateSpanSet> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::contained_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Contained<FloatSpanSet> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::contained_spanset_span(receiver, s.inner())) }
    }
}

impl Contained<FloatSpanSet> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::contained_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Contained<IntSpanSet> for &'_ IntSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::contained_spanset_span(receiver, s.inner())) }
    }
}

impl Contained<IntSpanSet> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::contained_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Contained<TsTzSpanSet> for &'_ TBox {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::contained_tstzspanset_tbox(receiver, bbox.inner())) }
    }
}

impl Contained<TsTzSpanSet> for &'_ STBox {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        unsafe {
            meos_call!(meos_sys::contained_tstzspanset_stbox(
                receiver,
                bbox.inner()
            ))
        }
    }
}

impl Contained<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::contained_spanset_span(receiver, s.inner())) }
    }
}

impl Contained<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::contained_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Contained<STBox> for &'_ STBox {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let box2 = other;
        unsafe { meos_call!(meos_sys::contained_stbox_stbox(receiver, box2.inner())) }
    }
}

impl Contained<STBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::contained_stbox_tstzspan(receiver, s.inner())) }
    }
}

impl Contained<STBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::contained_stbox_tstzspanset(receiver, ss.inner())) }
    }
}

impl Contained<TBox> for &'_ TBox {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let box2 = other;
        unsafe { meos_call!(meos_sys::contained_tbox_tbox(receiver, box2.inner())) }
    }
}

impl Contained<TBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::contained_tbox_tstzspan(receiver, s.inner())) }
    }
}

impl Contained<TBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn contained_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::contained_tbox_tstzspanset(receiver, ss.inner())) }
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
        unsafe { meos_call!(meos_sys::contains_set_bigint(receiver, i)) }
    }
}

impl Contains<BigIntSet> for &'_ i64 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::contains_set_bigint(receiver, i)) }
    }
}

impl Contains<BigIntSet> for &'_ BigIntSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::contains_set_set(receiver, s2.inner())) }
    }
}

impl Contains<DateSet> for NaiveDate {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        unsafe {
            meos_call!(meos_sys::contains_set_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Contains<DateSet> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        unsafe {
            meos_call!(meos_sys::contains_set_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Contains<DateSet> for &'_ DateSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::contains_set_set(receiver, s2.inner())) }
    }
}

impl Contains<FloatSet> for f64 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        unsafe { meos_call!(meos_sys::contains_set_float(receiver, d)) }
    }
}

impl Contains<FloatSet> for &'_ f64 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        unsafe { meos_call!(meos_sys::contains_set_float(receiver, d)) }
    }
}

impl Contains<FloatSet> for &'_ FloatSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::contains_set_set(receiver, s2.inner())) }
    }
}

impl Contains<IntSet> for i32 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::contains_set_int(receiver, i)) }
    }
}

impl Contains<IntSet> for &'_ i32 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::contains_set_int(receiver, i)) }
    }
}

impl Contains<IntSet> for &'_ IntSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::contains_set_set(receiver, s2.inner())) }
    }
}

impl Contains<TextSet> for &'_ str {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = other;
        let t = crate::utils::to_ctext(t);
        unsafe { meos_call!(meos_sys::contains_set_text(receiver, t.as_ptr())) }
    }
}

impl Contains<TextSet> for &'_ TextSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::contains_set_set(receiver, s2.inner())) }
    }
}

impl Contains<TsTzSet> for DateTime<Utc> {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = other;
        unsafe {
            meos_call!(meos_sys::contains_set_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Contains<TsTzSet> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = *other;
        unsafe {
            meos_call!(meos_sys::contains_set_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Contains<TsTzSet> for &'_ TsTzSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::contains_set_set(receiver, s2.inner())) }
    }
}

impl Contains<BigIntSpan> for i64 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::contains_span_bigint(receiver, i)) }
    }
}

impl Contains<BigIntSpan> for &'_ i64 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::contains_span_bigint(receiver, i)) }
    }
}

impl Contains<BigIntSpan> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::contains_span_span(receiver, s2.inner())) }
    }
}

impl Contains<BigIntSpan> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::contains_span_spanset(receiver, ss.inner())) }
    }
}

impl Contains<DateSpan> for NaiveDate {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        unsafe {
            meos_call!(meos_sys::contains_span_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Contains<DateSpan> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        unsafe {
            meos_call!(meos_sys::contains_span_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Contains<DateSpan> for &'_ DateSpan {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::contains_span_span(receiver, s2.inner())) }
    }
}

impl Contains<DateSpan> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::contains_span_spanset(receiver, ss.inner())) }
    }
}

impl Contains<FloatSpan> for f64 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        unsafe { meos_call!(meos_sys::contains_span_float(receiver, d)) }
    }
}

impl Contains<FloatSpan> for &'_ f64 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        unsafe { meos_call!(meos_sys::contains_span_float(receiver, d)) }
    }
}

impl Contains<FloatSpan> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::contains_span_span(receiver, s2.inner())) }
    }
}

impl Contains<FloatSpan> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::contains_span_spanset(receiver, ss.inner())) }
    }
}

impl Contains<IntSpan> for i32 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::contains_span_int(receiver, i)) }
    }
}

impl Contains<IntSpan> for &'_ i32 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::contains_span_int(receiver, i)) }
    }
}

impl Contains<IntSpan> for &'_ IntSpan {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::contains_span_span(receiver, s2.inner())) }
    }
}

impl Contains<IntSpan> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::contains_span_spanset(receiver, ss.inner())) }
    }
}

impl Contains<TsTzSpan> for DateTime<Utc> {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = other;
        unsafe {
            meos_call!(meos_sys::contains_span_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Contains<TsTzSpan> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = *other;
        unsafe {
            meos_call!(meos_sys::contains_span_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Contains<TsTzSpan> for &'_ TBox {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::contains_tstzspan_tbox(receiver, bbox.inner())) }
    }
}

impl Contains<TsTzSpan> for &'_ STBox {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::contains_tstzspan_stbox(receiver, bbox.inner())) }
    }
}

impl Contains<TsTzSpan> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::contains_span_span(receiver, s2.inner())) }
    }
}

impl Contains<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::contains_span_spanset(receiver, ss.inner())) }
    }
}

impl Contains<BigIntSpanSet> for i64 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::contains_spanset_bigint(receiver, i)) }
    }
}

impl Contains<BigIntSpanSet> for &'_ i64 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::contains_spanset_bigint(receiver, i)) }
    }
}

impl Contains<BigIntSpanSet> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::contains_spanset_span(receiver, s.inner())) }
    }
}

impl Contains<BigIntSpanSet> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::contains_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Contains<DateSpanSet> for NaiveDate {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        unsafe {
            meos_call!(meos_sys::contains_spanset_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Contains<DateSpanSet> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        unsafe {
            meos_call!(meos_sys::contains_spanset_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Contains<DateSpanSet> for &'_ DateSpan {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::contains_spanset_span(receiver, s.inner())) }
    }
}

impl Contains<DateSpanSet> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::contains_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Contains<FloatSpanSet> for f64 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        unsafe { meos_call!(meos_sys::contains_spanset_float(receiver, d)) }
    }
}

impl Contains<FloatSpanSet> for &'_ f64 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        unsafe { meos_call!(meos_sys::contains_spanset_float(receiver, d)) }
    }
}

impl Contains<FloatSpanSet> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::contains_spanset_span(receiver, s.inner())) }
    }
}

impl Contains<FloatSpanSet> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::contains_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Contains<IntSpanSet> for i32 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::contains_spanset_int(receiver, i)) }
    }
}

impl Contains<IntSpanSet> for &'_ i32 {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::contains_spanset_int(receiver, i)) }
    }
}

impl Contains<IntSpanSet> for &'_ IntSpan {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::contains_spanset_span(receiver, s.inner())) }
    }
}

impl Contains<IntSpanSet> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::contains_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Contains<TsTzSpanSet> for DateTime<Utc> {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = other;
        unsafe {
            meos_call!(meos_sys::contains_spanset_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Contains<TsTzSpanSet> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = *other;
        unsafe {
            meos_call!(meos_sys::contains_spanset_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Contains<TsTzSpanSet> for &'_ TBox {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::contains_tstzspanset_tbox(receiver, bbox.inner())) }
    }
}

impl Contains<TsTzSpanSet> for &'_ STBox {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::contains_tstzspanset_stbox(receiver, bbox.inner())) }
    }
}

impl Contains<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::contains_spanset_span(receiver, s.inner())) }
    }
}

impl Contains<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::contains_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Contains<STBox> for &'_ STBox {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let box2 = other;
        unsafe { meos_call!(meos_sys::contains_stbox_stbox(receiver, box2.inner())) }
    }
}

impl Contains<STBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::contains_stbox_tstzspan(receiver, s.inner())) }
    }
}

impl Contains<STBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::contains_stbox_tstzspanset(receiver, ss.inner())) }
    }
}

impl Contains<TBox> for &'_ TBox {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let box2 = other;
        unsafe { meos_call!(meos_sys::contains_tbox_tbox(receiver, box2.inner())) }
    }
}

impl Contains<TBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::contains_tbox_tstzspan(receiver, s.inner())) }
    }
}

impl Contains<TBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn contains_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::contains_tbox_tstzspanset(receiver, ss.inner())) }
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
        unsafe { meos_call!(meos_sys::distance_bigintset_bigintset(receiver, s2.inner())) }
    }
}

impl Distance<BigIntSet> for &'_ BigIntSpan {
    type Output = i64;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::distance_bigintset_bigintspan(receiver, s.inner())) }
    }
}

impl Distance<BigIntSet> for &'_ BigIntSpanSet {
    type Output = i64;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        unsafe {
            meos_call!(meos_sys::distance_bigintset_bigintspanset(
                receiver,
                ss.inner()
            ))
        }
    }
}

impl Distance<BigIntSet> for i64 {
    type Output = i64;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::distance_set_bigint(receiver, i)) }
    }
}

impl Distance<BigIntSet> for &'_ i64 {
    type Output = i64;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::distance_set_bigint(receiver, i)) }
    }
}

impl Distance<DateSet> for &'_ DateSet {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::distance_dateset_dateset(receiver, s2.inner())) }
    }
}

impl Distance<DateSet> for &'_ DateSpan {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::distance_dateset_datespan(receiver, s.inner())) }
    }
}

impl Distance<DateSet> for &'_ DateSpanSet {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::distance_dateset_datespanset(receiver, ss.inner())) }
    }
}

impl Distance<DateSet> for NaiveDate {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        unsafe {
            meos_call!(meos_sys::distance_set_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Distance<DateSet> for &'_ NaiveDate {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        unsafe {
            meos_call!(meos_sys::distance_set_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Distance<FloatSet> for &'_ FloatSet {
    type Output = f64;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::distance_floatset_floatset(receiver, s2.inner())) }
    }
}

impl Distance<FloatSet> for &'_ FloatSpan {
    type Output = f64;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::distance_floatset_floatspan(receiver, s.inner())) }
    }
}

impl Distance<FloatSet> for &'_ FloatSpanSet {
    type Output = f64;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        unsafe {
            meos_call!(meos_sys::distance_floatset_floatspanset(
                receiver,
                ss.inner()
            ))
        }
    }
}

impl Distance<FloatSet> for f64 {
    type Output = f64;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        unsafe { meos_call!(meos_sys::distance_set_float(receiver, d)) }
    }
}

impl Distance<FloatSet> for &'_ f64 {
    type Output = f64;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        unsafe { meos_call!(meos_sys::distance_set_float(receiver, d)) }
    }
}

impl Distance<IntSet> for &'_ IntSet {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::distance_intset_intset(receiver, s2.inner())) }
    }
}

impl Distance<IntSet> for &'_ IntSpan {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::distance_intset_intspan(receiver, s.inner())) }
    }
}

impl Distance<IntSet> for &'_ IntSpanSet {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::distance_intset_intspanset(receiver, ss.inner())) }
    }
}

impl Distance<IntSet> for i32 {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::distance_set_int(receiver, i)) }
    }
}

impl Distance<IntSet> for &'_ i32 {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::distance_set_int(receiver, i)) }
    }
}

impl Distance<TsTzSet> for DateTime<Utc> {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = other;
        crate::utils::from_owned_interval(unsafe {
            meos_call!(meos_sys::distance_set_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }
}

impl Distance<TsTzSet> for &'_ DateTime<Utc> {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = *other;
        crate::utils::from_owned_interval(unsafe {
            meos_call!(meos_sys::distance_set_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }
}

impl Distance<TsTzSet> for &'_ TsTzSet {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        crate::utils::from_owned_interval(unsafe {
            meos_call!(meos_sys::distance_tstzset_tstzset(receiver, s2.inner()))
        })
    }
}

impl Distance<TsTzSet> for &'_ TsTzSpan {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        crate::utils::from_owned_interval(unsafe {
            meos_call!(meos_sys::distance_tstzset_tstzspan(receiver, s.inner()))
        })
    }
}

impl Distance<TsTzSet> for &'_ TsTzSpanSet {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        crate::utils::from_owned_interval(unsafe {
            meos_call!(meos_sys::distance_tstzset_tstzspanset(receiver, ss.inner()))
        })
    }
}

impl Distance<BigIntSpan> for &'_ BigIntSpan {
    type Output = i64;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe {
            meos_call!(meos_sys::distance_bigintspan_bigintspan(
                receiver,
                s2.inner()
            ))
        }
    }
}

impl Distance<BigIntSpan> for i64 {
    type Output = i64;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::distance_span_bigint(receiver, i)) }
    }
}

impl Distance<BigIntSpan> for &'_ i64 {
    type Output = i64;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::distance_span_bigint(receiver, i)) }
    }
}

impl Distance<DateSpan> for &'_ DateSpan {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::distance_datespan_datespan(receiver, s2.inner())) }
    }
}

impl Distance<DateSpan> for NaiveDate {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        unsafe {
            meos_call!(meos_sys::distance_span_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Distance<DateSpan> for &'_ NaiveDate {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        unsafe {
            meos_call!(meos_sys::distance_span_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Distance<FloatSpan> for &'_ FloatSpan {
    type Output = f64;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::distance_floatspan_floatspan(receiver, s2.inner())) }
    }
}

impl Distance<FloatSpan> for f64 {
    type Output = f64;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        unsafe { meos_call!(meos_sys::distance_span_float(receiver, d)) }
    }
}

impl Distance<FloatSpan> for &'_ f64 {
    type Output = f64;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        unsafe { meos_call!(meos_sys::distance_span_float(receiver, d)) }
    }
}

impl Distance<IntSpan> for &'_ IntSpan {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::distance_intspan_intspan(receiver, s2.inner())) }
    }
}

impl Distance<IntSpan> for i32 {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::distance_span_int(receiver, i)) }
    }
}

impl Distance<IntSpan> for &'_ i32 {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::distance_span_int(receiver, i)) }
    }
}

impl Distance<TsTzSpan> for DateTime<Utc> {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = other;
        crate::utils::from_owned_interval(unsafe {
            meos_call!(meos_sys::distance_span_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }
}

impl Distance<TsTzSpan> for &'_ DateTime<Utc> {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = *other;
        crate::utils::from_owned_interval(unsafe {
            meos_call!(meos_sys::distance_span_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }
}

impl Distance<TsTzSpan> for &'_ TsTzSpan {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        crate::utils::from_owned_interval(unsafe {
            meos_call!(meos_sys::distance_tstzspan_tstzspan(receiver, s2.inner()))
        })
    }
}

impl Distance<TsTzSpan> for &'_ TBox {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        crate::utils::from_owned_interval(unsafe {
            meos_call!(meos_sys::distance_tstzspan_tbox(receiver, bbox.inner()))
        })
    }
}

impl Distance<TsTzSpan> for &'_ STBox {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        crate::utils::from_owned_interval(unsafe {
            meos_call!(meos_sys::distance_tstzspan_stbox(receiver, bbox.inner()))
        })
    }
}

impl Distance<BigIntSpanSet> for &'_ BigIntSpan {
    type Output = i64;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe {
            meos_call!(meos_sys::distance_bigintspanset_bigintspan(
                receiver,
                s.inner()
            ))
        }
    }
}

impl Distance<BigIntSpanSet> for &'_ BigIntSpanSet {
    type Output = i64;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe {
            meos_call!(meos_sys::distance_bigintspanset_bigintspanset(
                receiver,
                ss2.inner()
            ))
        }
    }
}

impl Distance<BigIntSpanSet> for i64 {
    type Output = i64;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::distance_spanset_bigint(receiver, i)) }
    }
}

impl Distance<BigIntSpanSet> for &'_ i64 {
    type Output = i64;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::distance_spanset_bigint(receiver, i)) }
    }
}

impl Distance<DateSpanSet> for &'_ DateSpan {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::distance_datespanset_datespan(receiver, s.inner())) }
    }
}

impl Distance<DateSpanSet> for &'_ DateSpanSet {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe {
            meos_call!(meos_sys::distance_datespanset_datespanset(
                receiver,
                ss2.inner()
            ))
        }
    }
}

impl Distance<DateSpanSet> for NaiveDate {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        unsafe {
            meos_call!(meos_sys::distance_spanset_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Distance<DateSpanSet> for &'_ NaiveDate {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        unsafe {
            meos_call!(meos_sys::distance_spanset_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Distance<FloatSpanSet> for &'_ FloatSpan {
    type Output = f64;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe {
            meos_call!(meos_sys::distance_floatspanset_floatspan(
                receiver,
                s.inner()
            ))
        }
    }
}

impl Distance<FloatSpanSet> for &'_ FloatSpanSet {
    type Output = f64;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe {
            meos_call!(meos_sys::distance_floatspanset_floatspanset(
                receiver,
                ss2.inner()
            ))
        }
    }
}

impl Distance<FloatSpanSet> for f64 {
    type Output = f64;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        unsafe { meos_call!(meos_sys::distance_spanset_float(receiver, d)) }
    }
}

impl Distance<FloatSpanSet> for &'_ f64 {
    type Output = f64;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        unsafe { meos_call!(meos_sys::distance_spanset_float(receiver, d)) }
    }
}

impl Distance<IntSpanSet> for &'_ IntSpan {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::distance_intspanset_intspan(receiver, s.inner())) }
    }
}

impl Distance<IntSpanSet> for &'_ IntSpanSet {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe {
            meos_call!(meos_sys::distance_intspanset_intspanset(
                receiver,
                ss2.inner()
            ))
        }
    }
}

impl Distance<IntSpanSet> for i32 {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::distance_spanset_int(receiver, i)) }
    }
}

impl Distance<IntSpanSet> for &'_ i32 {
    type Output = i32;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::distance_spanset_int(receiver, i)) }
    }
}

impl Distance<TsTzSpanSet> for DateTime<Utc> {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = other;
        crate::utils::from_owned_interval(unsafe {
            meos_call!(meos_sys::distance_spanset_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }
}

impl Distance<TsTzSpanSet> for &'_ DateTime<Utc> {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = *other;
        crate::utils::from_owned_interval(unsafe {
            meos_call!(meos_sys::distance_spanset_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }
}

impl Distance<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        crate::utils::from_owned_interval(unsafe {
            meos_call!(meos_sys::distance_tstzspanset_tstzspan(receiver, s.inner()))
        })
    }
}

impl Distance<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        crate::utils::from_owned_interval(unsafe {
            meos_call!(meos_sys::distance_tstzspanset_tstzspanset(
                receiver,
                ss2.inner()
            ))
        })
    }
}

impl Distance<TsTzSpanSet> for &'_ TBox {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        crate::utils::from_owned_interval(unsafe {
            meos_call!(meos_sys::distance_tstzspanset_tbox(receiver, bbox.inner()))
        })
    }
}

impl Distance<TsTzSpanSet> for &'_ STBox {
    type Output = TimeDelta;
    unsafe fn distance_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        crate::utils::from_owned_interval(unsafe {
            meos_call!(meos_sys::distance_tstzspanset_stbox(receiver, bbox.inner()))
        })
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
        BigIntSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_bigint(receiver, i))
        })
    }
}

impl Intersection<BigIntSet> for &'_ i64 {
    type Output = Option<BigIntSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        BigIntSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_bigint(receiver, i))
        })
    }
}

impl Intersection<BigIntSet> for &'_ BigIntSet {
    type Output = Option<BigIntSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        BigIntSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_set(receiver, s2.inner()))
        })
    }
}

impl Intersection<BigIntSet> for &'_ BigIntSpan {
    type Output = Option<BigIntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_span(receiver, s.inner()))
        })
    }
}

impl Intersection<BigIntSet> for &'_ BigIntSpanSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_spanset(receiver, ss.inner()))
        })
    }
}

impl Intersection<DateSet> for NaiveDate {
    type Output = Option<DateSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        DateSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        })
    }
}

impl Intersection<DateSet> for &'_ NaiveDate {
    type Output = Option<DateSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        DateSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        })
    }
}

impl Intersection<DateSet> for &'_ DateSet {
    type Output = Option<DateSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        DateSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_set(receiver, s2.inner()))
        })
    }
}

impl Intersection<DateSet> for &'_ DateSpan {
    type Output = Option<DateSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_span(receiver, s.inner()))
        })
    }
}

impl Intersection<DateSet> for &'_ DateSpanSet {
    type Output = Option<DateSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_spanset(receiver, ss.inner()))
        })
    }
}

impl Intersection<FloatSet> for f64 {
    type Output = Option<FloatSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        FloatSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_float(receiver, d))
        })
    }
}

impl Intersection<FloatSet> for &'_ f64 {
    type Output = Option<FloatSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        FloatSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_float(receiver, d))
        })
    }
}

impl Intersection<FloatSet> for &'_ FloatSet {
    type Output = Option<FloatSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        FloatSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_set(receiver, s2.inner()))
        })
    }
}

impl Intersection<FloatSet> for &'_ FloatSpan {
    type Output = Option<FloatSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_span(receiver, s.inner()))
        })
    }
}

impl Intersection<FloatSet> for &'_ FloatSpanSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_spanset(receiver, ss.inner()))
        })
    }
}

impl Intersection<IntSet> for i32 {
    type Output = Option<IntSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        IntSet::from_nullable(unsafe { meos_call!(meos_sys::intersection_set_int(receiver, i)) })
    }
}

impl Intersection<IntSet> for &'_ i32 {
    type Output = Option<IntSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        IntSet::from_nullable(unsafe { meos_call!(meos_sys::intersection_set_int(receiver, i)) })
    }
}

impl Intersection<IntSet> for &'_ IntSet {
    type Output = Option<IntSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        IntSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_set(receiver, s2.inner()))
        })
    }
}

impl Intersection<IntSet> for &'_ IntSpan {
    type Output = Option<IntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        IntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_span(receiver, s.inner()))
        })
    }
}

impl Intersection<IntSet> for &'_ IntSpanSet {
    type Output = Option<IntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        IntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_spanset(receiver, ss.inner()))
        })
    }
}

impl Intersection<TextSet> for &'_ str {
    type Output = Option<TextSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let txt = other;
        let txt = crate::utils::to_ctext(txt);
        TextSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_text(receiver, txt.as_ptr()))
        })
    }
}

impl Intersection<TextSet> for &'_ TextSet {
    type Output = Option<TextSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        TextSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_set(receiver, s2.inner()))
        })
    }
}

impl Intersection<TsTzSet> for DateTime<Utc> {
    type Output = Option<TsTzSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = other;
        TsTzSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }
}

impl Intersection<TsTzSet> for &'_ DateTime<Utc> {
    type Output = Option<TsTzSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = *other;
        TsTzSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }
}

impl Intersection<TsTzSet> for &'_ TsTzSet {
    type Output = Option<TsTzSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        TsTzSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_set(receiver, s2.inner()))
        })
    }
}

impl Intersection<TsTzSet> for &'_ TsTzSpan {
    type Output = Option<TsTzSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_span(receiver, s.inner()))
        })
    }
}

impl Intersection<TsTzSet> for &'_ TsTzSpanSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_spanset(receiver, ss.inner()))
        })
    }
}

impl Intersection<BigIntSpan> for i64 {
    type Output = Option<BigIntSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        BigIntSpan::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_span_bigint(receiver, i))
        })
    }
}

impl Intersection<BigIntSpan> for &'_ i64 {
    type Output = Option<BigIntSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        BigIntSpan::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_span_bigint(receiver, i))
        })
    }
}

impl Intersection<BigIntSpan> for &'_ BigIntSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_span_set(receiver, set.inner()))
        })
    }
}

impl Intersection<BigIntSpan> for &'_ BigIntSpan {
    type Output = Option<BigIntSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        BigIntSpan::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_span_span(receiver, s2.inner()))
        })
    }
}

impl Intersection<BigIntSpan> for &'_ BigIntSpanSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_span_spanset(receiver, ss.inner()))
        })
    }
}

impl Intersection<DateSpan> for NaiveDate {
    type Output = Option<DateSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        DateSpan::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_span_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        })
    }
}

impl Intersection<DateSpan> for &'_ NaiveDate {
    type Output = Option<DateSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        DateSpan::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_span_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        })
    }
}

impl Intersection<DateSpan> for &'_ DateSet {
    type Output = Option<DateSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_span_set(receiver, set.inner()))
        })
    }
}

impl Intersection<DateSpan> for &'_ DateSpan {
    type Output = Option<DateSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        DateSpan::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_span_span(receiver, s2.inner()))
        })
    }
}

impl Intersection<DateSpan> for &'_ DateSpanSet {
    type Output = Option<DateSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_span_spanset(receiver, ss.inner()))
        })
    }
}

impl Intersection<FloatSpan> for f64 {
    type Output = Option<FloatSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        FloatSpan::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_span_float(receiver, d))
        })
    }
}

impl Intersection<FloatSpan> for &'_ f64 {
    type Output = Option<FloatSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        FloatSpan::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_span_float(receiver, d))
        })
    }
}

impl Intersection<FloatSpan> for &'_ FloatSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_span_set(receiver, set.inner()))
        })
    }
}

impl Intersection<FloatSpan> for &'_ FloatSpan {
    type Output = Option<FloatSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        FloatSpan::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_span_span(receiver, s2.inner()))
        })
    }
}

impl Intersection<FloatSpan> for &'_ FloatSpanSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_span_spanset(receiver, ss.inner()))
        })
    }
}

impl Intersection<IntSpan> for i32 {
    type Output = Option<IntSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        IntSpan::from_nullable(unsafe { meos_call!(meos_sys::intersection_span_int(receiver, i)) })
    }
}

impl Intersection<IntSpan> for &'_ i32 {
    type Output = Option<IntSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        IntSpan::from_nullable(unsafe { meos_call!(meos_sys::intersection_span_int(receiver, i)) })
    }
}

impl Intersection<IntSpan> for &'_ IntSet {
    type Output = Option<IntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        IntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_span_set(receiver, set.inner()))
        })
    }
}

impl Intersection<IntSpan> for &'_ IntSpan {
    type Output = Option<IntSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        IntSpan::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_span_span(receiver, s2.inner()))
        })
    }
}

impl Intersection<IntSpan> for &'_ IntSpanSet {
    type Output = Option<IntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        IntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_span_spanset(receiver, ss.inner()))
        })
    }
}

impl Intersection<TsTzSpan> for DateTime<Utc> {
    type Output = Option<TsTzSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = other;
        TsTzSpan::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_span_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }
}

impl Intersection<TsTzSpan> for &'_ DateTime<Utc> {
    type Output = Option<TsTzSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = *other;
        TsTzSpan::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_span_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }
}

impl Intersection<TsTzSpan> for &'_ TsTzSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_span_set(receiver, set.inner()))
        })
    }
}

impl Intersection<TsTzSpan> for &'_ TsTzSpan {
    type Output = Option<TsTzSpan>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        TsTzSpan::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_span_span(receiver, s2.inner()))
        })
    }
}

impl Intersection<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_span_spanset(receiver, ss.inner()))
        })
    }
}

impl Intersection<BigIntSpanSet> for i64 {
    type Output = Option<BigIntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_bigint(receiver, i))
        })
    }
}

impl Intersection<BigIntSpanSet> for &'_ i64 {
    type Output = Option<BigIntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_bigint(receiver, i))
        })
    }
}

impl Intersection<BigIntSpanSet> for &'_ BigIntSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_set(receiver, set.inner()))
        })
    }
}

impl Intersection<BigIntSpanSet> for &'_ BigIntSpan {
    type Output = Option<BigIntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_span(receiver, s.inner()))
        })
    }
}

impl Intersection<BigIntSpanSet> for &'_ BigIntSpanSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_spanset(
                receiver,
                ss2.inner()
            ))
        })
    }
}

impl Intersection<DateSpanSet> for NaiveDate {
    type Output = Option<DateSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        })
    }
}

impl Intersection<DateSpanSet> for &'_ NaiveDate {
    type Output = Option<DateSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        })
    }
}

impl Intersection<DateSpanSet> for &'_ DateSet {
    type Output = Option<DateSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_set(receiver, set.inner()))
        })
    }
}

impl Intersection<DateSpanSet> for &'_ DateSpan {
    type Output = Option<DateSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_span(receiver, s.inner()))
        })
    }
}

impl Intersection<DateSpanSet> for &'_ DateSpanSet {
    type Output = Option<DateSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_spanset(
                receiver,
                ss2.inner()
            ))
        })
    }
}

impl Intersection<FloatSpanSet> for f64 {
    type Output = Option<FloatSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_float(receiver, d))
        })
    }
}

impl Intersection<FloatSpanSet> for &'_ f64 {
    type Output = Option<FloatSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_float(receiver, d))
        })
    }
}

impl Intersection<FloatSpanSet> for &'_ FloatSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_set(receiver, set.inner()))
        })
    }
}

impl Intersection<FloatSpanSet> for &'_ FloatSpan {
    type Output = Option<FloatSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_span(receiver, s.inner()))
        })
    }
}

impl Intersection<FloatSpanSet> for &'_ FloatSpanSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_spanset(
                receiver,
                ss2.inner()
            ))
        })
    }
}

impl Intersection<IntSpanSet> for i32 {
    type Output = Option<IntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        IntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_int(receiver, i))
        })
    }
}

impl Intersection<IntSpanSet> for &'_ i32 {
    type Output = Option<IntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        IntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_int(receiver, i))
        })
    }
}

impl Intersection<IntSpanSet> for &'_ IntSet {
    type Output = Option<IntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        IntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_set(receiver, set.inner()))
        })
    }
}

impl Intersection<IntSpanSet> for &'_ IntSpan {
    type Output = Option<IntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        IntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_span(receiver, s.inner()))
        })
    }
}

impl Intersection<IntSpanSet> for &'_ IntSpanSet {
    type Output = Option<IntSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        IntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_spanset(
                receiver,
                ss2.inner()
            ))
        })
    }
}

impl Intersection<TsTzSpanSet> for DateTime<Utc> {
    type Output = Option<TsTzSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }
}

impl Intersection<TsTzSpanSet> for &'_ DateTime<Utc> {
    type Output = Option<TsTzSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = *other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }
}

impl Intersection<TsTzSpanSet> for &'_ TsTzSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_set(receiver, set.inner()))
        })
    }
}

impl Intersection<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = Option<TsTzSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_span(receiver, s.inner()))
        })
    }
}

impl Intersection<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn intersection_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_spanset_spanset(
                receiver,
                ss2.inner()
            ))
        })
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
        unsafe { meos_call!(meos_sys::left_set_bigint(receiver, i)) }
    }
}

impl Left<BigIntSet> for &'_ i64 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::left_set_bigint(receiver, i)) }
    }
}

impl Left<BigIntSet> for &'_ BigIntSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::left_set_set(receiver, s2.inner())) }
    }
}

impl Left<FloatSet> for f64 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        unsafe { meos_call!(meos_sys::left_set_float(receiver, d)) }
    }
}

impl Left<FloatSet> for &'_ f64 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        unsafe { meos_call!(meos_sys::left_set_float(receiver, d)) }
    }
}

impl Left<FloatSet> for &'_ FloatSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::left_set_set(receiver, s2.inner())) }
    }
}

impl Left<IntSet> for i32 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::left_set_int(receiver, i)) }
    }
}

impl Left<IntSet> for &'_ i32 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::left_set_int(receiver, i)) }
    }
}

impl Left<IntSet> for &'_ IntSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::left_set_set(receiver, s2.inner())) }
    }
}

impl Left<TextSet> for &'_ str {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let txt = other;
        let txt = crate::utils::to_ctext(txt);
        unsafe { meos_call!(meos_sys::left_set_text(receiver, txt.as_ptr())) }
    }
}

impl Left<TextSet> for &'_ TextSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::left_set_set(receiver, s2.inner())) }
    }
}

impl Left<BigIntSpan> for i64 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::left_span_bigint(receiver, i)) }
    }
}

impl Left<BigIntSpan> for &'_ i64 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::left_span_bigint(receiver, i)) }
    }
}

impl Left<BigIntSpan> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::left_span_span(receiver, s2.inner())) }
    }
}

impl Left<BigIntSpan> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::left_span_spanset(receiver, ss.inner())) }
    }
}

impl Left<DateSpan> for &'_ DateSpan {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::left_span_span(receiver, s2.inner())) }
    }
}

impl Left<DateSpan> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::left_span_spanset(receiver, ss.inner())) }
    }
}

impl Left<FloatSpan> for f64 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        unsafe { meos_call!(meos_sys::left_span_float(receiver, d)) }
    }
}

impl Left<FloatSpan> for &'_ f64 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        unsafe { meos_call!(meos_sys::left_span_float(receiver, d)) }
    }
}

impl Left<FloatSpan> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::left_span_span(receiver, s2.inner())) }
    }
}

impl Left<FloatSpan> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::left_span_spanset(receiver, ss.inner())) }
    }
}

impl Left<IntSpan> for i32 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::left_span_int(receiver, i)) }
    }
}

impl Left<IntSpan> for &'_ i32 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::left_span_int(receiver, i)) }
    }
}

impl Left<IntSpan> for &'_ IntSpan {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::left_span_span(receiver, s2.inner())) }
    }
}

impl Left<IntSpan> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::left_span_spanset(receiver, ss.inner())) }
    }
}

impl Left<TsTzSpan> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::left_span_span(receiver, s2.inner())) }
    }
}

impl Left<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::left_span_spanset(receiver, ss.inner())) }
    }
}

impl Left<BigIntSpanSet> for i64 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::left_spanset_bigint(receiver, i)) }
    }
}

impl Left<BigIntSpanSet> for &'_ i64 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::left_spanset_bigint(receiver, i)) }
    }
}

impl Left<BigIntSpanSet> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::left_spanset_span(receiver, s.inner())) }
    }
}

impl Left<BigIntSpanSet> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::left_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Left<DateSpanSet> for &'_ DateSpan {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::left_spanset_span(receiver, s.inner())) }
    }
}

impl Left<DateSpanSet> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::left_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Left<FloatSpanSet> for f64 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        unsafe { meos_call!(meos_sys::left_spanset_float(receiver, d)) }
    }
}

impl Left<FloatSpanSet> for &'_ f64 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        unsafe { meos_call!(meos_sys::left_spanset_float(receiver, d)) }
    }
}

impl Left<FloatSpanSet> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::left_spanset_span(receiver, s.inner())) }
    }
}

impl Left<FloatSpanSet> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::left_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Left<IntSpanSet> for i32 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::left_spanset_int(receiver, i)) }
    }
}

impl Left<IntSpanSet> for &'_ i32 {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::left_spanset_int(receiver, i)) }
    }
}

impl Left<IntSpanSet> for &'_ IntSpan {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::left_spanset_span(receiver, s.inner())) }
    }
}

impl Left<IntSpanSet> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::left_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Left<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::left_spanset_span(receiver, s.inner())) }
    }
}

impl Left<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn left_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::left_spanset_spanset(receiver, ss2.inner())) }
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
        BigIntSet::from_nullable(unsafe { meos_call!(meos_sys::minus_set_bigint(receiver, i)) })
    }
}

impl Minus<BigIntSet> for &'_ i64 {
    type Output = Option<BigIntSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        BigIntSet::from_nullable(unsafe { meos_call!(meos_sys::minus_set_bigint(receiver, i)) })
    }
}

impl Minus<BigIntSet> for &'_ BigIntSet {
    type Output = Option<BigIntSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        BigIntSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_set_set(receiver, s2.inner()))
        })
    }
}

impl Minus<BigIntSet> for &'_ BigIntSpan {
    type Output = Option<BigIntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_set_span(receiver, s.inner()))
        })
    }
}

impl Minus<BigIntSet> for &'_ BigIntSpanSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_set_spanset(receiver, ss.inner()))
        })
    }
}

impl Minus<DateSet> for NaiveDate {
    type Output = Option<DateSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        DateSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_set_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        })
    }
}

impl Minus<DateSet> for &'_ NaiveDate {
    type Output = Option<DateSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        DateSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_set_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        })
    }
}

impl Minus<DateSet> for &'_ DateSet {
    type Output = Option<DateSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        DateSet::from_nullable(unsafe { meos_call!(meos_sys::minus_set_set(receiver, s2.inner())) })
    }
}

impl Minus<DateSet> for &'_ DateSpan {
    type Output = Option<DateSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_set_span(receiver, s.inner()))
        })
    }
}

impl Minus<DateSet> for &'_ DateSpanSet {
    type Output = Option<DateSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_set_spanset(receiver, ss.inner()))
        })
    }
}

impl Minus<FloatSet> for f64 {
    type Output = Option<FloatSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        FloatSet::from_nullable(unsafe { meos_call!(meos_sys::minus_set_float(receiver, d)) })
    }
}

impl Minus<FloatSet> for &'_ f64 {
    type Output = Option<FloatSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        FloatSet::from_nullable(unsafe { meos_call!(meos_sys::minus_set_float(receiver, d)) })
    }
}

impl Minus<FloatSet> for &'_ FloatSet {
    type Output = Option<FloatSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        FloatSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_set_set(receiver, s2.inner()))
        })
    }
}

impl Minus<FloatSet> for &'_ FloatSpan {
    type Output = Option<FloatSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_set_span(receiver, s.inner()))
        })
    }
}

impl Minus<FloatSet> for &'_ FloatSpanSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_set_spanset(receiver, ss.inner()))
        })
    }
}

impl Minus<IntSet> for i32 {
    type Output = Option<IntSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        IntSet::from_nullable(unsafe { meos_call!(meos_sys::minus_set_int(receiver, i)) })
    }
}

impl Minus<IntSet> for &'_ i32 {
    type Output = Option<IntSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        IntSet::from_nullable(unsafe { meos_call!(meos_sys::minus_set_int(receiver, i)) })
    }
}

impl Minus<IntSet> for &'_ IntSet {
    type Output = Option<IntSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        IntSet::from_nullable(unsafe { meos_call!(meos_sys::minus_set_set(receiver, s2.inner())) })
    }
}

impl Minus<IntSet> for &'_ IntSpan {
    type Output = Option<IntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        IntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_set_span(receiver, s.inner()))
        })
    }
}

impl Minus<IntSet> for &'_ IntSpanSet {
    type Output = Option<IntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        IntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_set_spanset(receiver, ss.inner()))
        })
    }
}

impl Minus<TextSet> for &'_ str {
    type Output = Option<TextSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let txt = other;
        let txt = crate::utils::to_ctext(txt);
        TextSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_set_text(receiver, txt.as_ptr()))
        })
    }
}

impl Minus<TextSet> for &'_ TextSet {
    type Output = Option<TextSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        TextSet::from_nullable(unsafe { meos_call!(meos_sys::minus_set_set(receiver, s2.inner())) })
    }
}

impl Minus<TsTzSet> for DateTime<Utc> {
    type Output = Option<TsTzSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = other;
        TsTzSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_set_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }
}

impl Minus<TsTzSet> for &'_ DateTime<Utc> {
    type Output = Option<TsTzSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = *other;
        TsTzSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_set_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }
}

impl Minus<TsTzSet> for &'_ TsTzSet {
    type Output = Option<TsTzSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        TsTzSet::from_nullable(unsafe { meos_call!(meos_sys::minus_set_set(receiver, s2.inner())) })
    }
}

impl Minus<TsTzSet> for &'_ TsTzSpan {
    type Output = Option<TsTzSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_set_span(receiver, s.inner()))
        })
    }
}

impl Minus<TsTzSet> for &'_ TsTzSpanSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_set_spanset(receiver, ss.inner()))
        })
    }
}

impl Minus<BigIntSpan> for i64 {
    type Output = Option<BigIntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_span_bigint(receiver, i))
        })
    }
}

impl Minus<BigIntSpan> for &'_ i64 {
    type Output = Option<BigIntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_span_bigint(receiver, i))
        })
    }
}

impl Minus<BigIntSpan> for &'_ BigIntSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_span_set(receiver, set.inner()))
        })
    }
}

impl Minus<BigIntSpan> for &'_ BigIntSpan {
    type Output = Option<BigIntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_span_span(receiver, s2.inner()))
        })
    }
}

impl Minus<BigIntSpan> for &'_ BigIntSpanSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_span_spanset(receiver, ss.inner()))
        })
    }
}

impl Minus<DateSpan> for NaiveDate {
    type Output = Option<DateSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_span_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        })
    }
}

impl Minus<DateSpan> for &'_ NaiveDate {
    type Output = Option<DateSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_span_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        })
    }
}

impl Minus<DateSpan> for &'_ DateSet {
    type Output = Option<DateSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_span_set(receiver, set.inner()))
        })
    }
}

impl Minus<DateSpan> for &'_ DateSpan {
    type Output = Option<DateSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_span_span(receiver, s2.inner()))
        })
    }
}

impl Minus<DateSpan> for &'_ DateSpanSet {
    type Output = Option<DateSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_span_spanset(receiver, ss.inner()))
        })
    }
}

impl Minus<FloatSpan> for f64 {
    type Output = Option<FloatSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        FloatSpanSet::from_nullable(unsafe { meos_call!(meos_sys::minus_span_float(receiver, d)) })
    }
}

impl Minus<FloatSpan> for &'_ f64 {
    type Output = Option<FloatSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        FloatSpanSet::from_nullable(unsafe { meos_call!(meos_sys::minus_span_float(receiver, d)) })
    }
}

impl Minus<FloatSpan> for &'_ FloatSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_span_set(receiver, set.inner()))
        })
    }
}

impl Minus<FloatSpan> for &'_ FloatSpan {
    type Output = Option<FloatSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_span_span(receiver, s2.inner()))
        })
    }
}

impl Minus<FloatSpan> for &'_ FloatSpanSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_span_spanset(receiver, ss.inner()))
        })
    }
}

impl Minus<IntSpan> for i32 {
    type Output = Option<IntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        IntSpanSet::from_nullable(unsafe { meos_call!(meos_sys::minus_span_int(receiver, i)) })
    }
}

impl Minus<IntSpan> for &'_ i32 {
    type Output = Option<IntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        IntSpanSet::from_nullable(unsafe { meos_call!(meos_sys::minus_span_int(receiver, i)) })
    }
}

impl Minus<IntSpan> for &'_ IntSet {
    type Output = Option<IntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        IntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_span_set(receiver, set.inner()))
        })
    }
}

impl Minus<IntSpan> for &'_ IntSpan {
    type Output = Option<IntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        IntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_span_span(receiver, s2.inner()))
        })
    }
}

impl Minus<IntSpan> for &'_ IntSpanSet {
    type Output = Option<IntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        IntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_span_spanset(receiver, ss.inner()))
        })
    }
}

impl Minus<TsTzSpan> for DateTime<Utc> {
    type Output = Option<TsTzSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_span_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }
}

impl Minus<TsTzSpan> for &'_ DateTime<Utc> {
    type Output = Option<TsTzSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = *other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_span_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }
}

impl Minus<TsTzSpan> for &'_ TsTzSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_span_set(receiver, set.inner()))
        })
    }
}

impl Minus<TsTzSpan> for &'_ TsTzSpan {
    type Output = Option<TsTzSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_span_span(receiver, s2.inner()))
        })
    }
}

impl Minus<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_span_spanset(receiver, ss.inner()))
        })
    }
}

impl Minus<BigIntSpanSet> for i64 {
    type Output = Option<BigIntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_spanset_bigint(receiver, i))
        })
    }
}

impl Minus<BigIntSpanSet> for &'_ i64 {
    type Output = Option<BigIntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_spanset_bigint(receiver, i))
        })
    }
}

impl Minus<BigIntSpanSet> for &'_ BigIntSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_spanset_set(receiver, set.inner()))
        })
    }
}

impl Minus<BigIntSpanSet> for &'_ BigIntSpan {
    type Output = Option<BigIntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_spanset_span(receiver, s.inner()))
        })
    }
}

impl Minus<BigIntSpanSet> for &'_ BigIntSpanSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_spanset_spanset(receiver, ss2.inner()))
        })
    }
}

impl Minus<DateSpanSet> for NaiveDate {
    type Output = Option<DateSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_spanset_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        })
    }
}

impl Minus<DateSpanSet> for &'_ NaiveDate {
    type Output = Option<DateSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_spanset_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        })
    }
}

impl Minus<DateSpanSet> for &'_ DateSet {
    type Output = Option<DateSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_spanset_set(receiver, set.inner()))
        })
    }
}

impl Minus<DateSpanSet> for &'_ DateSpan {
    type Output = Option<DateSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_spanset_span(receiver, s.inner()))
        })
    }
}

impl Minus<DateSpanSet> for &'_ DateSpanSet {
    type Output = Option<DateSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_spanset_spanset(receiver, ss2.inner()))
        })
    }
}

impl Minus<FloatSpanSet> for f64 {
    type Output = Option<FloatSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_spanset_float(receiver, d))
        })
    }
}

impl Minus<FloatSpanSet> for &'_ f64 {
    type Output = Option<FloatSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_spanset_float(receiver, d))
        })
    }
}

impl Minus<FloatSpanSet> for &'_ FloatSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_spanset_set(receiver, set.inner()))
        })
    }
}

impl Minus<FloatSpanSet> for &'_ FloatSpan {
    type Output = Option<FloatSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_spanset_span(receiver, s.inner()))
        })
    }
}

impl Minus<FloatSpanSet> for &'_ FloatSpanSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_spanset_spanset(receiver, ss2.inner()))
        })
    }
}

impl Minus<IntSpanSet> for i32 {
    type Output = Option<IntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        IntSpanSet::from_nullable(unsafe { meos_call!(meos_sys::minus_spanset_int(receiver, i)) })
    }
}

impl Minus<IntSpanSet> for &'_ i32 {
    type Output = Option<IntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        IntSpanSet::from_nullable(unsafe { meos_call!(meos_sys::minus_spanset_int(receiver, i)) })
    }
}

impl Minus<IntSpanSet> for &'_ IntSet {
    type Output = Option<IntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        IntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_spanset_set(receiver, set.inner()))
        })
    }
}

impl Minus<IntSpanSet> for &'_ IntSpan {
    type Output = Option<IntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        IntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_spanset_span(receiver, s.inner()))
        })
    }
}

impl Minus<IntSpanSet> for &'_ IntSpanSet {
    type Output = Option<IntSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        IntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_spanset_spanset(receiver, ss2.inner()))
        })
    }
}

impl Minus<TsTzSpanSet> for DateTime<Utc> {
    type Output = Option<TsTzSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_spanset_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }
}

impl Minus<TsTzSpanSet> for &'_ DateTime<Utc> {
    type Output = Option<TsTzSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = *other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_spanset_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }
}

impl Minus<TsTzSpanSet> for &'_ TsTzSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_spanset_set(receiver, set.inner()))
        })
    }
}

impl Minus<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = Option<TsTzSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_spanset_span(receiver, s.inner()))
        })
    }
}

impl Minus<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn minus_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_spanset_spanset(receiver, ss2.inner()))
        })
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
        unsafe {
            meos_call!(meos_sys::overafter_set_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Overafter<DateSet> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        unsafe {
            meos_call!(meos_sys::overafter_set_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Overafter<DateSet> for &'_ DateSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overright_set_set(receiver, s2.inner())) }
    }
}

impl Overafter<TsTzSet> for DateTime<Utc> {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = other;
        unsafe {
            meos_call!(meos_sys::overafter_set_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Overafter<TsTzSet> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = *other;
        unsafe {
            meos_call!(meos_sys::overafter_set_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Overafter<TsTzSet> for &'_ TsTzSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overright_set_set(receiver, s2.inner())) }
    }
}

impl Overafter<DateSpan> for NaiveDate {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        unsafe {
            meos_call!(meos_sys::overafter_span_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Overafter<DateSpan> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        unsafe {
            meos_call!(meos_sys::overafter_span_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Overafter<DateSpan> for &'_ DateSpan {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overright_span_span(receiver, s2.inner())) }
    }
}

impl Overafter<DateSpan> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overright_span_spanset(receiver, ss.inner())) }
    }
}

impl Overafter<TsTzSpan> for DateTime<Utc> {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = other;
        unsafe {
            meos_call!(meos_sys::overafter_span_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Overafter<TsTzSpan> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = *other;
        unsafe {
            meos_call!(meos_sys::overafter_span_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Overafter<TsTzSpan> for &'_ TBox {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::overafter_tstzspan_tbox(receiver, bbox.inner())) }
    }
}

impl Overafter<TsTzSpan> for &'_ STBox {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::overafter_tstzspan_stbox(receiver, bbox.inner())) }
    }
}

impl Overafter<TsTzSpan> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overright_span_span(receiver, s2.inner())) }
    }
}

impl Overafter<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overright_span_spanset(receiver, ss.inner())) }
    }
}

impl Overafter<DateSpanSet> for NaiveDate {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        unsafe {
            meos_call!(meos_sys::overafter_spanset_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Overafter<DateSpanSet> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        unsafe {
            meos_call!(meos_sys::overafter_spanset_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Overafter<DateSpanSet> for &'_ DateSpan {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overright_spanset_span(receiver, s.inner())) }
    }
}

impl Overafter<DateSpanSet> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::overright_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Overafter<TsTzSpanSet> for DateTime<Utc> {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = other;
        unsafe {
            meos_call!(meos_sys::overafter_spanset_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Overafter<TsTzSpanSet> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = *other;
        unsafe {
            meos_call!(meos_sys::overafter_spanset_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Overafter<TsTzSpanSet> for &'_ TBox {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::overafter_tstzspanset_tbox(receiver, bbox.inner())) }
    }
}

impl Overafter<TsTzSpanSet> for &'_ STBox {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        unsafe {
            meos_call!(meos_sys::overafter_tstzspanset_stbox(
                receiver,
                bbox.inner()
            ))
        }
    }
}

impl Overafter<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overright_spanset_span(receiver, s.inner())) }
    }
}

impl Overafter<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::overright_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Overafter<STBox> for &'_ STBox {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let box2 = other;
        unsafe { meos_call!(meos_sys::overafter_stbox_stbox(receiver, box2.inner())) }
    }
}

impl Overafter<STBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overafter_stbox_tstzspan(receiver, s.inner())) }
    }
}

impl Overafter<STBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overafter_stbox_tstzspanset(receiver, ss.inner())) }
    }
}

impl Overafter<TBox> for &'_ TBox {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let box2 = other;
        unsafe { meos_call!(meos_sys::overafter_tbox_tbox(receiver, box2.inner())) }
    }
}

impl Overafter<TBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overafter_tbox_tstzspan(receiver, s.inner())) }
    }
}

impl Overafter<TBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overafter_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overafter_tbox_tstzspanset(receiver, ss.inner())) }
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
        unsafe {
            meos_call!(meos_sys::overbefore_set_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Overbefore<DateSet> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        unsafe {
            meos_call!(meos_sys::overbefore_set_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Overbefore<DateSet> for &'_ DateSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overleft_set_set(receiver, s2.inner())) }
    }
}

impl Overbefore<TsTzSet> for DateTime<Utc> {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = other;
        unsafe {
            meos_call!(meos_sys::overbefore_set_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Overbefore<TsTzSet> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = *other;
        unsafe {
            meos_call!(meos_sys::overbefore_set_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Overbefore<TsTzSet> for &'_ TsTzSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overleft_set_set(receiver, s2.inner())) }
    }
}

impl Overbefore<DateSpan> for NaiveDate {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        unsafe {
            meos_call!(meos_sys::overbefore_span_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Overbefore<DateSpan> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        unsafe {
            meos_call!(meos_sys::overbefore_span_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Overbefore<DateSpan> for &'_ DateSpan {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overleft_span_span(receiver, s2.inner())) }
    }
}

impl Overbefore<DateSpan> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overleft_span_spanset(receiver, ss.inner())) }
    }
}

impl Overbefore<TsTzSpan> for DateTime<Utc> {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = other;
        unsafe {
            meos_call!(meos_sys::overbefore_span_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Overbefore<TsTzSpan> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = *other;
        unsafe {
            meos_call!(meos_sys::overbefore_span_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Overbefore<TsTzSpan> for &'_ TBox {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::overbefore_tstzspan_tbox(receiver, bbox.inner())) }
    }
}

impl Overbefore<TsTzSpan> for &'_ STBox {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::overbefore_tstzspan_stbox(receiver, bbox.inner())) }
    }
}

impl Overbefore<TsTzSpan> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overleft_span_span(receiver, s2.inner())) }
    }
}

impl Overbefore<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overleft_span_spanset(receiver, ss.inner())) }
    }
}

impl Overbefore<DateSpanSet> for NaiveDate {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        unsafe {
            meos_call!(meos_sys::overbefore_spanset_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Overbefore<DateSpanSet> for &'_ NaiveDate {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        unsafe {
            meos_call!(meos_sys::overbefore_spanset_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        }
    }
}

impl Overbefore<DateSpanSet> for &'_ DateSpan {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overleft_spanset_span(receiver, s.inner())) }
    }
}

impl Overbefore<DateSpanSet> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::overleft_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Overbefore<TsTzSpanSet> for DateTime<Utc> {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = other;
        unsafe {
            meos_call!(meos_sys::overbefore_spanset_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Overbefore<TsTzSpanSet> for &'_ DateTime<Utc> {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = *other;
        unsafe {
            meos_call!(meos_sys::overbefore_spanset_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        }
    }
}

impl Overbefore<TsTzSpanSet> for &'_ TBox {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        unsafe {
            meos_call!(meos_sys::overbefore_tstzspanset_tbox(
                receiver,
                bbox.inner()
            ))
        }
    }
}

impl Overbefore<TsTzSpanSet> for &'_ STBox {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        unsafe {
            meos_call!(meos_sys::overbefore_tstzspanset_stbox(
                receiver,
                bbox.inner()
            ))
        }
    }
}

impl Overbefore<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overleft_spanset_span(receiver, s.inner())) }
    }
}

impl Overbefore<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::overleft_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Overbefore<STBox> for &'_ STBox {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let box2 = other;
        unsafe { meos_call!(meos_sys::overbefore_stbox_stbox(receiver, box2.inner())) }
    }
}

impl Overbefore<STBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overbefore_stbox_tstzspan(receiver, s.inner())) }
    }
}

impl Overbefore<STBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overbefore_stbox_tstzspanset(receiver, ss.inner())) }
    }
}

impl Overbefore<TBox> for &'_ TBox {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let box2 = other;
        unsafe { meos_call!(meos_sys::overbefore_tbox_tbox(receiver, box2.inner())) }
    }
}

impl Overbefore<TBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overbefore_tbox_tstzspan(receiver, s.inner())) }
    }
}

impl Overbefore<TBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overbefore_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overbefore_tbox_tstzspanset(receiver, ss.inner())) }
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
        unsafe { meos_call!(meos_sys::overlaps_span_span(receiver, s2.inner())) }
    }
}

impl Overlaps<BigIntSpan> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overlaps_span_spanset(receiver, ss.inner())) }
    }
}

impl Overlaps<DateSpan> for &'_ DateSpan {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overlaps_span_span(receiver, s2.inner())) }
    }
}

impl Overlaps<DateSpan> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overlaps_span_spanset(receiver, ss.inner())) }
    }
}

impl Overlaps<FloatSpan> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overlaps_span_span(receiver, s2.inner())) }
    }
}

impl Overlaps<FloatSpan> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overlaps_span_spanset(receiver, ss.inner())) }
    }
}

impl Overlaps<IntSpan> for &'_ IntSpan {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overlaps_span_span(receiver, s2.inner())) }
    }
}

impl Overlaps<IntSpan> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overlaps_span_spanset(receiver, ss.inner())) }
    }
}

impl Overlaps<TsTzSpan> for &'_ TBox {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::overlaps_tstzspan_tbox(receiver, bbox.inner())) }
    }
}

impl Overlaps<TsTzSpan> for &'_ STBox {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::overlaps_tstzspan_stbox(receiver, bbox.inner())) }
    }
}

impl Overlaps<TsTzSpan> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overlaps_span_span(receiver, s2.inner())) }
    }
}

impl Overlaps<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overlaps_span_spanset(receiver, ss.inner())) }
    }
}

impl Overlaps<BigIntSpanSet> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overlaps_spanset_span(receiver, s.inner())) }
    }
}

impl Overlaps<BigIntSpanSet> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::overlaps_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Overlaps<DateSpanSet> for &'_ DateSpan {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overlaps_spanset_span(receiver, s.inner())) }
    }
}

impl Overlaps<DateSpanSet> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::overlaps_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Overlaps<FloatSpanSet> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overlaps_spanset_span(receiver, s.inner())) }
    }
}

impl Overlaps<FloatSpanSet> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::overlaps_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Overlaps<IntSpanSet> for &'_ IntSpan {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overlaps_spanset_span(receiver, s.inner())) }
    }
}

impl Overlaps<IntSpanSet> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::overlaps_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Overlaps<TsTzSpanSet> for &'_ TBox {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::overlaps_tstzspanset_tbox(receiver, bbox.inner())) }
    }
}

impl Overlaps<TsTzSpanSet> for &'_ STBox {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::overlaps_tstzspanset_stbox(receiver, bbox.inner())) }
    }
}

impl Overlaps<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overlaps_spanset_span(receiver, s.inner())) }
    }
}

impl Overlaps<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::overlaps_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Overlaps<STBox> for &'_ STBox {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let box2 = other;
        unsafe { meos_call!(meos_sys::overlaps_stbox_stbox(receiver, box2.inner())) }
    }
}

impl Overlaps<STBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overlaps_stbox_tstzspan(receiver, s.inner())) }
    }
}

impl Overlaps<STBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overlaps_stbox_tstzspanset(receiver, ss.inner())) }
    }
}

impl Overlaps<TBox> for &'_ TBox {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let box2 = other;
        unsafe { meos_call!(meos_sys::overlaps_tbox_tbox(receiver, box2.inner())) }
    }
}

impl Overlaps<TBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overlaps_tbox_tstzspan(receiver, s.inner())) }
    }
}

impl Overlaps<TBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overlaps_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overlaps_tbox_tstzspanset(receiver, ss.inner())) }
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
        unsafe { meos_call!(meos_sys::overleft_set_bigint(receiver, i)) }
    }
}

impl Overleft<BigIntSet> for &'_ i64 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::overleft_set_bigint(receiver, i)) }
    }
}

impl Overleft<BigIntSet> for &'_ BigIntSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overleft_set_set(receiver, s2.inner())) }
    }
}

impl Overleft<FloatSet> for f64 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        unsafe { meos_call!(meos_sys::overleft_set_float(receiver, d)) }
    }
}

impl Overleft<FloatSet> for &'_ f64 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        unsafe { meos_call!(meos_sys::overleft_set_float(receiver, d)) }
    }
}

impl Overleft<FloatSet> for &'_ FloatSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overleft_set_set(receiver, s2.inner())) }
    }
}

impl Overleft<IntSet> for i32 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::overleft_set_int(receiver, i)) }
    }
}

impl Overleft<IntSet> for &'_ i32 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::overleft_set_int(receiver, i)) }
    }
}

impl Overleft<IntSet> for &'_ IntSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overleft_set_set(receiver, s2.inner())) }
    }
}

impl Overleft<TextSet> for &'_ str {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let txt = other;
        let txt = crate::utils::to_ctext(txt);
        unsafe { meos_call!(meos_sys::overleft_set_text(receiver, txt.as_ptr())) }
    }
}

impl Overleft<TextSet> for &'_ TextSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overleft_set_set(receiver, s2.inner())) }
    }
}

impl Overleft<BigIntSpan> for i64 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::overleft_span_bigint(receiver, i)) }
    }
}

impl Overleft<BigIntSpan> for &'_ i64 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::overleft_span_bigint(receiver, i)) }
    }
}

impl Overleft<BigIntSpan> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overleft_span_span(receiver, s2.inner())) }
    }
}

impl Overleft<BigIntSpan> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overleft_span_spanset(receiver, ss.inner())) }
    }
}

impl Overleft<DateSpan> for &'_ DateSpan {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overleft_span_span(receiver, s2.inner())) }
    }
}

impl Overleft<DateSpan> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overleft_span_spanset(receiver, ss.inner())) }
    }
}

impl Overleft<FloatSpan> for f64 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        unsafe { meos_call!(meos_sys::overleft_span_float(receiver, d)) }
    }
}

impl Overleft<FloatSpan> for &'_ f64 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        unsafe { meos_call!(meos_sys::overleft_span_float(receiver, d)) }
    }
}

impl Overleft<FloatSpan> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overleft_span_span(receiver, s2.inner())) }
    }
}

impl Overleft<FloatSpan> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overleft_span_spanset(receiver, ss.inner())) }
    }
}

impl Overleft<IntSpan> for i32 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::overleft_span_int(receiver, i)) }
    }
}

impl Overleft<IntSpan> for &'_ i32 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::overleft_span_int(receiver, i)) }
    }
}

impl Overleft<IntSpan> for &'_ IntSpan {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overleft_span_span(receiver, s2.inner())) }
    }
}

impl Overleft<IntSpan> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overleft_span_spanset(receiver, ss.inner())) }
    }
}

impl Overleft<TsTzSpan> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overleft_span_span(receiver, s2.inner())) }
    }
}

impl Overleft<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overleft_span_spanset(receiver, ss.inner())) }
    }
}

impl Overleft<BigIntSpanSet> for i64 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::overleft_spanset_bigint(receiver, i)) }
    }
}

impl Overleft<BigIntSpanSet> for &'_ i64 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::overleft_spanset_bigint(receiver, i)) }
    }
}

impl Overleft<BigIntSpanSet> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overleft_spanset_span(receiver, s.inner())) }
    }
}

impl Overleft<BigIntSpanSet> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::overleft_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Overleft<DateSpanSet> for &'_ DateSpan {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overleft_spanset_span(receiver, s.inner())) }
    }
}

impl Overleft<DateSpanSet> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::overleft_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Overleft<FloatSpanSet> for f64 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        unsafe { meos_call!(meos_sys::overleft_spanset_float(receiver, d)) }
    }
}

impl Overleft<FloatSpanSet> for &'_ f64 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        unsafe { meos_call!(meos_sys::overleft_spanset_float(receiver, d)) }
    }
}

impl Overleft<FloatSpanSet> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overleft_spanset_span(receiver, s.inner())) }
    }
}

impl Overleft<FloatSpanSet> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::overleft_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Overleft<IntSpanSet> for i32 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::overleft_spanset_int(receiver, i)) }
    }
}

impl Overleft<IntSpanSet> for &'_ i32 {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::overleft_spanset_int(receiver, i)) }
    }
}

impl Overleft<IntSpanSet> for &'_ IntSpan {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overleft_spanset_span(receiver, s.inner())) }
    }
}

impl Overleft<IntSpanSet> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::overleft_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Overleft<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overleft_spanset_span(receiver, s.inner())) }
    }
}

impl Overleft<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overleft_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::overleft_spanset_spanset(receiver, ss2.inner())) }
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
        unsafe { meos_call!(meos_sys::overright_set_bigint(receiver, i)) }
    }
}

impl Overright<BigIntSet> for &'_ i64 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::overright_set_bigint(receiver, i)) }
    }
}

impl Overright<BigIntSet> for &'_ BigIntSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overright_set_set(receiver, s2.inner())) }
    }
}

impl Overright<FloatSet> for f64 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        unsafe { meos_call!(meos_sys::overright_set_float(receiver, d)) }
    }
}

impl Overright<FloatSet> for &'_ f64 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        unsafe { meos_call!(meos_sys::overright_set_float(receiver, d)) }
    }
}

impl Overright<FloatSet> for &'_ FloatSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overright_set_set(receiver, s2.inner())) }
    }
}

impl Overright<IntSet> for i32 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::overright_set_int(receiver, i)) }
    }
}

impl Overright<IntSet> for &'_ i32 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::overright_set_int(receiver, i)) }
    }
}

impl Overright<IntSet> for &'_ IntSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overright_set_set(receiver, s2.inner())) }
    }
}

impl Overright<TextSet> for &'_ str {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let txt = other;
        let txt = crate::utils::to_ctext(txt);
        unsafe { meos_call!(meos_sys::overright_set_text(receiver, txt.as_ptr())) }
    }
}

impl Overright<TextSet> for &'_ TextSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overright_set_set(receiver, s2.inner())) }
    }
}

impl Overright<BigIntSpan> for i64 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::overright_span_bigint(receiver, i)) }
    }
}

impl Overright<BigIntSpan> for &'_ i64 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::overright_span_bigint(receiver, i)) }
    }
}

impl Overright<BigIntSpan> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overright_span_span(receiver, s2.inner())) }
    }
}

impl Overright<BigIntSpan> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overright_span_spanset(receiver, ss.inner())) }
    }
}

impl Overright<DateSpan> for &'_ DateSpan {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overright_span_span(receiver, s2.inner())) }
    }
}

impl Overright<DateSpan> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overright_span_spanset(receiver, ss.inner())) }
    }
}

impl Overright<FloatSpan> for f64 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        unsafe { meos_call!(meos_sys::overright_span_float(receiver, d)) }
    }
}

impl Overright<FloatSpan> for &'_ f64 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        unsafe { meos_call!(meos_sys::overright_span_float(receiver, d)) }
    }
}

impl Overright<FloatSpan> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overright_span_span(receiver, s2.inner())) }
    }
}

impl Overright<FloatSpan> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overright_span_spanset(receiver, ss.inner())) }
    }
}

impl Overright<IntSpan> for i32 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::overright_span_int(receiver, i)) }
    }
}

impl Overright<IntSpan> for &'_ i32 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::overright_span_int(receiver, i)) }
    }
}

impl Overright<IntSpan> for &'_ IntSpan {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overright_span_span(receiver, s2.inner())) }
    }
}

impl Overright<IntSpan> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overright_span_spanset(receiver, ss.inner())) }
    }
}

impl Overright<TsTzSpan> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::overright_span_span(receiver, s2.inner())) }
    }
}

impl Overright<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::overright_span_spanset(receiver, ss.inner())) }
    }
}

impl Overright<BigIntSpanSet> for i64 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::overright_spanset_bigint(receiver, i)) }
    }
}

impl Overright<BigIntSpanSet> for &'_ i64 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::overright_spanset_bigint(receiver, i)) }
    }
}

impl Overright<BigIntSpanSet> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overright_spanset_span(receiver, s.inner())) }
    }
}

impl Overright<BigIntSpanSet> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::overright_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Overright<DateSpanSet> for &'_ DateSpan {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overright_spanset_span(receiver, s.inner())) }
    }
}

impl Overright<DateSpanSet> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::overright_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Overright<FloatSpanSet> for f64 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        unsafe { meos_call!(meos_sys::overright_spanset_float(receiver, d)) }
    }
}

impl Overright<FloatSpanSet> for &'_ f64 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        unsafe { meos_call!(meos_sys::overright_spanset_float(receiver, d)) }
    }
}

impl Overright<FloatSpanSet> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overright_spanset_span(receiver, s.inner())) }
    }
}

impl Overright<FloatSpanSet> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::overright_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Overright<IntSpanSet> for i32 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::overright_spanset_int(receiver, i)) }
    }
}

impl Overright<IntSpanSet> for &'_ i32 {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::overright_spanset_int(receiver, i)) }
    }
}

impl Overright<IntSpanSet> for &'_ IntSpan {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overright_spanset_span(receiver, s.inner())) }
    }
}

impl Overright<IntSpanSet> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::overright_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Overright<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::overright_spanset_span(receiver, s.inner())) }
    }
}

impl Overright<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn overright_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::overright_spanset_spanset(receiver, ss2.inner())) }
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
        unsafe { meos_call!(meos_sys::right_set_bigint(receiver, i)) }
    }
}

impl Right<BigIntSet> for &'_ i64 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::right_set_bigint(receiver, i)) }
    }
}

impl Right<BigIntSet> for &'_ BigIntSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::right_set_set(receiver, s2.inner())) }
    }
}

impl Right<FloatSet> for f64 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        unsafe { meos_call!(meos_sys::right_set_float(receiver, d)) }
    }
}

impl Right<FloatSet> for &'_ f64 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        unsafe { meos_call!(meos_sys::right_set_float(receiver, d)) }
    }
}

impl Right<FloatSet> for &'_ FloatSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::right_set_set(receiver, s2.inner())) }
    }
}

impl Right<IntSet> for i32 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::right_set_int(receiver, i)) }
    }
}

impl Right<IntSet> for &'_ i32 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::right_set_int(receiver, i)) }
    }
}

impl Right<IntSet> for &'_ IntSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::right_set_set(receiver, s2.inner())) }
    }
}

impl Right<TextSet> for &'_ str {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let txt = other;
        let txt = crate::utils::to_ctext(txt);
        unsafe { meos_call!(meos_sys::right_set_text(receiver, txt.as_ptr())) }
    }
}

impl Right<TextSet> for &'_ TextSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::right_set_set(receiver, s2.inner())) }
    }
}

impl Right<BigIntSpan> for i64 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::right_span_bigint(receiver, i)) }
    }
}

impl Right<BigIntSpan> for &'_ i64 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::right_span_bigint(receiver, i)) }
    }
}

impl Right<BigIntSpan> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::right_span_span(receiver, s2.inner())) }
    }
}

impl Right<BigIntSpan> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::right_span_spanset(receiver, ss.inner())) }
    }
}

impl Right<DateSpan> for &'_ DateSpan {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::right_span_span(receiver, s2.inner())) }
    }
}

impl Right<DateSpan> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::right_span_spanset(receiver, ss.inner())) }
    }
}

impl Right<FloatSpan> for f64 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        unsafe { meos_call!(meos_sys::right_span_float(receiver, d)) }
    }
}

impl Right<FloatSpan> for &'_ f64 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        unsafe { meos_call!(meos_sys::right_span_float(receiver, d)) }
    }
}

impl Right<FloatSpan> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::right_span_span(receiver, s2.inner())) }
    }
}

impl Right<FloatSpan> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::right_span_spanset(receiver, ss.inner())) }
    }
}

impl Right<IntSpan> for i32 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::right_span_int(receiver, i)) }
    }
}

impl Right<IntSpan> for &'_ i32 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::right_span_int(receiver, i)) }
    }
}

impl Right<IntSpan> for &'_ IntSpan {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::right_span_span(receiver, s2.inner())) }
    }
}

impl Right<IntSpan> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::right_span_spanset(receiver, ss.inner())) }
    }
}

impl Right<TsTzSpan> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        unsafe { meos_call!(meos_sys::right_span_span(receiver, s2.inner())) }
    }
}

impl Right<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::right_span_spanset(receiver, ss.inner())) }
    }
}

impl Right<BigIntSpanSet> for i64 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::right_spanset_bigint(receiver, i)) }
    }
}

impl Right<BigIntSpanSet> for &'_ i64 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::right_spanset_bigint(receiver, i)) }
    }
}

impl Right<BigIntSpanSet> for &'_ BigIntSpan {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::right_spanset_span(receiver, s.inner())) }
    }
}

impl Right<BigIntSpanSet> for &'_ BigIntSpanSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::right_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Right<DateSpanSet> for &'_ DateSpan {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::right_spanset_span(receiver, s.inner())) }
    }
}

impl Right<DateSpanSet> for &'_ DateSpanSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::right_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Right<FloatSpanSet> for f64 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        unsafe { meos_call!(meos_sys::right_spanset_float(receiver, d)) }
    }
}

impl Right<FloatSpanSet> for &'_ f64 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        unsafe { meos_call!(meos_sys::right_spanset_float(receiver, d)) }
    }
}

impl Right<FloatSpanSet> for &'_ FloatSpan {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::right_spanset_span(receiver, s.inner())) }
    }
}

impl Right<FloatSpanSet> for &'_ FloatSpanSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::right_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Right<IntSpanSet> for i32 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        unsafe { meos_call!(meos_sys::right_spanset_int(receiver, i)) }
    }
}

impl Right<IntSpanSet> for &'_ i32 {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        unsafe { meos_call!(meos_sys::right_spanset_int(receiver, i)) }
    }
}

impl Right<IntSpanSet> for &'_ IntSpan {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::right_spanset_span(receiver, s.inner())) }
    }
}

impl Right<IntSpanSet> for &'_ IntSpanSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::right_spanset_spanset(receiver, ss2.inner())) }
    }
}

impl Right<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::right_spanset_span(receiver, s.inner())) }
    }
}

impl Right<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn right_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        unsafe { meos_call!(meos_sys::right_spanset_spanset(receiver, ss2.inner())) }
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
        unsafe { meos_call!(meos_sys::same_tstzspan_tbox(receiver, bbox.inner())) }
    }
}

impl Same<TsTzSpan> for &'_ STBox {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::same_tstzspan_stbox(receiver, bbox.inner())) }
    }
}

impl Same<TsTzSpanSet> for &'_ TBox {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::same_tstzspanset_tbox(receiver, bbox.inner())) }
    }
}

impl Same<TsTzSpanSet> for &'_ STBox {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let bbox = other;
        unsafe { meos_call!(meos_sys::same_tstzspanset_stbox(receiver, bbox.inner())) }
    }
}

impl Same<STBox> for &'_ STBox {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let box2 = other;
        unsafe { meos_call!(meos_sys::same_stbox_stbox(receiver, box2.inner())) }
    }
}

impl Same<STBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::same_stbox_tstzspan(receiver, s.inner())) }
    }
}

impl Same<STBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::STBox, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::same_stbox_tstzspanset(receiver, ss.inner())) }
    }
}

impl Same<TBox> for &'_ TBox {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let box2 = other;
        unsafe { meos_call!(meos_sys::same_tbox_tbox(receiver, box2.inner())) }
    }
}

impl Same<TBox> for &'_ TsTzSpan {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let s = other;
        unsafe { meos_call!(meos_sys::same_tbox_tstzspan(receiver, s.inner())) }
    }
}

impl Same<TBox> for &'_ TsTzSpanSet {
    type Output = bool;
    unsafe fn same_of(receiver: *const meos_sys::TBox, other: Self) -> Self::Output {
        let ss = other;
        unsafe { meos_call!(meos_sys::same_tbox_tstzspanset(receiver, ss.inner())) }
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
        BigIntSet::from_nullable(unsafe { meos_call!(meos_sys::union_set_bigint(receiver, i)) })
    }
}

impl Union<BigIntSet> for &'_ i64 {
    type Output = Option<BigIntSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        BigIntSet::from_nullable(unsafe { meos_call!(meos_sys::union_set_bigint(receiver, i)) })
    }
}

impl Union<BigIntSet> for &'_ BigIntSet {
    type Output = Option<BigIntSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        BigIntSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_set_set(receiver, s2.inner()))
        })
    }
}

impl Union<BigIntSet> for &'_ BigIntSpan {
    type Output = Option<BigIntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_set_span(receiver, s.inner()))
        })
    }
}

impl Union<BigIntSet> for &'_ BigIntSpanSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_set_spanset(receiver, ss.inner()))
        })
    }
}

impl Union<DateSet> for NaiveDate {
    type Output = Option<DateSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        DateSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_set_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        })
    }
}

impl Union<DateSet> for &'_ NaiveDate {
    type Output = Option<DateSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        DateSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_set_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        })
    }
}

impl Union<DateSet> for &'_ DateSet {
    type Output = Option<DateSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        DateSet::from_nullable(unsafe { meos_call!(meos_sys::union_set_set(receiver, s2.inner())) })
    }
}

impl Union<DateSet> for &'_ DateSpan {
    type Output = Option<DateSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_set_span(receiver, s.inner()))
        })
    }
}

impl Union<DateSet> for &'_ DateSpanSet {
    type Output = Option<DateSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_set_spanset(receiver, ss.inner()))
        })
    }
}

impl Union<FloatSet> for f64 {
    type Output = Option<FloatSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = other;
        FloatSet::from_nullable(unsafe { meos_call!(meos_sys::union_set_float(receiver, d)) })
    }
}

impl Union<FloatSet> for &'_ f64 {
    type Output = Option<FloatSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let d = *other;
        FloatSet::from_nullable(unsafe { meos_call!(meos_sys::union_set_float(receiver, d)) })
    }
}

impl Union<FloatSet> for &'_ FloatSet {
    type Output = Option<FloatSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        FloatSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_set_set(receiver, s2.inner()))
        })
    }
}

impl Union<FloatSet> for &'_ FloatSpan {
    type Output = Option<FloatSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_set_span(receiver, s.inner()))
        })
    }
}

impl Union<FloatSet> for &'_ FloatSpanSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_set_spanset(receiver, ss.inner()))
        })
    }
}

impl Union<IntSet> for i32 {
    type Output = Option<IntSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = other;
        IntSet::from_nullable(unsafe { meos_call!(meos_sys::union_set_int(receiver, i)) })
    }
}

impl Union<IntSet> for &'_ i32 {
    type Output = Option<IntSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let i = *other;
        IntSet::from_nullable(unsafe { meos_call!(meos_sys::union_set_int(receiver, i)) })
    }
}

impl Union<IntSet> for &'_ IntSet {
    type Output = Option<IntSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        IntSet::from_nullable(unsafe { meos_call!(meos_sys::union_set_set(receiver, s2.inner())) })
    }
}

impl Union<IntSet> for &'_ IntSpan {
    type Output = Option<IntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        IntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_set_span(receiver, s.inner()))
        })
    }
}

impl Union<IntSet> for &'_ IntSpanSet {
    type Output = Option<IntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        IntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_set_spanset(receiver, ss.inner()))
        })
    }
}

impl Union<TextSet> for &'_ str {
    type Output = Option<TextSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let txt = other;
        let txt = crate::utils::to_ctext(txt);
        TextSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_set_text(receiver, txt.as_ptr()))
        })
    }
}

impl Union<TextSet> for &'_ TextSet {
    type Output = Option<TextSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        TextSet::from_nullable(unsafe { meos_call!(meos_sys::union_set_set(receiver, s2.inner())) })
    }
}

impl Union<TsTzSet> for DateTime<Utc> {
    type Output = Option<TsTzSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = other;
        TsTzSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_set_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }
}

impl Union<TsTzSet> for &'_ DateTime<Utc> {
    type Output = Option<TsTzSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let t = *other;
        TsTzSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_set_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }
}

impl Union<TsTzSet> for &'_ TsTzSet {
    type Output = Option<TsTzSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s2 = other;
        TsTzSet::from_nullable(unsafe { meos_call!(meos_sys::union_set_set(receiver, s2.inner())) })
    }
}

impl Union<TsTzSet> for &'_ TsTzSpan {
    type Output = Option<TsTzSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let s = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_set_span(receiver, s.inner()))
        })
    }
}

impl Union<TsTzSet> for &'_ TsTzSpanSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Set, other: Self) -> Self::Output {
        let ss = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_set_spanset(receiver, ss.inner()))
        })
    }
}

impl Union<BigIntSpan> for i64 {
    type Output = BigIntSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        BigIntSpanSet::from_inner(unsafe { meos_call!(meos_sys::union_span_bigint(receiver, i)) })
    }
}

impl Union<BigIntSpan> for &'_ i64 {
    type Output = BigIntSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        BigIntSpanSet::from_inner(unsafe { meos_call!(meos_sys::union_span_bigint(receiver, i)) })
    }
}

impl Union<BigIntSpan> for &'_ BigIntSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_span_set(receiver, set.inner()))
        })
    }
}

impl Union<BigIntSpan> for &'_ BigIntSpan {
    type Output = BigIntSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        BigIntSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::union_span_span(receiver, s2.inner()))
        })
    }
}

impl Union<BigIntSpan> for &'_ BigIntSpanSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_span_spanset(receiver, ss.inner()))
        })
    }
}

impl Union<DateSpan> for NaiveDate {
    type Output = DateSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        DateSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::union_span_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        })
    }
}

impl Union<DateSpan> for &'_ NaiveDate {
    type Output = DateSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        DateSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::union_span_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        })
    }
}

impl Union<DateSpan> for &'_ DateSet {
    type Output = Option<DateSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_span_set(receiver, set.inner()))
        })
    }
}

impl Union<DateSpan> for &'_ DateSpan {
    type Output = DateSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        DateSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::union_span_span(receiver, s2.inner()))
        })
    }
}

impl Union<DateSpan> for &'_ DateSpanSet {
    type Output = Option<DateSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_span_spanset(receiver, ss.inner()))
        })
    }
}

impl Union<FloatSpan> for f64 {
    type Output = FloatSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = other;
        FloatSpanSet::from_inner(unsafe { meos_call!(meos_sys::union_span_float(receiver, d)) })
    }
}

impl Union<FloatSpan> for &'_ f64 {
    type Output = FloatSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let d = *other;
        FloatSpanSet::from_inner(unsafe { meos_call!(meos_sys::union_span_float(receiver, d)) })
    }
}

impl Union<FloatSpan> for &'_ FloatSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_span_set(receiver, set.inner()))
        })
    }
}

impl Union<FloatSpan> for &'_ FloatSpan {
    type Output = FloatSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        FloatSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::union_span_span(receiver, s2.inner()))
        })
    }
}

impl Union<FloatSpan> for &'_ FloatSpanSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_span_spanset(receiver, ss.inner()))
        })
    }
}

impl Union<IntSpan> for i32 {
    type Output = IntSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = other;
        IntSpanSet::from_inner(unsafe { meos_call!(meos_sys::union_span_int(receiver, i)) })
    }
}

impl Union<IntSpan> for &'_ i32 {
    type Output = IntSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let i = *other;
        IntSpanSet::from_inner(unsafe { meos_call!(meos_sys::union_span_int(receiver, i)) })
    }
}

impl Union<IntSpan> for &'_ IntSet {
    type Output = Option<IntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        IntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_span_set(receiver, set.inner()))
        })
    }
}

impl Union<IntSpan> for &'_ IntSpan {
    type Output = IntSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        IntSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::union_span_span(receiver, s2.inner()))
        })
    }
}

impl Union<IntSpan> for &'_ IntSpanSet {
    type Output = Option<IntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        IntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_span_spanset(receiver, ss.inner()))
        })
    }
}

impl Union<TsTzSpan> for DateTime<Utc> {
    type Output = TsTzSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = other;
        TsTzSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::union_span_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }
}

impl Union<TsTzSpan> for &'_ DateTime<Utc> {
    type Output = TsTzSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let t = *other;
        TsTzSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::union_span_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }
}

impl Union<TsTzSpan> for &'_ TsTzSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let set = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_span_set(receiver, set.inner()))
        })
    }
}

impl Union<TsTzSpan> for &'_ TsTzSpan {
    type Output = TsTzSpanSet;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let s2 = other;
        TsTzSpanSet::from_inner(unsafe {
            meos_call!(meos_sys::union_span_span(receiver, s2.inner()))
        })
    }
}

impl Union<TsTzSpan> for &'_ TsTzSpanSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::Span, other: Self) -> Self::Output {
        let ss = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_span_spanset(receiver, ss.inner()))
        })
    }
}

impl Union<BigIntSpanSet> for i64 {
    type Output = Option<BigIntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_spanset_bigint(receiver, i))
        })
    }
}

impl Union<BigIntSpanSet> for &'_ i64 {
    type Output = Option<BigIntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_spanset_bigint(receiver, i))
        })
    }
}

impl Union<BigIntSpanSet> for &'_ BigIntSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_spanset_set(receiver, set.inner()))
        })
    }
}

impl Union<BigIntSpanSet> for &'_ BigIntSpan {
    type Output = Option<BigIntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_spanset_span(receiver, s.inner()))
        })
    }
}

impl Union<BigIntSpanSet> for &'_ BigIntSpanSet {
    type Output = Option<BigIntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        BigIntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_spanset_spanset(receiver, ss2.inner()))
        })
    }
}

impl Union<DateSpanSet> for NaiveDate {
    type Output = Option<DateSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_spanset_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        })
    }
}

impl Union<DateSpanSet> for &'_ NaiveDate {
    type Output = Option<DateSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_spanset_date(
                receiver,
                crate::utils::to_meos_date(d)
            ))
        })
    }
}

impl Union<DateSpanSet> for &'_ DateSet {
    type Output = Option<DateSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_spanset_set(receiver, set.inner()))
        })
    }
}

impl Union<DateSpanSet> for &'_ DateSpan {
    type Output = Option<DateSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_spanset_span(receiver, s.inner()))
        })
    }
}

impl Union<DateSpanSet> for &'_ DateSpanSet {
    type Output = Option<DateSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        DateSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_spanset_spanset(receiver, ss2.inner()))
        })
    }
}

impl Union<FloatSpanSet> for f64 {
    type Output = Option<FloatSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_spanset_float(receiver, d))
        })
    }
}

impl Union<FloatSpanSet> for &'_ f64 {
    type Output = Option<FloatSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let d = *other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_spanset_float(receiver, d))
        })
    }
}

impl Union<FloatSpanSet> for &'_ FloatSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_spanset_set(receiver, set.inner()))
        })
    }
}

impl Union<FloatSpanSet> for &'_ FloatSpan {
    type Output = Option<FloatSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_spanset_span(receiver, s.inner()))
        })
    }
}

impl Union<FloatSpanSet> for &'_ FloatSpanSet {
    type Output = Option<FloatSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        FloatSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_spanset_spanset(receiver, ss2.inner()))
        })
    }
}

impl Union<IntSpanSet> for i32 {
    type Output = Option<IntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = other;
        IntSpanSet::from_nullable(unsafe { meos_call!(meos_sys::union_spanset_int(receiver, i)) })
    }
}

impl Union<IntSpanSet> for &'_ i32 {
    type Output = Option<IntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let i = *other;
        IntSpanSet::from_nullable(unsafe { meos_call!(meos_sys::union_spanset_int(receiver, i)) })
    }
}

impl Union<IntSpanSet> for &'_ IntSet {
    type Output = Option<IntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        IntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_spanset_set(receiver, set.inner()))
        })
    }
}

impl Union<IntSpanSet> for &'_ IntSpan {
    type Output = Option<IntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        IntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_spanset_span(receiver, s.inner()))
        })
    }
}

impl Union<IntSpanSet> for &'_ IntSpanSet {
    type Output = Option<IntSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        IntSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_spanset_spanset(receiver, ss2.inner()))
        })
    }
}

impl Union<TsTzSpanSet> for DateTime<Utc> {
    type Output = Option<TsTzSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_spanset_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }
}

impl Union<TsTzSpanSet> for &'_ DateTime<Utc> {
    type Output = Option<TsTzSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let t = *other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_spanset_timestamptz(
                receiver,
                crate::utils::to_meos_timestamp(&t)
            ))
        })
    }
}

impl Union<TsTzSpanSet> for &'_ TsTzSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let set = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_spanset_set(receiver, set.inner()))
        })
    }
}

impl Union<TsTzSpanSet> for &'_ TsTzSpan {
    type Output = Option<TsTzSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let s = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_spanset_span(receiver, s.inner()))
        })
    }
}

impl Union<TsTzSpanSet> for &'_ TsTzSpanSet {
    type Output = Option<TsTzSpanSet>;
    unsafe fn union_of(receiver: *const meos_sys::SpanSet, other: Self) -> Self::Output {
        let ss2 = other;
        TsTzSpanSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_spanset_spanset(receiver, ss2.inner()))
        })
    }
}
