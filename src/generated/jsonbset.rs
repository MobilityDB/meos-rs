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

use super::{BigIntSet, FloatSet, IntSet, TextSet};
use crate::ParseError;
use std::{ffi::c_void, hash::Hash, hash::Hasher, ptr};

/// A JsonbSet of MEOS: the `Set` it owns, released when dropped.
pub struct JsonbSet {
    inner: ptr::NonNull<meos_sys::Set>,
}

// SAFETY: one block MEOS allocated, with no reference to the thread that made it.
unsafe impl Send for JsonbSet {}

impl Drop for JsonbSet {
    fn drop(&mut self) {
        unsafe { meos_sys::meos_free(self.inner.as_ptr().cast::<c_void>()) }
    }
}

impl JsonbSet {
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

    /// Extract an array element from a JSONB set.
    #[doc(alias = "jsonbset_array_element")]
    pub fn array_element(&self, idx: impl Into<i32>, null_handle: &str) -> Option<JsonbSet> {
        let null_handle = std::ffi::CString::new(null_handle).expect("a C string holds no NUL");
        JsonbSet::from_nullable(unsafe {
            meos_call!(meos_sys::jsonbset_array_element(
                self.inner(),
                idx.into(),
                meos_sys::nullhandletype_from_string(null_handle.as_ptr())
            ))
        })
    }

    /// Extract an array element from a JSONB set as a text set.
    #[doc(alias = "jsonbset_array_element_text")]
    pub fn array_element_text(&self, idx: impl Into<i32>, null_handle: &str) -> Option<TextSet> {
        let null_handle = std::ffi::CString::new(null_handle).expect("a C string holds no NUL");
        TextSet::from_nullable(unsafe {
            meos_call!(meos_sys::jsonbset_array_element_text(
                self.inner(),
                idx.into(),
                meos_sys::nullhandletype_from_string(null_handle.as_ptr())
            ))
        })
    }

    /// Basic functions for JSONB set.
    #[doc(alias = "jsonbset_array_length")]
    pub fn array_length(&self) -> Option<IntSet> {
        IntSet::from_nullable(unsafe { meos_call!(meos_sys::jsonbset_array_length(self.inner())) })
    }

    /// Return the Well-Known Binary (WKB) representation of a set.
    #[doc(alias = "set_as_wkb")]
    pub fn as_binary(&self, variant: impl Into<u8>) -> Vec<u8> {
        let mut size_out: usize = 0;
        let result = unsafe {
            meos_call!(meos_sys::set_as_wkb(
                self.inner(),
                variant.into(),
                &raw mut size_out
            ))
        };
        unsafe { crate::utils::take_meos_bytes(result, size_out) }
    }

    /// Return the ASCII hex-encoded Well-Known Binary (HexWKB) representation of a set.
    #[doc(alias = "set_as_hexwkb")]
    pub fn as_hexwkb(&self, variant: impl Into<u8>) -> String {
        let mut size_out: usize = 0;
        let result = unsafe {
            meos_call!(meos_sys::set_as_hexwkb(
                self.inner(),
                variant.into(),
                &raw mut size_out
            ))
        };
        unsafe { crate::utils::take_meos_string(result, size_out) }
            .expect("MEOS writes its text as UTF-8")
    }

    /// Return the Well-Known Text (WKT) representation of a set, the output of every set type, as #set_as_wkb writes its Well-Known Binary.
    #[doc(alias = "set_out")]
    pub fn as_text(&self) -> String {
        let mut size_out: usize = 0;
        let result = unsafe { meos_call!(meos_sys::set_out(self.inner(), 15, &raw mut size_out)) };
        unsafe { crate::utils::take_meos_string(result, size_out) }
            .expect("MEOS writes its text as UTF-8")
    }

    /// Return true if the first set is contained in the second one.
    #[doc(alias = "contained_set_set")]
    pub fn contained(&self, s2: &JsonbSet) -> bool {
        unsafe { meos_call!(meos_sys::contained_set_set(self.inner(), s2.inner())) }
    }

    /// Return true if the first set contains the second one.
    #[doc(alias = "contains_set_set")]
    pub fn contains(&self, s2: &JsonbSet) -> bool {
        unsafe { meos_call!(meos_sys::contains_set_set(self.inner(), s2.inner())) }
    }

    /// Delete a key or an array element from a JSONB set.
    #[doc(alias = "jsonbset_delete")]
    pub fn delete(&self, key: &str) -> Option<JsonbSet> {
        let key = crate::utils::to_ctext(key);
        JsonbSet::from_nullable(unsafe {
            meos_call!(meos_sys::jsonbset_delete(self.inner(), key.as_ptr()))
        })
    }

    /// Delete an array of keys from a JSONB set.
    #[doc(alias = "jsonbset_delete_array")]
    pub fn delete_array(&self, keys: &[&str]) -> Option<JsonbSet> {
        let keys: Vec<_> = keys.iter().map(|v| crate::utils::to_ctext(v)).collect();
        let mut keys_ptrs: Vec<_> = keys.iter().map(crate::utils::Owned::as_ptr).collect();
        JsonbSet::from_nullable(unsafe {
            meos_call!(meos_sys::jsonbset_delete_array(
                self.inner(),
                keys_ptrs.as_mut_ptr(),
                i32::try_from(keys.len()).expect("MEOS reads at most i32::MAX values")
            ))
        })
    }

    /// Delete a key specified by an index from a JSONB set.
    #[doc(alias = "jsonbset_delete_index")]
    pub fn delete_index(&self, idx: impl Into<i32>) -> Option<JsonbSet> {
        JsonbSet::from_nullable(unsafe {
            meos_call!(meos_sys::jsonbset_delete_index(self.inner(), idx.into()))
        })
    }

    /// Delete an item specified by a path from a JSONB set.
    #[doc(alias = "jsonbset_delete_path")]
    pub fn delete_path(&self, path_elems: &[&str]) -> Option<JsonbSet> {
        let path_elems: Vec<_> = path_elems
            .iter()
            .map(|v| crate::utils::to_ctext(v))
            .collect();
        let mut path_elems_ptrs: Vec<_> =
            path_elems.iter().map(crate::utils::Owned::as_ptr).collect();
        JsonbSet::from_nullable(unsafe {
            meos_call!(meos_sys::jsonbset_delete_path(
                self.inner(),
                path_elems_ptrs.as_mut_ptr(),
                i32::try_from(path_elems.len()).expect("MEOS reads at most i32::MAX values")
            ))
        })
    }

    /// Return for every value of a JSONB set whether it contains a key.
    #[doc(alias = "jsonbset_exists")]
    pub fn exists(&self, key: &str) -> Vec<bool> {
        let key = crate::utils::to_ctext(key);
        let mut count: i32 = 0;
        let result = unsafe {
            meos_call!(meos_sys::jsonbset_exists(
                self.inner(),
                key.as_ptr(),
                &raw mut count
            ))
        };
        unsafe { crate::utils::take_meos_array(result, count) }
    }

    /// Return for every value of a JSONB set whether it contains the keys of an array.
    #[doc(alias = "jsonbset_exists_array")]
    pub fn exists_array(&self, keys: &[&str]) -> Vec<bool> {
        let keys: Vec<_> = keys.iter().map(|v| crate::utils::to_ctext(v)).collect();
        let mut keys_ptrs: Vec<_> = keys.iter().map(crate::utils::Owned::as_ptr).collect();
        let mut count: i32 = 0;
        let result = unsafe {
            meos_call!(meos_sys::jsonbset_exists_array(
                self.inner(),
                keys_ptrs.as_mut_ptr(),
                i32::try_from(keys.len()).expect("MEOS reads at most i32::MAX values"),
                true,
                &raw mut count
            ))
        };
        unsafe { crate::utils::take_meos_array(result, count) }
    }

    /// Extract a JSONB set specified by a path.
    #[doc(alias = "jsonbset_extract_path")]
    pub fn extract_path(&self, path_elems: &[&str], null_handle: &str) -> Option<JsonbSet> {
        let path_elems: Vec<_> = path_elems
            .iter()
            .map(|v| crate::utils::to_ctext(v))
            .collect();
        let mut path_elems_ptrs: Vec<_> =
            path_elems.iter().map(crate::utils::Owned::as_ptr).collect();
        let null_handle = std::ffi::CString::new(null_handle).expect("a C string holds no NUL");
        JsonbSet::from_nullable(unsafe {
            meos_call!(meos_sys::jsonbset_extract_path(
                self.inner(),
                path_elems_ptrs.as_mut_ptr(),
                i32::try_from(path_elems.len()).expect("MEOS reads at most i32::MAX values"),
                meos_sys::nullhandletype_from_string(null_handle.as_ptr())
            ))
        })
    }

    /// Extract a JSONB set specified by a path as a text set.
    #[doc(alias = "jsonbset_extract_path_text")]
    pub fn extract_path_text(&self, path_elems: &[&str], null_handle: &str) -> Option<TextSet> {
        let path_elems: Vec<_> = path_elems
            .iter()
            .map(|v| crate::utils::to_ctext(v))
            .collect();
        let mut path_elems_ptrs: Vec<_> =
            path_elems.iter().map(crate::utils::Owned::as_ptr).collect();
        let null_handle = std::ffi::CString::new(null_handle).expect("a C string holds no NUL");
        TextSet::from_nullable(unsafe {
            meos_call!(meos_sys::jsonbset_extract_path_text(
                self.inner(),
                path_elems_ptrs.as_mut_ptr(),
                i32::try_from(path_elems.len()).expect("MEOS reads at most i32::MAX values"),
                meos_sys::nullhandletype_from_string(null_handle.as_ptr())
            ))
        })
    }

    /// Return a set from its Well-Known Binary (WKB) representation.
    #[doc(alias = "set_from_wkb")]
    pub fn from_binary(wkb: &[u8]) -> Result<JsonbSet, ParseError> {
        crate::read_with(|| unsafe { meos_sys::set_from_wkb(wkb.as_ptr(), wkb.len()) })
            .map(JsonbSet::from_inner)
    }

    /// Return a set from its ASCII hex-encoded Well-Known Binary (WKB) representation.
    #[doc(alias = "set_from_hexwkb")]
    pub fn from_hexwkb(hexwkb: &str) -> Result<JsonbSet, ParseError> {
        crate::read_text(hexwkb, |text| unsafe { meos_sys::set_from_hexwkb(text) })
            .map(JsonbSet::from_inner)
    }

    /// Sets of JSONB type.
    #[doc(alias = "jsonbset_in")]
    pub fn from_text(str: &str) -> Result<JsonbSet, ParseError> {
        crate::read_text(str, |text| unsafe { meos_sys::jsonbset_in(text) })
            .map(JsonbSet::from_inner)
    }

    /// Return the 64-bit hash of a set using a seed.
    #[doc(alias = "set_hash_extended")]
    pub fn hash_extended(&self, seed: impl Into<u64>) -> u64 {
        unsafe { meos_call!(meos_sys::set_hash_extended(self.inner(), seed.into())) }
    }

    /// Return the intersection of two sets.
    #[doc(alias = "intersection_set_set")]
    pub fn intersection(&self, s2: &JsonbSet) -> Option<JsonbSet> {
        JsonbSet::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_set_set(self.inner(), s2.inner()))
        })
    }

    /// Return the size in bytes of a set.
    #[doc(alias = "set_mem_size")]
    pub fn mem_size(&self) -> i32 {
        unsafe { meos_call!(meos_sys::set_mem_size(self.inner())) }
    }

    /// Return the difference of two sets.
    #[doc(alias = "minus_set_set")]
    pub fn minus(&self, s2: &JsonbSet) -> Option<JsonbSet> {
        JsonbSet::from_nullable(unsafe {
            meos_call!(meos_sys::minus_set_set(self.inner(), s2.inner()))
        })
    }

    /// Return the number of values of a set.
    #[doc(alias = "set_num_values")]
    pub fn num_values(&self) -> i32 {
        unsafe { meos_call!(meos_sys::set_num_values(self.inner())) }
    }

    /// Extract a JSONB object field with the given key from a JSONB set.
    #[doc(alias = "jsonbset_object_field")]
    pub fn object_field(&self, key: &str, null_handle: &str) -> Option<JsonbSet> {
        let key = crate::utils::to_ctext(key);
        let null_handle = std::ffi::CString::new(null_handle).expect("a C string holds no NUL");
        JsonbSet::from_nullable(unsafe {
            meos_call!(meos_sys::jsonbset_object_field(
                self.inner(),
                key.as_ptr(),
                meos_sys::nullhandletype_from_string(null_handle.as_ptr())
            ))
        })
    }

    /// Extract a JSONB object field with the given key from a JSONB set as a text set.
    #[doc(alias = "jsonbset_object_field_text")]
    pub fn object_field_text(&self, key: &str, null_handle: &str) -> Option<TextSet> {
        let key = crate::utils::to_ctext(key);
        let null_handle = std::ffi::CString::new(null_handle).expect("a C string holds no NUL");
        TextSet::from_nullable(unsafe {
            meos_call!(meos_sys::jsonbset_object_field_text(
                self.inner(),
                key.as_ptr(),
                meos_sys::nullhandletype_from_string(null_handle.as_ptr())
            ))
        })
    }

    /// Return true if two sets overlap.
    #[doc(alias = "overlaps_set_set")]
    pub fn overlaps(&self, s2: &JsonbSet) -> bool {
        unsafe { meos_call!(meos_sys::overlaps_set_set(self.inner(), s2.inner())) }
    }

    /// Convert a JSONB set to pretty-printed, indented text.
    #[doc(alias = "jsonbset_pretty")]
    pub fn pretty(&self) -> TextSet {
        TextSet::from_inner(unsafe { meos_call!(meos_sys::jsonbset_pretty(self.inner())) })
    }

    /// Return a set with the precision of the values set to a number of decimal places.
    #[doc(alias = "set_round")]
    pub fn round(&self, maxdd: impl Into<i32>) -> JsonbSet {
        JsonbSet::from_inner(unsafe { meos_call!(meos_sys::set_round(self.inner(), maxdd.into())) })
    }

    /// Return the sort key of a set, the bytes whose unsigned byte order is the order of #set_cmp and whose byte equality is #set_eq.
    #[doc(alias = "set_sortkey")]
    pub fn sortkey(&self) -> Vec<u8> {
        let mut size_out: usize = 0;
        let result = unsafe { meos_call!(meos_sys::set_sortkey(self.inner(), &raw mut size_out)) };
        unsafe { crate::utils::take_meos_bytes(result, size_out) }
    }

    /// Return a JSONB set without nulls.
    #[doc(alias = "jsonbset_strip_nulls")]
    pub fn strip_nulls(&self, strip_in_arrays: impl Into<bool>) -> JsonbSet {
        JsonbSet::from_inner(unsafe {
            meos_call!(meos_sys::jsonbset_strip_nulls(
                self.inner(),
                strip_in_arrays.into()
            ))
        })
    }

    /// Convert a JSONB set to a temporal big integer by extracting one key.
    #[doc(alias = "jsonbset_to_bigintset")]
    pub fn to_bigintset(&self, key: &str, null_handle: &str) -> Option<BigIntSet> {
        let key = std::ffi::CString::new(key).expect("a C string holds no NUL");
        let null_handle = std::ffi::CString::new(null_handle).expect("a C string holds no NUL");
        BigIntSet::from_nullable(unsafe {
            meos_call!(meos_sys::jsonbset_to_bigintset(
                self.inner(),
                key.as_ptr(),
                meos_sys::nullhandletype_from_string(null_handle.as_ptr())
            ))
        })
    }

    /// Convert a JSONB set to a float set by extracting one key.
    #[doc(alias = "jsonbset_to_floatset")]
    pub fn to_floatset(&self, key: &str, null_handle: &str) -> Option<FloatSet> {
        let key = std::ffi::CString::new(key).expect("a C string holds no NUL");
        let null_handle = std::ffi::CString::new(null_handle).expect("a C string holds no NUL");
        FloatSet::from_nullable(unsafe {
            meos_call!(meos_sys::jsonbset_to_floatset(
                self.inner(),
                key.as_ptr(),
                meos_sys::nullhandletype_from_string(null_handle.as_ptr())
            ))
        })
    }

    /// Convert a JSONB set to a temporal integer by extracting one key.
    #[doc(alias = "jsonbset_to_intset")]
    pub fn to_intset(&self, key: &str, null_handle: &str) -> Option<IntSet> {
        let key = std::ffi::CString::new(key).expect("a C string holds no NUL");
        let null_handle = std::ffi::CString::new(null_handle).expect("a C string holds no NUL");
        IntSet::from_nullable(unsafe {
            meos_call!(meos_sys::jsonbset_to_intset(
                self.inner(),
                key.as_ptr(),
                meos_sys::nullhandletype_from_string(null_handle.as_ptr())
            ))
        })
    }

    /// Convert a JSONB set into a text set.
    #[doc(alias = "jsonbset_to_textset")]
    pub fn to_textset(&self) -> TextSet {
        TextSet::from_inner(unsafe { meos_call!(meos_sys::jsonbset_to_textset(self.inner())) })
    }

    /// Convert a JSONB set to a text set by extracting one key.
    #[doc(alias = "jsonbset_to_textset_key")]
    pub fn to_textset_key(&self, key: &str, null_handle: &str) -> Option<TextSet> {
        let key = std::ffi::CString::new(key).expect("a C string holds no NUL");
        let null_handle = std::ffi::CString::new(null_handle).expect("a C string holds no NUL");
        TextSet::from_nullable(unsafe {
            meos_call!(meos_sys::jsonbset_to_textset_key(
                self.inner(),
                key.as_ptr(),
                meos_sys::nullhandletype_from_string(null_handle.as_ptr())
            ))
        })
    }

    /// Return the union of two sets.
    #[doc(alias = "union_set_set")]
    pub fn union(&self, s2: &JsonbSet) -> Option<JsonbSet> {
        JsonbSet::from_nullable(unsafe {
            meos_call!(meos_sys::union_set_set(self.inner(), s2.inner()))
        })
    }
}

impl Clone for JsonbSet {
    fn clone(&self) -> Self {
        Self::from_inner(unsafe { meos_call!(meos_sys::set_copy(self.inner())) })
    }
}

impl PartialEq for JsonbSet {
    fn eq(&self, other: &Self) -> bool {
        unsafe { meos_call!(meos_sys::set_eq(self.inner(), other.inner())) }
    }
}

impl Eq for JsonbSet {}

impl PartialOrd for JsonbSet {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(Ord::cmp(self, other))
    }
}

impl Ord for JsonbSet {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe { meos_call!(meos_sys::set_cmp(self.inner(), other.inner())) }.cmp(&0)
    }
}

impl Hash for JsonbSet {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u32(unsafe { meos_call!(meos_sys::set_hash(self.inner())) });
    }
}

impl std::fmt::Display for JsonbSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        crate::utils::write_meos_text(f, |digits, size| unsafe {
            meos_sys::set_out(self.inner(), digits, size)
        })
    }
}

impl std::fmt::Debug for JsonbSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}
