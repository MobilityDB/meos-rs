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

use super::{ops, BigIntSpan, FloatSpan, IntSpan, TsTzSpan};
use crate::ParseError;
use chrono::{DateTime, TimeDelta, Utc};
use std::{ffi::c_void, hash::Hash, hash::Hasher, ptr};

/// A TBox of MEOS: the `TBox` it owns, released when dropped.
pub struct TBox {
    inner: ptr::NonNull<meos_sys::TBox>,
}

// SAFETY: one block MEOS allocated, with no reference to the thread that made it.
unsafe impl Send for TBox {}

impl Drop for TBox {
    fn drop(&mut self) {
        unsafe { meos_sys::meos_free(self.inner.as_ptr().cast::<c_void>()) }
    }
}

impl TBox {
    /// The `TBox` the value owns.
    pub fn inner(&self) -> *const meos_sys::TBox {
        self.inner.as_ptr()
    }

    /// The value owning `inner`, a `TBox` MEOS allocated.
    ///
    /// # Panics
    /// On a null pointer.
    pub fn from_inner(inner: *mut meos_sys::TBox) -> Self {
        Self {
            inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        }
    }

    /// The value owning `inner`, or `None` where MEOS answers no TBox.
    pub fn from_nullable(inner: *mut meos_sys::TBox) -> Option<Self> {
        ptr::NonNull::new(inner).map(|inner| Self { inner })
    }

    methods! {

    /// Return the Well-Known Binary (WKB) representation of a temporal box.
    #[doc(alias = "tbox_as_wkb")]
    fn as_binary(&self, variant: impl Into<u8>) -> Vec<u8> = tbox_as_wkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

    /// Return the ASCII hex-encoded Well-Known Binary (HexWKB) representation of a temporal box.
    #[doc(alias = "tbox_as_hexwkb")]
    fn as_hexwkb(&self, variant: impl Into<u8>) -> String = tbox_as_hexwkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

    /// Return the Well-Known Text (WKT) representation of a temporal box.
    #[doc(alias = "tbox_out")]
    fn as_text(&self, maxdd: impl Into<i32>) -> String = tbox_out(self.inner(), Into::<i32>::into(maxdd), &raw mut size_out) [sized size_out];

    /// Return a temporal box with the value span expanded/decreased by a big integer.
    #[doc(alias = "tbigintbox_expand")]
    fn expand_bigint(&self, i: impl Into<i64>) -> Option<TBox> = tbigintbox_expand(self.inner(), Into::<i64>::into(i));

    /// Return a temporal box with the value span expanded/decreased by a double.
    #[doc(alias = "tfloatbox_expand")]
    fn expand_float(&self, d: impl Into<f64>) -> Option<TBox> = tfloatbox_expand(self.inner(), Into::<f64>::into(d));

    /// Return a temporal box with the value span expanded/decreased by an integer.
    #[doc(alias = "tintbox_expand")]
    fn expand_int(&self, i: impl Into<i32>) -> Option<TBox> = tintbox_expand(self.inner(), Into::<i32>::into(i));

    /// Return a temporal box with the time span expanded/decreased by an interval.
    #[doc(alias = "tbox_expand_time")]
    fn expand_time(&self, interv: TimeDelta) -> Option<TBox> = tbox_expand_time(self.inner(), interv);

    /// Convert a big integer into a temporal box.
    #[doc(alias = "bigint_to_tbox")]
    fn from_bigint(i: impl Into<i64>) -> TBox = bigint_to_tbox(Into::<i64>::into(i));

    /// Return a temporal box from a big integer and a timestamptz.
    #[doc(alias = "bigint_timestamptz_to_tbox")]
    fn from_bigint_timestamptz(i: impl Into<i64>, t: DateTime<Utc>) -> TBox = bigint_timestamptz_to_tbox(Into::<i64>::into(i), t);

    /// Return a temporal box from a big integer and a timestamptz span.
    #[doc(alias = "bigint_tstzspan_to_tbox")]
    fn from_bigint_tstzspan(i: impl Into<i64>, s: &TsTzSpan) -> TBox = bigint_tstzspan_to_tbox(Into::<i64>::into(i), s.inner());

    /// Return a temporal box from its Well-Known Binary (WKB) representation.
    #[doc(alias = "tbox_from_wkb")]
    fn from_binary(wkb: &[u8]) -> Result<TBox, ParseError> = tbox_from_wkb(wkb, wkb.len()) [read];

    /// Convert a float into a temporal box.
    #[doc(alias = "float_to_tbox")]
    fn from_float(d: impl Into<f64>) -> TBox = float_to_tbox(Into::<f64>::into(d));

    /// Return a temporal box from a float and a timestamptz.
    #[doc(alias = "float_timestamptz_to_tbox")]
    fn from_float_timestamptz(d: impl Into<f64>, t: DateTime<Utc>) -> TBox = float_timestamptz_to_tbox(Into::<f64>::into(d), t);

    /// Return a temporal box from a float and a timestamptz span.
    #[doc(alias = "float_tstzspan_to_tbox")]
    fn from_float_tstzspan(d: impl Into<f64>, s: &TsTzSpan) -> TBox = float_tstzspan_to_tbox(Into::<f64>::into(d), s.inner());

    /// Return a temporal box from its ASCII hex-encoded Well-Known Binary (WKB) representation.
    #[doc(alias = "tbox_from_hexwkb")]
    fn from_hexwkb(hexwkb: &str) -> Result<TBox, ParseError> = tbox_from_hexwkb(hexwkb) [read hexwkb];

    /// Convert an integer into a temporal box.
    #[doc(alias = "int_to_tbox")]
    fn from_int(i: impl Into<i32>) -> TBox = int_to_tbox(Into::<i32>::into(i));

    /// Return a temporal box from an integer and a timestamptz.
    #[doc(alias = "int_timestamptz_to_tbox")]
    fn from_int_timestamptz(i: impl Into<i32>, t: DateTime<Utc>) -> TBox = int_timestamptz_to_tbox(Into::<i32>::into(i), t);

    /// Return a temporal box from an integer and a timestamptz span.
    #[doc(alias = "int_tstzspan_to_tbox")]
    fn from_int_tstzspan(i: impl Into<i32>, s: &TsTzSpan) -> TBox = int_tstzspan_to_tbox(Into::<i32>::into(i), s.inner());

    /// Return a temporal box from a number span and a timestamptz.
    #[doc(alias = "numspan_timestamptz_to_tbox")]
    fn from_numspan_timestamptz(span: &BigIntSpan, t: DateTime<Utc>) -> TBox = numspan_timestamptz_to_tbox(span.inner(), t);

    /// Return a temporal box from a number span and a timestamptz span.
    #[doc(alias = "numspan_tstzspan_to_tbox")]
    fn from_numspan_tstzspan(s: &BigIntSpan, p: &TsTzSpan) -> TBox = numspan_tstzspan_to_tbox(s.inner(), p.inner());

    /// Return a temporal box from its Well-Known Text (WKT) representation.
    #[doc(alias = "tbox_in")]
    fn from_text(str: &str) -> Result<TBox, ParseError> = tbox_in(str) [read str];

    /// Convert a timestamptz into a temporal box.
    #[doc(alias = "timestamptz_to_tbox")]
    fn from_timestamptz(t: DateTime<Utc>) -> TBox = timestamptz_to_tbox(t);

    /// Return a tile in the time grid of a temporal box.
    #[doc(alias = "tbox_get_time_tile")]
    fn get_time_tile(t: DateTime<Utc>, duration: TimeDelta, torigin: DateTime<Utc>) -> TBox = tbox_get_time_tile(t, duration, torigin);

    /// Return a tile in the value grid of a temporal box.
    #[doc(alias = "tbox_get_value_tile")]
    fn get_value_tile(value: impl Into<f64>, vsize: impl Into<f64>, vorigin: impl Into<f64>) -> TBox = tbox_get_value_tile(Into::<f64>::into(value), Into::<f64>::into(vsize), Into::<f64>::into(vorigin));

    /// Return a tile in the value and time grid of a temporal box.
    #[doc(alias = "tbox_get_value_time_tile")]
    fn get_value_time_tile(value: impl Into<f64>, t: DateTime<Utc>, vsize: impl Into<f64>, duration: TimeDelta, vorigin: impl Into<f64>, torigin: DateTime<Utc>) -> TBox = tbox_get_value_time_tile(Into::<f64>::into(value), t, Into::<f64>::into(vsize), duration, Into::<f64>::into(vorigin), torigin);

    /// Return true if a temporal box has time dimension.
    #[doc(alias = "tbox_hast")]
    fn has_t(&self) -> bool = tbox_hast(self.inner());

    /// Return true if a temporal box has value dimension.
    #[doc(alias = "tbox_hasx")]
    fn has_x(&self) -> bool = tbox_hasx(self.inner());

    /// Return the 64-bit hash of a temporal box using a seed.
    #[doc(alias = "tbox_hash_extended")]
    fn hash_extended(&self, seed: impl Into<u64>) -> u64 = tbox_hash_extended(self.inner(), Into::<u64>::into(seed));

    /// Return the intersection of two temporal boxes.
    #[doc(alias = "intersection_tbox_tbox")]
    fn intersection(&self, box2: &TBox) -> Option<TBox> = intersection_tbox_tbox(self.inner(), box2.inner());

    /// Return true if the first temporal box is to the left of the second one.
    #[doc(alias = "left_tbox_tbox")]
    fn left(&self, box2: &TBox) -> bool = left_tbox_tbox(self.inner(), box2.inner());

    /// Return the nearest approach distance between the temporal boxes.
    #[doc(alias = "nad_tbox_tbox")]
    fn nad(&self, box2: &TBox) -> Option<f64> = nad_tbox_tbox(self.inner(), box2.inner()) [no_answer];

    /// Return true if the first temporal box does not extend to the right of the second one.
    #[doc(alias = "overleft_tbox_tbox")]
    fn overleft(&self, box2: &TBox) -> bool = overleft_tbox_tbox(self.inner(), box2.inner());

    /// Return true if the first temporal box does not extend to the left of the second one.
    #[doc(alias = "overright_tbox_tbox")]
    fn overright(&self, box2: &TBox) -> bool = overright_tbox_tbox(self.inner(), box2.inner());

    /// Return true if the first temporal box is to the right of the second one.
    #[doc(alias = "right_tbox_tbox")]
    fn right(&self, box2: &TBox) -> bool = right_tbox_tbox(self.inner(), box2.inner());

    /// Return a temporal box with the precision of the value span set to a number of decimal places.
    #[doc(alias = "tbox_round")]
    fn round(&self, maxdd: impl Into<i32>) -> TBox = tbox_round(self.inner(), Into::<i32>::into(maxdd));

    /// Return a temporal box with the time span scaled by an interval.
    #[doc(alias = "tbox_scale_time")]
    fn scale_time(&self, duration: TimeDelta) -> TBox = tbox_scale_time(self.inner(), duration);

    /// Return a temporal big integer box with the value span scaled to a width.
    #[doc(alias = "tbigintbox_scale_value")]
    fn scale_value_bigint(&self, width: impl Into<i64>) -> TBox = tbigintbox_scale_value(self.inner(), Into::<i64>::into(width));

    /// Return a temporal float box with the value span scaled to a width.
    #[doc(alias = "tfloatbox_scale_value")]
    fn scale_value_float(&self, width: impl Into<f64>) -> TBox = tfloatbox_scale_value(self.inner(), Into::<f64>::into(width));

    /// Return a temporal integer box with the value span scaled to a width.
    #[doc(alias = "tintbox_scale_value")]
    fn scale_value_int(&self, width: impl Into<i32>) -> TBox = tintbox_scale_value(self.inner(), Into::<i32>::into(width));

    /// Return a temporal box with the time span shifted and scaled by two intervals.
    #[doc(alias = "tbox_shift_scale_time")]
    fn shift_scale_time(&self, shift: TimeDelta, duration: TimeDelta) -> TBox = tbox_shift_scale_time(self.inner(), shift, duration);

    /// Return a temporal big integer box with the value span shifted by a value and scaled to a width.
    #[doc(alias = "tbigintbox_shift_scale_value")]
    fn shift_scale_value_bigint(&self, shift: impl Into<i64>, width: impl Into<i64>) -> TBox = tbigintbox_shift_scale_value(self.inner(), Into::<i64>::into(shift), Into::<i64>::into(width));

    /// Return a temporal float box with the value span shifted by a value and scaled to a width.
    #[doc(alias = "tfloatbox_shift_scale_value")]
    fn shift_scale_value_float(&self, shift: impl Into<f64>, width: impl Into<f64>) -> TBox = tfloatbox_shift_scale_value(self.inner(), Into::<f64>::into(shift), Into::<f64>::into(width));

    /// Return a temporal integer box with the value span shifted by a value and scaled to a width.
    #[doc(alias = "tintbox_shift_scale_value")]
    fn shift_scale_value_int(&self, shift: impl Into<i32>, width: impl Into<i32>) -> TBox = tintbox_shift_scale_value(self.inner(), Into::<i32>::into(shift), Into::<i32>::into(width));

    /// Return a temporal box with the time span shifted by an interval.
    #[doc(alias = "tbox_shift_time")]
    fn shift_time(&self, shift: TimeDelta) -> TBox = tbox_shift_time(self.inner(), shift);

    /// Return a temporal big integer box with the value span shifted by a value.
    #[doc(alias = "tbigintbox_shift_value")]
    fn shift_value_bigint(&self, shift: impl Into<i64>) -> TBox = tbigintbox_shift_value(self.inner(), Into::<i64>::into(shift));

    /// Return a temporal float box with the value span shifted by a value.
    #[doc(alias = "tfloatbox_shift_value")]
    fn shift_value_float(&self, shift: impl Into<f64>) -> TBox = tfloatbox_shift_value(self.inner(), Into::<f64>::into(shift));

    /// Return a temporal integer box with the value span shifted by a value.
    #[doc(alias = "tintbox_shift_value")]
    fn shift_value_int(&self, shift: impl Into<i32>) -> TBox = tintbox_shift_value(self.inner(), Into::<i32>::into(shift));

    /// Return the sort key of a temporal box, the bytes whose unsigned byte order is the order of #tbox_cmp and whose byte equality is #tbox_eq.
    #[doc(alias = "tbox_sortkey")]
    fn sortkey(&self) -> Vec<u8> = tbox_sortkey(self.inner(), &raw mut size_out) [sized size_out];

    /// Return in the last argument the maximum T value of a temporal box.
    #[doc(alias = "tbox_tmax")]
    fn t_max(&self) -> Option<DateTime<Utc>> = tbox_tmax(self.inner(), &raw mut result) [found result];

    /// Return in the last argument whether the maximum T value of a temporal box is inclusive.
    #[doc(alias = "tbox_tmax_inc")]
    fn t_max_inc(&self) -> Option<bool> = tbox_tmax_inc(self.inner(), &raw mut result) [found result];

    /// Return in the last argument the minimum T value of a temporal box.
    #[doc(alias = "tbox_tmin")]
    fn t_min(&self) -> Option<DateTime<Utc>> = tbox_tmin(self.inner(), &raw mut result) [found result];

    /// Return in the last argument whether the minimum T value of a temporal box is inclusive.
    #[doc(alias = "tbox_tmin_inc")]
    fn t_min_inc(&self) -> Option<bool> = tbox_tmin_inc(self.inner(), &raw mut result) [found result];

    /// Return the time tiles of a temporal box.
    #[doc(alias = "tbox_time_tiles")]
    fn time_tiles(&self, duration: TimeDelta, torigin: DateTime<Utc>, border_inc: impl Into<bool>) -> Vec<TBox> = tbox_time_tiles(self.inner(), duration, torigin, Into::<bool>::into(border_inc), &raw mut count) [block count];

    /// Return the time tiles of a temporal big integer box.
    #[doc(alias = "tbigintbox_time_tiles")]
    fn time_tiles_bigint(&self, duration: TimeDelta, torigin: DateTime<Utc>, border_inc: impl Into<bool>) -> Vec<TBox> = tbigintbox_time_tiles(self.inner(), duration, torigin, Into::<bool>::into(border_inc), &raw mut count) [block count];

    /// Return the time tiles of a temporal float box.
    #[doc(alias = "tfloatbox_time_tiles")]
    fn time_tiles_float(&self, duration: TimeDelta, torigin: DateTime<Utc>, border_inc: impl Into<bool>) -> Vec<TBox> = tfloatbox_time_tiles(self.inner(), duration, torigin, Into::<bool>::into(border_inc), &raw mut count) [block count];

    /// Return the time tiles of a temporal integer box.
    #[doc(alias = "tintbox_time_tiles")]
    fn time_tiles_int(&self, duration: TimeDelta, torigin: DateTime<Utc>, border_inc: impl Into<bool>) -> Vec<TBox> = tintbox_time_tiles(self.inner(), duration, torigin, Into::<bool>::into(border_inc), &raw mut count) [block count];

    /// Convert a temporal box into a big integer span.
    #[doc(alias = "tbox_to_bigintspan")]
    fn to_bigintspan(&self) -> BigIntSpan = tbox_to_bigintspan(self.inner());

    /// Convert a temporal box into a float span.
    #[doc(alias = "tbox_to_floatspan")]
    fn to_floatspan(&self) -> FloatSpan = tbox_to_floatspan(self.inner());

    /// Convert a temporal box into an integer span.
    #[doc(alias = "tbox_to_intspan")]
    fn to_intspan(&self) -> IntSpan = tbox_to_intspan(self.inner());

    /// Convert a temporal box into a timestamptz span.
    #[doc(alias = "tbox_to_tstzspan")]
    fn to_tstzspan(&self) -> TsTzSpan = tbox_to_tstzspan(self.inner());

    /// Return the union of two temporal boxes.
    #[doc(alias = "union_tbox_tbox")]
    fn union(&self, box2: &TBox, strict: bool) -> TBox = union_tbox_tbox(self.inner(), box2.inner(), strict);

    /// Return the value tiles of a temporal big integer box.
    #[doc(alias = "tbigintbox_value_tiles")]
    fn value_tiles_bigint(&self, vsize: impl Into<i64>, vorigin: impl Into<i64>, border_inc: impl Into<bool>) -> Vec<TBox> = tbigintbox_value_tiles(self.inner(), Into::<i64>::into(vsize), Into::<i64>::into(vorigin), Into::<bool>::into(border_inc), &raw mut count) [block count];

    /// Return the value tiles of a temporal float box.
    #[doc(alias = "tfloatbox_value_tiles")]
    fn value_tiles_float(&self, vsize: impl Into<f64>, vorigin: impl Into<f64>, border_inc: impl Into<bool>) -> Vec<TBox> = tfloatbox_value_tiles(self.inner(), Into::<f64>::into(vsize), Into::<f64>::into(vorigin), Into::<bool>::into(border_inc), &raw mut count) [block count];

    /// Return the value tiles of a temporal integer box.
    #[doc(alias = "tintbox_value_tiles")]
    fn value_tiles_int(&self, vsize: impl Into<i32>, vorigin: impl Into<i32>, border_inc: impl Into<bool>) -> Vec<TBox> = tintbox_value_tiles(self.inner(), Into::<i32>::into(vsize), Into::<i32>::into(vorigin), Into::<bool>::into(border_inc), &raw mut count) [block count];

    /// Return the tiles of a temporal big integer box.
    #[doc(alias = "tbigintbox_value_time_tiles")]
    fn value_time_tiles_bigint(&self, vsize: impl Into<i64>, duration: TimeDelta, vorigin: impl Into<i64>, torigin: DateTime<Utc>, border_inc: impl Into<bool>) -> Vec<TBox> = tbigintbox_value_time_tiles(self.inner(), Into::<i64>::into(vsize), duration, Into::<i64>::into(vorigin), torigin, Into::<bool>::into(border_inc), &raw mut count) [block count];

    /// Return the tiles of a temporal float box.
    #[doc(alias = "tfloatbox_value_time_tiles")]
    fn value_time_tiles_float(&self, vsize: impl Into<f64>, duration: TimeDelta, vorigin: impl Into<f64>, torigin: DateTime<Utc>, border_inc: impl Into<bool>) -> Vec<TBox> = tfloatbox_value_time_tiles(self.inner(), Into::<f64>::into(vsize), duration, Into::<f64>::into(vorigin), torigin, Into::<bool>::into(border_inc), &raw mut count) [block count];

    /// Return the tiles of a temporal integer box.
    #[doc(alias = "tintbox_value_time_tiles")]
    fn value_time_tiles_int(&self, vsize: impl Into<i32>, duration: TimeDelta, vorigin: impl Into<i32>, torigin: DateTime<Utc>, border_inc: impl Into<bool>) -> Vec<TBox> = tintbox_value_time_tiles(self.inner(), Into::<i32>::into(vsize), duration, Into::<i32>::into(vorigin), torigin, Into::<bool>::into(border_inc), &raw mut count) [block count];

    /// Return in the last argument the maximum X value of a temporal box as a double.
    #[doc(alias = "tbox_xmax")]
    fn x_max(&self) -> Option<f64> = tbox_xmax(self.inner(), &raw mut result) [found result];

    /// Return in the last argument whether the maximum X value of a temporal box is inclusive.
    #[doc(alias = "tbox_xmax_inc")]
    fn x_max_inc(&self) -> Option<bool> = tbox_xmax_inc(self.inner(), &raw mut result) [found result];

    /// Return in the last argument the minimum X value of a temporal box as a double.
    #[doc(alias = "tbox_xmin")]
    fn x_min(&self) -> Option<f64> = tbox_xmin(self.inner(), &raw mut result) [found result];

    /// Return in the last argument whether the minimum X value of a temporal box is inclusive.
    #[doc(alias = "tbox_xmin_inc")]
    fn x_min_inc(&self) -> Option<bool> = tbox_xmin_inc(self.inner(), &raw mut result) [found result];
    }

    /// Return true if a temporal box and the box of a timestamptz span are adjacent.
    ///
    /// Over each operand type `ops::Adjacent` is implemented for.
    #[doc(alias = "adjacent_tbox_tbox")]
    #[doc(alias = "adjacent_tbox_tstzspan")]
    #[doc(alias = "adjacent_tbox_tstzspanset")]
    pub fn adjacent<O: ops::Adjacent<TBox>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::adjacent_of(self.inner(), other) }
    }

    /// Return true if a temporal box is after the box of a timestamptz span.
    ///
    /// Over each operand type `ops::After` is implemented for.
    #[doc(alias = "after_tbox_tbox")]
    #[doc(alias = "after_tbox_tstzspan")]
    #[doc(alias = "after_tbox_tstzspanset")]
    pub fn after<O: ops::After<TBox>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::after_of(self.inner(), other) }
    }

    /// Return true if a temporal box is before the box of a timestamptz span.
    ///
    /// Over each operand type `ops::Before` is implemented for.
    #[doc(alias = "before_tbox_tbox")]
    #[doc(alias = "before_tbox_tstzspan")]
    #[doc(alias = "before_tbox_tstzspanset")]
    pub fn before<O: ops::Before<TBox>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::before_of(self.inner(), other) }
    }

    /// Return true if a temporal box is contained in the box of a timestamptz span.
    ///
    /// Over each operand type `ops::Contained` is implemented for.
    #[doc(alias = "contained_tbox_tbox")]
    #[doc(alias = "contained_tbox_tstzspan")]
    #[doc(alias = "contained_tbox_tstzspanset")]
    pub fn contained<O: ops::Contained<TBox>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::contained_of(self.inner(), other) }
    }

    /// Return true if a temporal box contains the box of a timestamptz span.
    ///
    /// Over each operand type `ops::Contains` is implemented for.
    #[doc(alias = "contains_tbox_tbox")]
    #[doc(alias = "contains_tbox_tstzspan")]
    #[doc(alias = "contains_tbox_tstzspanset")]
    pub fn contains<O: ops::Contains<TBox>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::contains_of(self.inner(), other) }
    }

    /// Return true if a temporal box is not before the box of a timestamptz span.
    ///
    /// Over each operand type `ops::Overafter` is implemented for.
    #[doc(alias = "overafter_tbox_tbox")]
    #[doc(alias = "overafter_tbox_tstzspan")]
    #[doc(alias = "overafter_tbox_tstzspanset")]
    pub fn overafter<O: ops::Overafter<TBox>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overafter_of(self.inner(), other) }
    }

    /// Return true if a temporal box is not after the box of a timestamptz span.
    ///
    /// Over each operand type `ops::Overbefore` is implemented for.
    #[doc(alias = "overbefore_tbox_tbox")]
    #[doc(alias = "overbefore_tbox_tstzspan")]
    #[doc(alias = "overbefore_tbox_tstzspanset")]
    pub fn overbefore<O: ops::Overbefore<TBox>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overbefore_of(self.inner(), other) }
    }

    /// Return true if a temporal box and the box of a timestamptz span overlap.
    ///
    /// Over each operand type `ops::Overlaps` is implemented for.
    #[doc(alias = "overlaps_tbox_tbox")]
    #[doc(alias = "overlaps_tbox_tstzspan")]
    #[doc(alias = "overlaps_tbox_tstzspanset")]
    pub fn overlaps<O: ops::Overlaps<TBox>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overlaps_of(self.inner(), other) }
    }

    /// Return true if a temporal box and the box of a timestamptz span are equal in the common dimensions.
    ///
    /// Over each operand type `ops::Same` is implemented for.
    #[doc(alias = "same_tbox_tbox")]
    #[doc(alias = "same_tbox_tstzspan")]
    #[doc(alias = "same_tbox_tstzspanset")]
    pub fn same<O: ops::Same<TBox>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::same_of(self.inner(), other) }
    }
}

impl crate::call::FromPtr for TBox {
    type C = meos_sys::TBox;
    fn from_ptr(ptr: *mut meos_sys::TBox) -> Self {
        Self::from_inner(ptr)
    }
}

impl Clone for TBox {
    fn clone(&self) -> Self {
        Self::from_inner(unsafe { meos_call!(meos_sys::tbox_copy(self.inner())) })
    }
}

impl PartialEq for TBox {
    fn eq(&self, other: &Self) -> bool {
        unsafe { meos_call!(meos_sys::tbox_eq(self.inner(), other.inner())) }
    }
}

impl Eq for TBox {}

impl PartialOrd for TBox {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(Ord::cmp(self, other))
    }
}

impl Ord for TBox {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe { meos_call!(meos_sys::tbox_cmp(self.inner(), other.inner())) }.cmp(&0)
    }
}

impl Hash for TBox {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u32(unsafe { meos_call!(meos_sys::tbox_hash(self.inner())) });
    }
}

impl std::fmt::Display for TBox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        crate::utils::write_meos_text(f, |digits, size| unsafe {
            meos_sys::tbox_out(self.inner(), digits, size)
        })
    }
}

impl std::fmt::Debug for TBox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}
impl TBox {
    /// The values of a block of `count` TBoxs MEOS allocated, each copied out and the block released.
    pub(crate) fn from_block(block: *mut meos_sys::TBox, count: i32) -> Vec<Self> {
        let values = (0..usize::try_from(count).unwrap_or(0))
            .map(|i| Self::from_inner(unsafe { meos_call!(meos_sys::tbox_copy(block.add(i))) }))
            .collect();
        unsafe { meos_sys::meos_free(block.cast::<c_void>()) };
        values
    }
}

impl crate::call::FromBlock for TBox {
    type C = meos_sys::TBox;
    fn read_block(block: *mut meos_sys::TBox, count: i32) -> Vec<Self> {
        Self::from_block(block, count)
    }
}
