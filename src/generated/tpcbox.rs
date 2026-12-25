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

use super::STBox;
use crate::ParseError;
use chrono::{DateTime, Utc};
use std::{ffi::c_void, ptr};

/// A TPCBox of MEOS: the `TPCBox` it owns, released when dropped.
pub struct TPCBox {
    inner: ptr::NonNull<meos_sys::TPCBox>,
}

// SAFETY: one block MEOS allocated, with no reference to the thread that made it.
unsafe impl Send for TPCBox {}

impl Drop for TPCBox {
    fn drop(&mut self) {
        unsafe { meos_sys::meos_free(self.inner.as_ptr().cast::<c_void>()) }
    }
}

impl TPCBox {
    /// The `TPCBox` the value owns.
    pub fn inner(&self) -> *const meos_sys::TPCBox {
        self.inner.as_ptr()
    }

    /// The value owning `inner`, a `TPCBox` MEOS allocated.
    ///
    /// # Panics
    /// On a null pointer.
    pub fn from_inner(inner: *mut meos_sys::TPCBox) -> Self {
        Self {
            inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        }
    }

    /// The value owning `inner`, or `None` where MEOS answers no TPCBox.
    pub fn from_nullable(inner: *mut meos_sys::TPCBox) -> Option<Self> {
        ptr::NonNull::new(inner).map(|inner| Self { inner })
    }

    /// Return @p true if box1 is strictly above box2 (Y-axis).
    #[doc(alias = "above_tpcbox_tpcbox")]
    pub fn above(&self, box2: &TPCBox) -> bool {
        unsafe { meos_call!(meos_sys::above_tpcbox_tpcbox(self.inner(), box2.inner())) }
    }

    /// Return @p true if two TPCBox values touch but do not overlap.
    #[doc(alias = "adjacent_tpcbox_tpcbox")]
    pub fn adjacent(&self, box2: &TPCBox) -> bool {
        unsafe { meos_call!(meos_sys::adjacent_tpcbox_tpcbox(self.inner(), box2.inner())) }
    }

    /// Return @p true if box1 is strictly after box2 in time.
    #[doc(alias = "after_tpcbox_tpcbox")]
    pub fn after(&self, box2: &TPCBox) -> bool {
        unsafe { meos_call!(meos_sys::after_tpcbox_tpcbox(self.inner(), box2.inner())) }
    }

    /// Return the Well-Known Binary (WKB) representation of a TPCBox.
    #[doc(alias = "tpcbox_as_wkb")]
    pub fn as_binary(&self, variant: impl Into<u8>) -> Vec<u8> {
        let mut size_out: usize = 0;
        let result = unsafe {
            meos_call!(meos_sys::tpcbox_as_wkb(
                self.inner(),
                variant.into(),
                &raw mut size_out
            ))
        };
        unsafe { crate::utils::take_meos_bytes(result, size_out) }
    }

    /// Return the Extended Well-Known Binary (EWKB) representation of a point cloud box.
    #[doc(alias = "tpcbox_as_ewkb")]
    pub fn as_ewkb(&self, variant: impl Into<u8>) -> Vec<u8> {
        let mut size_out: usize = 0;
        let result = unsafe {
            meos_call!(meos_sys::tpcbox_as_ewkb(
                self.inner(),
                variant.into(),
                &raw mut size_out
            ))
        };
        unsafe { crate::utils::take_meos_bytes(result, size_out) }
    }

    /// Return the Extended Well-Known Text (EWKT) representation of a TPCBox, its text prefixed with its SRID.
    #[doc(alias = "tpcbox_out")]
    pub fn as_ewkt(&self, maxdd: impl Into<i32>) -> String {
        let mut size_out: usize = 0;
        let result = unsafe {
            meos_call!(meos_sys::tpcbox_out(
                self.inner(),
                maxdd.into(),
                &raw mut size_out
            ))
        };
        unsafe { crate::utils::take_meos_string(result, size_out) }
            .expect("MEOS writes its text as UTF-8")
    }

    /// Return the ASCII hex-encoded Extended Well-Known Binary (HexEWKB) representation of a point cloud box.
    #[doc(alias = "tpcbox_as_hexewkb")]
    pub fn as_hexewkb(&self, variant: impl Into<u8>) -> String {
        let mut size_out: usize = 0;
        let result = unsafe {
            meos_call!(meos_sys::tpcbox_as_hexewkb(
                self.inner(),
                variant.into(),
                &raw mut size_out
            ))
        };
        unsafe { crate::utils::take_meos_string(result, size_out) }
            .expect("MEOS writes its text as UTF-8")
    }

    /// Return the ASCII hex-encoded Well-Known Binary (HexWKB) representation of a TPCBox.
    #[doc(alias = "tpcbox_as_hexwkb")]
    pub fn as_hexwkb(&self, variant: impl Into<u8>) -> String {
        let mut size_out: usize = 0;
        let result = unsafe {
            meos_call!(meos_sys::tpcbox_as_hexwkb(
                self.inner(),
                variant.into(),
                &raw mut size_out
            ))
        };
        unsafe { crate::utils::take_meos_string(result, size_out) }
            .expect("MEOS writes its text as UTF-8")
    }

    /// Return the Well-Known Text (WKT) representation of a TPCBox, its text without its SRID, as #stbox_as_text writes a spatiotemporal box.
    #[doc(alias = "tpcbox_as_text")]
    pub fn as_text(&self, maxdd: impl Into<i32>) -> String {
        let mut size_out: usize = 0;
        let result = unsafe {
            meos_call!(meos_sys::tpcbox_as_text(
                self.inner(),
                maxdd.into(),
                &raw mut size_out
            ))
        };
        unsafe { crate::utils::take_meos_string(result, size_out) }
            .expect("MEOS writes its text as UTF-8")
    }

    /// Return @p true if box1 is strictly behind box2 (Z-axis).
    #[doc(alias = "back_tpcbox_tpcbox")]
    pub fn back(&self, box2: &TPCBox) -> bool {
        unsafe { meos_call!(meos_sys::back_tpcbox_tpcbox(self.inner(), box2.inner())) }
    }

    /// Return @p true if box1 is strictly before box2 in time.
    #[doc(alias = "before_tpcbox_tpcbox")]
    pub fn before(&self, box2: &TPCBox) -> bool {
        unsafe { meos_call!(meos_sys::before_tpcbox_tpcbox(self.inner(), box2.inner())) }
    }

    /// Return @p true if box1 is strictly below box2 (Y-axis).
    #[doc(alias = "below_tpcbox_tpcbox")]
    pub fn below(&self, box2: &TPCBox) -> bool {
        unsafe { meos_call!(meos_sys::below_tpcbox_tpcbox(self.inner(), box2.inner())) }
    }

    /// Return @p true if the first TPCBox is contained in the second.
    #[doc(alias = "contained_tpcbox_tpcbox")]
    pub fn contained(&self, box2: &TPCBox) -> bool {
        unsafe {
            meos_call!(meos_sys::contained_tpcbox_tpcbox(
                self.inner(),
                box2.inner()
            ))
        }
    }

    /// Return @p true if the first TPCBox contains the second.
    #[doc(alias = "contains_tpcbox_tpcbox")]
    pub fn contains(&self, box2: &TPCBox) -> bool {
        unsafe { meos_call!(meos_sys::contains_tpcbox_tpcbox(self.inner(), box2.inner())) }
    }

    /// Return a TPCBox from its Well-Known Binary (WKB) representation.
    #[doc(alias = "tpcbox_from_wkb")]
    pub fn from_binary(wkb: &[u8]) -> Result<TPCBox, ParseError> {
        crate::read_with(|| unsafe { meos_sys::tpcbox_from_wkb(wkb.as_ptr(), wkb.len()) })
            .map(TPCBox::from_inner)
    }

    /// Return a TPCBox from its ASCII hex-encoded Well-Known Binary (HexWKB) representation.
    #[doc(alias = "tpcbox_from_hexwkb")]
    pub fn from_hexwkb(hexwkb: &str) -> Result<TPCBox, ParseError> {
        crate::read_text(hexwkb, |text| unsafe { meos_sys::tpcbox_from_hexwkb(text) })
            .map(TPCBox::from_inner)
    }

    /// Return a TPCBox from its Well-Known Text (WKT) representation.
    #[doc(alias = "tpcbox_in")]
    pub fn from_text(str: &str) -> Result<TPCBox, ParseError> {
        crate::read_text(str, |text| unsafe { meos_sys::tpcbox_in(text) }).map(TPCBox::from_inner)
    }

    /// Return @p true if box1 is strictly in front of box2 (Z-axis).
    #[doc(alias = "front_tpcbox_tpcbox")]
    pub fn front(&self, box2: &TPCBox) -> bool {
        unsafe { meos_call!(meos_sys::front_tpcbox_tpcbox(self.inner(), box2.inner())) }
    }

    /// Return @p true if a TPCBox is in a geographic SRID.
    #[doc(alias = "tpcbox_geodetic")]
    pub fn geodetic(&self) -> bool {
        unsafe { meos_call!(meos_sys::tpcbox_geodetic(self.inner())) }
    }

    /// Return @p true if a TPCBox has its T (time) dimension set.
    #[doc(alias = "tpcbox_hast")]
    pub fn has_t(&self) -> bool {
        unsafe { meos_call!(meos_sys::tpcbox_hast(self.inner())) }
    }

    /// Return @p true if a TPCBox has its X dimension set.
    #[doc(alias = "tpcbox_hasx")]
    pub fn has_x(&self) -> bool {
        unsafe { meos_call!(meos_sys::tpcbox_hasx(self.inner())) }
    }

    /// Return @p true if a TPCBox has its Z dimension set.
    #[doc(alias = "tpcbox_hasz")]
    pub fn has_z(&self) -> bool {
        unsafe { meos_call!(meos_sys::tpcbox_hasz(self.inner())) }
    }

    /// Return the intersection of two TPCBoxes, or NULL if disjoint.
    #[doc(alias = "intersection_tpcbox_tpcbox")]
    pub fn intersection(&self, box2: &TPCBox) -> Option<TPCBox> {
        TPCBox::from_nullable(unsafe {
            meos_call!(meos_sys::intersection_tpcbox_tpcbox(
                self.inner(),
                box2.inner()
            ))
        })
    }

    /// Return @p true if box1 is strictly left of box2 (X-axis).
    #[doc(alias = "left_tpcbox_tpcbox")]
    pub fn left(&self, box2: &TPCBox) -> bool {
        unsafe { meos_call!(meos_sys::left_tpcbox_tpcbox(self.inner(), box2.inner())) }
    }

    /// Return the nearest-approach distance between two TPCBox values.
    #[doc(alias = "nad_tpcbox_tpcbox")]
    pub fn nad(&self, box2: &TPCBox) -> Option<f64> {
        Some(unsafe { meos_call!(meos_sys::nad_tpcbox_tpcbox(self.inner(), box2.inner())) })
            .filter(|r| !meos_sys::no_answer::nad_tpcbox_tpcbox(*r))
    }

    /// Return @p true if box1 does not extend below box2.
    #[doc(alias = "overabove_tpcbox_tpcbox")]
    pub fn overabove(&self, box2: &TPCBox) -> bool {
        unsafe {
            meos_call!(meos_sys::overabove_tpcbox_tpcbox(
                self.inner(),
                box2.inner()
            ))
        }
    }

    /// Return @p true if box1 does not extend before box2 in time.
    #[doc(alias = "overafter_tpcbox_tpcbox")]
    pub fn overafter(&self, box2: &TPCBox) -> bool {
        unsafe {
            meos_call!(meos_sys::overafter_tpcbox_tpcbox(
                self.inner(),
                box2.inner()
            ))
        }
    }

    /// Return @p true if box1 does not extend in front of box2.
    #[doc(alias = "overback_tpcbox_tpcbox")]
    pub fn overback(&self, box2: &TPCBox) -> bool {
        unsafe { meos_call!(meos_sys::overback_tpcbox_tpcbox(self.inner(), box2.inner())) }
    }

    /// Return @p true if box1 does not extend after box2 in time.
    #[doc(alias = "overbefore_tpcbox_tpcbox")]
    pub fn overbefore(&self, box2: &TPCBox) -> bool {
        unsafe {
            meos_call!(meos_sys::overbefore_tpcbox_tpcbox(
                self.inner(),
                box2.inner()
            ))
        }
    }

    /// Return @p true if box1 does not extend above box2.
    #[doc(alias = "overbelow_tpcbox_tpcbox")]
    pub fn overbelow(&self, box2: &TPCBox) -> bool {
        unsafe {
            meos_call!(meos_sys::overbelow_tpcbox_tpcbox(
                self.inner(),
                box2.inner()
            ))
        }
    }

    /// Return @p true if box1 does not extend behind box2.
    #[doc(alias = "overfront_tpcbox_tpcbox")]
    pub fn overfront(&self, box2: &TPCBox) -> bool {
        unsafe {
            meos_call!(meos_sys::overfront_tpcbox_tpcbox(
                self.inner(),
                box2.inner()
            ))
        }
    }

    /// Return @p true if two TPCBox values overlap.
    #[doc(alias = "overlaps_tpcbox_tpcbox")]
    pub fn overlaps(&self, box2: &TPCBox) -> bool {
        unsafe { meos_call!(meos_sys::overlaps_tpcbox_tpcbox(self.inner(), box2.inner())) }
    }

    /// Return @p true if box1 does not extend to the right of box2.
    #[doc(alias = "overleft_tpcbox_tpcbox")]
    pub fn overleft(&self, box2: &TPCBox) -> bool {
        unsafe { meos_call!(meos_sys::overleft_tpcbox_tpcbox(self.inner(), box2.inner())) }
    }

    /// Return @p true if box1 does not extend to the left of box2.
    #[doc(alias = "overright_tpcbox_tpcbox")]
    pub fn overright(&self, box2: &TPCBox) -> bool {
        unsafe {
            meos_call!(meos_sys::overright_tpcbox_tpcbox(
                self.inner(),
                box2.inner()
            ))
        }
    }

    /// Return the pgPointCloud schema id (pcid) of a TPCBox.
    #[doc(alias = "tpcbox_pcid")]
    pub fn pcid(&self) -> u32 {
        unsafe { meos_call!(meos_sys::tpcbox_pcid(self.inner())) }
    }

    /// Return @p true if box1 is strictly right of box2 (X-axis).
    #[doc(alias = "right_tpcbox_tpcbox")]
    pub fn right(&self, box2: &TPCBox) -> bool {
        unsafe { meos_call!(meos_sys::right_tpcbox_tpcbox(self.inner(), box2.inner())) }
    }

    /// Return a tpcbox with coordinate bounds rounded to a given number of decimal digits.
    #[doc(alias = "tpcbox_round")]
    pub fn round(&self, maxdd: impl Into<i32>) -> Option<TPCBox> {
        TPCBox::from_nullable(unsafe {
            meos_call!(meos_sys::tpcbox_round(self.inner(), maxdd.into()))
        })
    }

    /// Return @p true if two TPCBox values are equal in the common dimensions.
    #[doc(alias = "same_tpcbox_tpcbox")]
    pub fn same(&self, box2: &TPCBox) -> bool {
        unsafe { meos_call!(meos_sys::same_tpcbox_tpcbox(self.inner(), box2.inner())) }
    }

    /// Return the sort key of a point cloud box.
    #[doc(alias = "tpcbox_sortkey")]
    pub fn sortkey(&self) -> Vec<u8> {
        let mut size_out: usize = 0;
        let result =
            unsafe { meos_call!(meos_sys::tpcbox_sortkey(self.inner(), &raw mut size_out)) };
        unsafe { crate::utils::take_meos_bytes(result, size_out) }
    }

    /// Return the SRID of a TPCBox.
    #[doc(alias = "tpcbox_srid")]
    pub fn srid(&self) -> i32 {
        unsafe { meos_call!(meos_sys::tpcbox_srid(self.inner())) }
    }

    /// Return in the last argument the maximum T value of a TPCBox.
    #[doc(alias = "tpcbox_tmax")]
    pub fn t_max(&self) -> Option<DateTime<Utc>> {
        let mut result: meos_sys::TimestampTz = 0;
        unsafe { meos_call!(meos_sys::tpcbox_tmax(self.inner(), &raw mut result)) }
            .then(|| crate::utils::from_meos_timestamp(result))
    }

    /// Return in the last argument whether the maximum T value of a TPCBox is inclusive.
    #[doc(alias = "tpcbox_tmax_inc")]
    pub fn t_max_inc(&self) -> Option<bool> {
        let mut result: bool = Default::default();
        unsafe { meos_call!(meos_sys::tpcbox_tmax_inc(self.inner(), &raw mut result)) }
            .then_some(result)
    }

    /// Return in the last argument the minimum T value of a TPCBox.
    #[doc(alias = "tpcbox_tmin")]
    pub fn t_min(&self) -> Option<DateTime<Utc>> {
        let mut result: meos_sys::TimestampTz = 0;
        unsafe { meos_call!(meos_sys::tpcbox_tmin(self.inner(), &raw mut result)) }
            .then(|| crate::utils::from_meos_timestamp(result))
    }

    /// Return in the last argument whether the minimum T value of a TPCBox is inclusive.
    #[doc(alias = "tpcbox_tmin_inc")]
    pub fn t_min_inc(&self) -> Option<bool> {
        let mut result: bool = Default::default();
        unsafe { meos_call!(meos_sys::tpcbox_tmin_inc(self.inner(), &raw mut result)) }
            .then_some(result)
    }

    /// Project a TPCBox to a STBox by dropping the pcid.
    #[doc(alias = "tpcbox_to_stbox")]
    pub fn to_stbox(&self) -> STBox {
        STBox::from_inner(unsafe { meos_call!(meos_sys::tpcbox_to_stbox(self.inner())) })
    }

    /// Return a TPCBox transformed into the schema of another pcid, which states the target SRID.
    #[doc(alias = "tpcbox_transform")]
    pub fn transform(&self, pcid: impl Into<u32>) -> Option<TPCBox> {
        TPCBox::from_nullable(unsafe {
            meos_call!(meos_sys::tpcbox_transform(self.inner(), pcid.into()))
        })
    }

    /// Return the union of two TPCBoxes.
    #[doc(alias = "union_tpcbox_tpcbox")]
    pub fn union(&self, box2: &TPCBox, strict: bool) -> Option<TPCBox> {
        TPCBox::from_nullable(unsafe {
            meos_call!(meos_sys::union_tpcbox_tpcbox(
                self.inner(),
                box2.inner(),
                strict
            ))
        })
    }
}

impl Clone for TPCBox {
    fn clone(&self) -> Self {
        Self::from_inner(unsafe { meos_call!(meos_sys::tpcbox_copy(self.inner())) })
    }
}

impl PartialEq for TPCBox {
    fn eq(&self, other: &Self) -> bool {
        unsafe { meos_call!(meos_sys::tpcbox_eq(self.inner(), other.inner())) }
    }
}

impl Eq for TPCBox {}

impl PartialOrd for TPCBox {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(Ord::cmp(self, other))
    }
}

impl Ord for TPCBox {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe { meos_call!(meos_sys::tpcbox_cmp(self.inner(), other.inner())) }.cmp(&0)
    }
}

impl std::fmt::Display for TPCBox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        crate::utils::write_meos_text(f, |digits, size| unsafe {
            meos_sys::tpcbox_out(self.inner(), digits, size)
        })
    }
}

impl std::fmt::Debug for TPCBox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}
