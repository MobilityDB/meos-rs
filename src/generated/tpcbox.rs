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

    methods! {

    /// Return @p true if box1 is strictly above box2 (Y-axis).
    #[doc(alias = "above_tpcbox_tpcbox")]
    fn above(&self, box2: &TPCBox) -> bool = above_tpcbox_tpcbox(self.inner(), box2.inner());

    /// Return @p true if two TPCBox values touch but do not overlap.
    #[doc(alias = "adjacent_tpcbox_tpcbox")]
    fn adjacent(&self, box2: &TPCBox) -> bool = adjacent_tpcbox_tpcbox(self.inner(), box2.inner());

    /// Return @p true if box1 is strictly after box2 in time.
    #[doc(alias = "after_tpcbox_tpcbox")]
    fn after(&self, box2: &TPCBox) -> bool = after_tpcbox_tpcbox(self.inner(), box2.inner());

    /// Return the Well-Known Binary (WKB) representation of a TPCBox.
    #[doc(alias = "tpcbox_as_wkb")]
    fn as_binary(&self, variant: impl Into<u8>) -> Vec<u8> = tpcbox_as_wkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

    /// Return the Extended Well-Known Binary (EWKB) representation of a point cloud box.
    #[doc(alias = "tpcbox_as_ewkb")]
    fn as_ewkb(&self, variant: impl Into<u8>) -> Vec<u8> = tpcbox_as_ewkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

    /// Return the Extended Well-Known Text (EWKT) representation of a TPCBox, its text prefixed with its SRID.
    #[doc(alias = "tpcbox_out")]
    fn as_ewkt(&self, maxdd: impl Into<i32>) -> String = tpcbox_out(self.inner(), Into::<i32>::into(maxdd), &raw mut size_out) [sized size_out];

    /// Return the ASCII hex-encoded Extended Well-Known Binary (HexEWKB) representation of a point cloud box.
    #[doc(alias = "tpcbox_as_hexewkb")]
    fn as_hexewkb(&self, variant: impl Into<u8>) -> String = tpcbox_as_hexewkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

    /// Return the ASCII hex-encoded Well-Known Binary (HexWKB) representation of a TPCBox.
    #[doc(alias = "tpcbox_as_hexwkb")]
    fn as_hexwkb(&self, variant: impl Into<u8>) -> String = tpcbox_as_hexwkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

    /// Return the Well-Known Text (WKT) representation of a TPCBox, its text without its SRID, as #stbox_as_text writes a spatiotemporal box.
    #[doc(alias = "tpcbox_as_text")]
    fn as_text(&self, maxdd: impl Into<i32>) -> String = tpcbox_as_text(self.inner(), Into::<i32>::into(maxdd), &raw mut size_out) [sized size_out];

    /// Return @p true if box1 is strictly behind box2 (Z-axis).
    #[doc(alias = "back_tpcbox_tpcbox")]
    fn back(&self, box2: &TPCBox) -> bool = back_tpcbox_tpcbox(self.inner(), box2.inner());

    /// Return @p true if box1 is strictly before box2 in time.
    #[doc(alias = "before_tpcbox_tpcbox")]
    fn before(&self, box2: &TPCBox) -> bool = before_tpcbox_tpcbox(self.inner(), box2.inner());

    /// Return @p true if box1 is strictly below box2 (Y-axis).
    #[doc(alias = "below_tpcbox_tpcbox")]
    fn below(&self, box2: &TPCBox) -> bool = below_tpcbox_tpcbox(self.inner(), box2.inner());

    /// Return @p true if the first TPCBox is contained in the second.
    #[doc(alias = "contained_tpcbox_tpcbox")]
    fn contained(&self, box2: &TPCBox) -> bool = contained_tpcbox_tpcbox(self.inner(), box2.inner());

    /// Return @p true if the first TPCBox contains the second.
    #[doc(alias = "contains_tpcbox_tpcbox")]
    fn contains(&self, box2: &TPCBox) -> bool = contains_tpcbox_tpcbox(self.inner(), box2.inner());

    /// Return a TPCBox from its Well-Known Binary (WKB) representation.
    #[doc(alias = "tpcbox_from_wkb")]
    fn from_binary(wkb: &[u8]) -> Result<TPCBox, ParseError> = tpcbox_from_wkb(wkb, wkb.len()) [read];

    /// Return a TPCBox from its ASCII hex-encoded Well-Known Binary (HexWKB) representation.
    #[doc(alias = "tpcbox_from_hexwkb")]
    fn from_hexwkb(hexwkb: &str) -> Result<TPCBox, ParseError> = tpcbox_from_hexwkb(hexwkb) [read hexwkb];

    /// Return a TPCBox from its Well-Known Text (WKT) representation.
    #[doc(alias = "tpcbox_in")]
    fn from_text(str: &str) -> Result<TPCBox, ParseError> = tpcbox_in(str) [read str];

    /// Return @p true if box1 is strictly in front of box2 (Z-axis).
    #[doc(alias = "front_tpcbox_tpcbox")]
    fn front(&self, box2: &TPCBox) -> bool = front_tpcbox_tpcbox(self.inner(), box2.inner());

    /// Return @p true if a TPCBox is in a geographic SRID.
    #[doc(alias = "tpcbox_geodetic")]
    fn geodetic(&self) -> bool = tpcbox_geodetic(self.inner());

    /// Return @p true if a TPCBox has its T (time) dimension set.
    #[doc(alias = "tpcbox_hast")]
    fn has_t(&self) -> bool = tpcbox_hast(self.inner());

    /// Return @p true if a TPCBox has its X dimension set.
    #[doc(alias = "tpcbox_hasx")]
    fn has_x(&self) -> bool = tpcbox_hasx(self.inner());

    /// Return @p true if a TPCBox has its Z dimension set.
    #[doc(alias = "tpcbox_hasz")]
    fn has_z(&self) -> bool = tpcbox_hasz(self.inner());

    /// Return the intersection of two TPCBoxes, or NULL if disjoint.
    #[doc(alias = "intersection_tpcbox_tpcbox")]
    fn intersection(&self, box2: &TPCBox) -> Option<TPCBox> = intersection_tpcbox_tpcbox(self.inner(), box2.inner());

    /// Return @p true if box1 is strictly left of box2 (X-axis).
    #[doc(alias = "left_tpcbox_tpcbox")]
    fn left(&self, box2: &TPCBox) -> bool = left_tpcbox_tpcbox(self.inner(), box2.inner());

    /// Return the nearest-approach distance between two TPCBox values.
    #[doc(alias = "nad_tpcbox_tpcbox")]
    fn nad(&self, box2: &TPCBox) -> Option<f64> = nad_tpcbox_tpcbox(self.inner(), box2.inner()) [no_answer];

    /// Return @p true if box1 does not extend below box2.
    #[doc(alias = "overabove_tpcbox_tpcbox")]
    fn overabove(&self, box2: &TPCBox) -> bool = overabove_tpcbox_tpcbox(self.inner(), box2.inner());

    /// Return @p true if box1 does not extend before box2 in time.
    #[doc(alias = "overafter_tpcbox_tpcbox")]
    fn overafter(&self, box2: &TPCBox) -> bool = overafter_tpcbox_tpcbox(self.inner(), box2.inner());

    /// Return @p true if box1 does not extend in front of box2.
    #[doc(alias = "overback_tpcbox_tpcbox")]
    fn overback(&self, box2: &TPCBox) -> bool = overback_tpcbox_tpcbox(self.inner(), box2.inner());

    /// Return @p true if box1 does not extend after box2 in time.
    #[doc(alias = "overbefore_tpcbox_tpcbox")]
    fn overbefore(&self, box2: &TPCBox) -> bool = overbefore_tpcbox_tpcbox(self.inner(), box2.inner());

    /// Return @p true if box1 does not extend above box2.
    #[doc(alias = "overbelow_tpcbox_tpcbox")]
    fn overbelow(&self, box2: &TPCBox) -> bool = overbelow_tpcbox_tpcbox(self.inner(), box2.inner());

    /// Return @p true if box1 does not extend behind box2.
    #[doc(alias = "overfront_tpcbox_tpcbox")]
    fn overfront(&self, box2: &TPCBox) -> bool = overfront_tpcbox_tpcbox(self.inner(), box2.inner());

    /// Return @p true if two TPCBox values overlap.
    #[doc(alias = "overlaps_tpcbox_tpcbox")]
    fn overlaps(&self, box2: &TPCBox) -> bool = overlaps_tpcbox_tpcbox(self.inner(), box2.inner());

    /// Return @p true if box1 does not extend to the right of box2.
    #[doc(alias = "overleft_tpcbox_tpcbox")]
    fn overleft(&self, box2: &TPCBox) -> bool = overleft_tpcbox_tpcbox(self.inner(), box2.inner());

    /// Return @p true if box1 does not extend to the left of box2.
    #[doc(alias = "overright_tpcbox_tpcbox")]
    fn overright(&self, box2: &TPCBox) -> bool = overright_tpcbox_tpcbox(self.inner(), box2.inner());

    /// Return the pgPointCloud schema id (pcid) of a TPCBox.
    #[doc(alias = "tpcbox_pcid")]
    fn pcid(&self) -> u32 = tpcbox_pcid(self.inner());

    /// Return @p true if box1 is strictly right of box2 (X-axis).
    #[doc(alias = "right_tpcbox_tpcbox")]
    fn right(&self, box2: &TPCBox) -> bool = right_tpcbox_tpcbox(self.inner(), box2.inner());

    /// Return a tpcbox with coordinate bounds rounded to a given number of decimal digits.
    #[doc(alias = "tpcbox_round")]
    fn round(&self, maxdd: impl Into<i32>) -> Option<TPCBox> = tpcbox_round(self.inner(), Into::<i32>::into(maxdd));

    /// Return @p true if two TPCBox values are equal in the common dimensions.
    #[doc(alias = "same_tpcbox_tpcbox")]
    fn same(&self, box2: &TPCBox) -> bool = same_tpcbox_tpcbox(self.inner(), box2.inner());

    /// Return the sort key of a point cloud box.
    #[doc(alias = "tpcbox_sortkey")]
    fn sortkey(&self) -> Vec<u8> = tpcbox_sortkey(self.inner(), &raw mut size_out) [sized size_out];

    /// Return the SRID of a TPCBox.
    #[doc(alias = "tpcbox_srid")]
    fn srid(&self) -> i32 = tpcbox_srid(self.inner());

    /// Return in the last argument the maximum T value of a TPCBox.
    #[doc(alias = "tpcbox_tmax")]
    fn t_max(&self) -> Option<DateTime<Utc>> = tpcbox_tmax(self.inner(), &raw mut result) [found result];

    /// Return in the last argument whether the maximum T value of a TPCBox is inclusive.
    #[doc(alias = "tpcbox_tmax_inc")]
    fn t_max_inc(&self) -> Option<bool> = tpcbox_tmax_inc(self.inner(), &raw mut result) [found result];

    /// Return in the last argument the minimum T value of a TPCBox.
    #[doc(alias = "tpcbox_tmin")]
    fn t_min(&self) -> Option<DateTime<Utc>> = tpcbox_tmin(self.inner(), &raw mut result) [found result];

    /// Return in the last argument whether the minimum T value of a TPCBox is inclusive.
    #[doc(alias = "tpcbox_tmin_inc")]
    fn t_min_inc(&self) -> Option<bool> = tpcbox_tmin_inc(self.inner(), &raw mut result) [found result];

    /// Project a TPCBox to a STBox by dropping the pcid.
    #[doc(alias = "tpcbox_to_stbox")]
    fn to_stbox(&self) -> STBox = tpcbox_to_stbox(self.inner());

    /// Return a TPCBox transformed into the schema of another pcid, which states the target SRID.
    #[doc(alias = "tpcbox_transform")]
    fn transform(&self, pcid: impl Into<u32>) -> Option<TPCBox> = tpcbox_transform(self.inner(), Into::<u32>::into(pcid));

    /// Return the union of two TPCBoxes.
    #[doc(alias = "union_tpcbox_tpcbox")]
    fn union(&self, box2: &TPCBox, strict: bool) -> Option<TPCBox> = union_tpcbox_tpcbox(self.inner(), box2.inner(), strict);
    }
}

impl crate::call::FromPtr for TPCBox {
    type C = meos_sys::TPCBox;
    fn from_ptr(ptr: *mut meos_sys::TPCBox) -> Self {
        Self::from_inner(ptr)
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
