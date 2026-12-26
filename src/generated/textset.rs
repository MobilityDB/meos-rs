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

use super::{ops, JsonbSet};
use crate::ParseError;
use std::{ffi::c_void, hash::Hash, hash::Hasher, ptr};

/// A TextSet of MEOS: the `Set` it owns, released when dropped.
pub struct TextSet {
    inner: ptr::NonNull<meos_sys::Set>,
}

// SAFETY: one block MEOS allocated, with no reference to the thread that made it.
unsafe impl Send for TextSet {}

impl Drop for TextSet {
    fn drop(&mut self) {
        unsafe { meos_sys::meos_free(self.inner.as_ptr().cast::<c_void>()) }
    }
}

impl TextSet {
    /// The `Set` the value owns.
    pub fn inner(&self) -> *const meos_sys::Set {
        self.inner.as_ptr()
    }

    /// The value owning `inner`, a `Set` MEOS allocated.
    ///
    /// # Panics
    /// On a null pointer.
    pub fn from_inner(inner: *mut meos_sys::Set) -> Self {
        Self {
            inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        }
    }

    /// The value owning `inner`, or `None` where MEOS answers no Set.
    pub fn from_nullable(inner: *mut meos_sys::Set) -> Option<Self> {
        ptr::NonNull::new(inner).map(|inner| Self { inner })
    }

    methods! {

    /// Return the Well-Known Binary (WKB) representation of a set.
    #[doc(alias = "set_as_wkb")]
    fn as_binary(&self, variant: impl Into<u8>) -> Vec<u8> = set_as_wkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

    /// Return the ASCII hex-encoded Well-Known Binary (HexWKB) representation of a set.
    #[doc(alias = "set_as_hexwkb")]
    fn as_hexwkb(&self, variant: impl Into<u8>) -> String = set_as_hexwkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

    /// Return the Well-Known Text (WKT) representation of a set, the output of every set type, as #set_as_wkb writes its Well-Known Binary.
    #[doc(alias = "set_out")]
    fn as_text(&self) -> String = set_out(self.inner(), 15, &raw mut size_out) [sized size_out];

    /// Return the concatenation of a text set and a text.
    #[doc(alias = "textcat_textset_text")]
    fn concat(&self, txt: &str) -> TextSet = textcat_textset_text(self.inner(), txt);

    /// Return true if the first set is contained in the second one.
    #[doc(alias = "contained_set_set")]
    fn contained(&self, s2: &TextSet) -> bool = contained_set_set(self.inner(), s2.inner());

    /// Return a copy of the end value of a text set.
    #[doc(alias = "textset_end_value")]
    fn end_value(&self) -> String = textset_end_value(self.inner());

    /// Return a set from its Well-Known Binary (WKB) representation.
    #[doc(alias = "set_from_wkb")]
    fn from_binary(wkb: &[u8]) -> Result<TextSet, ParseError> = set_from_wkb(wkb, wkb.len()) [read];

    /// Return a set from its ASCII hex-encoded Well-Known Binary (WKB) representation.
    #[doc(alias = "set_from_hexwkb")]
    fn from_hexwkb(hexwkb: &str) -> Result<TextSet, ParseError> = set_from_hexwkb(hexwkb) [read hexwkb];

    /// Return a set from its Well-Known Text (WKT) representation.
    #[doc(alias = "textset_in")]
    fn from_text(str: &str) -> Result<TextSet, ParseError> = textset_in(str) [read str];

    /// Return the 64-bit hash of a set using a seed.
    #[doc(alias = "set_hash_extended")]
    fn hash_extended(&self, seed: impl Into<u64>) -> u64 = set_hash_extended(self.inner(), Into::<u64>::into(seed));

    /// Return a text set transformed to initcap.
    #[doc(alias = "textset_initcap")]
    fn initcap(&self) -> TextSet = textset_initcap(self.inner());

    /// Return a text set transformed to lowercase.
    #[doc(alias = "textset_lower")]
    fn lower(&self) -> TextSet = textset_lower(self.inner());

    /// Return a text set from an array of values.
    #[doc(alias = "textset_make")]
    fn make(values: &[&str]) -> TextSet = textset_make(values, values.len());

    /// Return the size in bytes of a set.
    #[doc(alias = "set_mem_size")]
    fn mem_size(&self) -> i32 = set_mem_size(self.inner());

    /// Return the number of values of a set.
    #[doc(alias = "set_num_values")]
    fn num_values(&self) -> i32 = set_num_values(self.inner());

    /// Return true if two sets overlap.
    #[doc(alias = "overlaps_set_set")]
    fn overlaps(&self, s2: &TextSet) -> bool = overlaps_set_set(self.inner(), s2.inner());

    /// Return a set with the precision of the values set to a number of decimal places.
    #[doc(alias = "set_round")]
    fn round(&self, maxdd: impl Into<i32>) -> TextSet = set_round(self.inner(), Into::<i32>::into(maxdd));

    /// Return the sort key of a set, the bytes whose unsigned byte order is the order of #set_cmp and whose byte equality is #set_eq.
    #[doc(alias = "set_sortkey")]
    fn sortkey(&self) -> Vec<u8> = set_sortkey(self.inner(), &raw mut size_out) [sized size_out];

    /// Return a copy of the start value of a text set.
    #[doc(alias = "textset_start_value")]
    fn start_value(&self) -> String = textset_start_value(self.inner());

    /// Convert a text set into a JSONB set.
    #[doc(alias = "textset_to_jsonbset")]
    fn to_jsonbset(&self) -> Option<JsonbSet> = textset_to_jsonbset(self.inner());

    /// Return a text set transformed to uppercase.
    #[doc(alias = "textset_upper")]
    fn upper(&self) -> TextSet = textset_upper(self.inner());

    /// Return in the last argument a copy of the n-th value of a text set.
    #[doc(alias = "textset_value_n")]
    fn value_n(&self, n: impl Into<i32>) -> Option<String> = textset_value_n(self.inner(), Into::<i32>::into(n), &raw mut result) [found result];

    /// Return the array of copies of the values of a text set.
    #[doc(alias = "textset_values")]
    fn values(&self) -> Vec<String> = textset_values(self.inner(), &raw mut count) [array count];
    }

    /// Return true if a set contains a text.
    ///
    /// Over each operand type `ops::Contains` is implemented for.
    #[doc(alias = "contains_set_text")]
    #[doc(alias = "contains_set_set")]
    pub fn contains<O: ops::Contains<TextSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::contains_of(self.inner(), other) }
    }

    /// Return the intersection of a set and a text.
    ///
    /// Over each operand type `ops::Intersection` is implemented for.
    #[doc(alias = "intersection_set_text")]
    #[doc(alias = "intersection_set_set")]
    pub fn intersection<O: ops::Intersection<TextSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::intersection_of(self.inner(), other) }
    }

    /// Return true if a set is to the left of a text.
    ///
    /// Over each operand type `ops::Left` is implemented for.
    #[doc(alias = "left_set_text")]
    #[doc(alias = "left_set_set")]
    pub fn left<O: ops::Left<TextSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::left_of(self.inner(), other) }
    }

    /// Return the difference of a set and a text.
    ///
    /// Over each operand type `ops::Minus` is implemented for.
    #[doc(alias = "minus_set_text")]
    #[doc(alias = "minus_set_set")]
    pub fn minus<O: ops::Minus<TextSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::minus_of(self.inner(), other) }
    }

    /// Return true if a set does not extend to the right of a text.
    ///
    /// Over each operand type `ops::Overleft` is implemented for.
    #[doc(alias = "overleft_set_text")]
    #[doc(alias = "overleft_set_set")]
    pub fn overleft<O: ops::Overleft<TextSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overleft_of(self.inner(), other) }
    }

    /// Return true if a set does not extend to the left of a text.
    ///
    /// Over each operand type `ops::Overright` is implemented for.
    #[doc(alias = "overright_set_text")]
    #[doc(alias = "overright_set_set")]
    pub fn overright<O: ops::Overright<TextSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overright_of(self.inner(), other) }
    }

    /// Return true if a set is to the right of a text.
    ///
    /// Over each operand type `ops::Right` is implemented for.
    #[doc(alias = "right_set_text")]
    #[doc(alias = "right_set_set")]
    pub fn right<O: ops::Right<TextSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::right_of(self.inner(), other) }
    }

    /// Return the union of a set and a text.
    ///
    /// Over each operand type `ops::Union` is implemented for.
    #[doc(alias = "union_set_text")]
    #[doc(alias = "union_set_set")]
    pub fn union<O: ops::Union<TextSet>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::union_of(self.inner(), other) }
    }
}

impl crate::call::FromPtr for TextSet {
    type C = meos_sys::Set;
    fn from_ptr(ptr: *mut meos_sys::Set) -> Self {
        Self::from_inner(ptr)
    }
}

impl Clone for TextSet {
    fn clone(&self) -> Self {
        Self::from_inner(unsafe { meos_call!(meos_sys::set_copy(self.inner())) })
    }
}

impl PartialEq for TextSet {
    fn eq(&self, other: &Self) -> bool {
        unsafe { meos_call!(meos_sys::set_eq(self.inner(), other.inner())) }
    }
}

impl Eq for TextSet {}

impl PartialOrd for TextSet {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(Ord::cmp(self, other))
    }
}

impl Ord for TextSet {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe { meos_call!(meos_sys::set_cmp(self.inner(), other.inner())) }.cmp(&0)
    }
}

impl Hash for TextSet {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u32(unsafe { meos_call!(meos_sys::set_hash(self.inner())) });
    }
}

impl std::fmt::Display for TextSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        crate::utils::write_meos_text(f, |digits, size| unsafe {
            meos_sys::set_out(self.inner(), digits, size)
        })
    }
}

impl std::fmt::Debug for TextSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}
