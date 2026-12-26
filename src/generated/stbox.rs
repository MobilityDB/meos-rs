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

use super::{ops, TsTzSpan};
use crate::ParseError;
use chrono::{DateTime, TimeDelta, Utc};
use std::{ffi::c_void, hash::Hash, hash::Hasher, ptr};

/// A STBox of MEOS: the `STBox` it owns, released when dropped.
pub struct STBox {
    inner: ptr::NonNull<meos_sys::STBox>,
}

// SAFETY: one block MEOS allocated, with no reference to the thread that made it.
unsafe impl Send for STBox {}

impl Drop for STBox {
    fn drop(&mut self) {
        unsafe { meos_sys::meos_free(self.inner.as_ptr().cast::<c_void>()) }
    }
}

impl STBox {
    /// The `STBox` the value owns.
    pub fn inner(&self) -> *const meos_sys::STBox {
        self.inner.as_ptr()
    }

    /// The value owning `inner`, a `STBox` MEOS allocated.
    ///
    /// # Panics
    /// On a null pointer.
    pub fn from_inner(inner: *mut meos_sys::STBox) -> Self {
        Self {
            inner: ptr::NonNull::new(inner).expect("Null pointers not allowed"),
        }
    }

    /// The value owning `inner`, or `None` where MEOS answers no STBox.
    pub fn from_nullable(inner: *mut meos_sys::STBox) -> Option<Self> {
        ptr::NonNull::new(inner).map(|inner| Self { inner })
    }

    methods! {

    /// Return true if the first spatiotemporal box is above the second one.
    #[doc(alias = "above_stbox_stbox")]
    fn above(&self, box2: &STBox) -> bool = above_stbox_stbox(self.inner(), box2.inner());

    /// Return the area of a spatiotemporal box.
    #[doc(alias = "stbox_area")]
    fn area(&self, spheroid: impl Into<bool>) -> Option<f64> = stbox_area(self.inner(), Into::<bool>::into(spheroid)) [no_answer];

    /// Return the Well-Known Binary (WKB) representation of a spatiotemporal box.
    #[doc(alias = "stbox_as_wkb")]
    fn as_binary(&self, variant: impl Into<u8>) -> Vec<u8> = stbox_as_wkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

    /// Return the Extended Well-Known Binary (EWKB) representation of a spatiotemporal box.
    #[doc(alias = "stbox_as_ewkb")]
    fn as_ewkb(&self, variant: impl Into<u8>) -> Vec<u8> = stbox_as_ewkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

    /// Return the Extended Well-Known Text (EWKT) representation of a spatiotemporal box, its text prefixed with its SRID.
    #[doc(alias = "stbox_out")]
    fn as_ewkt(&self, maxdd: impl Into<i32>) -> String = stbox_out(self.inner(), Into::<i32>::into(maxdd), &raw mut size_out) [sized size_out];

    /// Return the ASCII hex-encoded Extended Well-Known Binary (HexEWKB) representation of a spatiotemporal box.
    #[doc(alias = "stbox_as_hexewkb")]
    fn as_hexewkb(&self, variant: impl Into<u8>) -> String = stbox_as_hexewkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

    /// Return the ASCII hex-encoded Well-Known Binary (HexWKB) representation of a spatiotemporal box.
    #[doc(alias = "stbox_as_hexwkb")]
    fn as_hexwkb(&self, variant: impl Into<u8>) -> String = stbox_as_hexwkb(self.inner(), Into::<u8>::into(variant), &raw mut size_out) [sized size_out];

    /// Return the Well-Known Text (WKT) representation of a spatiotemporal box, its text without its SRID, as #tspatial_as_text writes a spatiotemporal value.
    #[doc(alias = "stbox_as_text")]
    fn as_text(&self, maxdd: impl Into<i32>) -> String = stbox_as_text(self.inner(), Into::<i32>::into(maxdd), &raw mut size_out) [sized size_out];

    /// Return true if the first spatiotemporal box is at the back of the second one.
    #[doc(alias = "back_stbox_stbox")]
    fn back(&self, box2: &STBox) -> bool = back_stbox_stbox(self.inner(), box2.inner());

    /// Return true if the first spatiotemporal box is below the second one.
    #[doc(alias = "below_stbox_stbox")]
    fn below(&self, box2: &STBox) -> bool = below_stbox_stbox(self.inner(), box2.inner());

    /// Return a spatiotemporal box with the space bounds expanded/decreased by a double.
    #[doc(alias = "stbox_expand_space")]
    fn expand_space(&self, d: impl Into<f64>) -> Option<STBox> = stbox_expand_space(self.inner(), Into::<f64>::into(d));

    /// Return a spatiotemporal box with the time span expanded/decreased by an interval.
    #[doc(alias = "stbox_expand_time")]
    fn expand_time(&self, interv: TimeDelta) -> Option<STBox> = stbox_expand_time(self.inner(), interv);

    /// Return a spatiotemporal box from its Well-Known Binary (WKB) representation.
    #[doc(alias = "stbox_from_wkb")]
    fn from_binary(wkb: &[u8]) -> Result<STBox, ParseError> = stbox_from_wkb(wkb, wkb.len()) [read];

    #[cfg(feature = "geos")]
    /// Return a spatiotemporal box from a geometry/geography and a timestamptz.
    #[doc(alias = "geo_timestamptz_to_stbox")]
    fn from_geo_timestamptz(gs: &geos::Geometry, t: DateTime<Utc>) -> Option<STBox> = geo_timestamptz_to_stbox(crate::call::Geometry(gs), t);

    #[cfg(feature = "geos")]
    /// Return a spatiotemporal box from a geometry/geography and a timestamptz span.
    #[doc(alias = "geo_tstzspan_to_stbox")]
    fn from_geo_tstzspan(gs: &geos::Geometry, s: &TsTzSpan) -> Option<STBox> = geo_tstzspan_to_stbox(crate::call::Geometry(gs), s.inner());

    /// Return the spatiotemporal bounding box of an H3 cell and a timestamptz.
    #[doc(alias = "h3index_timestamptz_to_stbox")]
    fn from_h3index_timestamptz(cell: impl Into<u64>, t: DateTime<Utc>) -> STBox = h3index_timestamptz_to_stbox(Into::<u64>::into(cell), t);

    /// Return the spatiotemporal bounding box of an H3 cell and a timestamptz span.
    #[doc(alias = "h3index_tstzspan_to_stbox")]
    fn from_h3index_tstzspan(cell: impl Into<u64>, s: &TsTzSpan) -> STBox = h3index_tstzspan_to_stbox(Into::<u64>::into(cell), s.inner());

    /// Return a spatiotemporal box from its ASCII hex-encoded Well-Known Binary (WKB) representation.
    #[doc(alias = "stbox_from_hexwkb")]
    fn from_hexwkb(hexwkb: &str) -> Result<STBox, ParseError> = stbox_from_hexwkb(hexwkb) [read hexwkb];

    /// Return the spatiotemporal bounding box of a quadbin cell and a timestamptz.
    #[doc(alias = "quadbin_timestamptz_to_stbox")]
    fn from_quadbin_timestamptz(cell: impl Into<u64>, t: DateTime<Utc>) -> STBox = quadbin_timestamptz_to_stbox(Into::<u64>::into(cell), t);

    /// Return the spatiotemporal bounding box of a quadbin cell and a timestamptz span.
    #[doc(alias = "quadbin_tstzspan_to_stbox")]
    fn from_quadbin_tstzspan(cell: impl Into<u64>, s: &TsTzSpan) -> STBox = quadbin_tstzspan_to_stbox(Into::<u64>::into(cell), s.inner());

    /// Return the spatiotemporal bounding box of an S2 cell and a timestamptz.
    #[doc(alias = "s2cell_timestamptz_to_stbox")]
    fn from_s2cell_timestamptz(cell: impl Into<u64>, t: DateTime<Utc>) -> STBox = s2cell_timestamptz_to_stbox(Into::<u64>::into(cell), t);

    /// Return the spatiotemporal bounding box of an S2 cell and a timestamptz span.
    #[doc(alias = "s2cell_tstzspan_to_stbox")]
    fn from_s2cell_tstzspan(cell: impl Into<u64>, s: &TsTzSpan) -> STBox = s2cell_tstzspan_to_stbox(Into::<u64>::into(cell), s.inner());

    /// Return a spatiotemporal box from its Well-Known Text (WKT) representation.
    #[doc(alias = "stbox_in")]
    fn from_text(str: &str) -> Result<STBox, ParseError> = stbox_in(str) [read str];

    /// Convert a timestamptz into a spatiotemporal box.
    #[doc(alias = "timestamptz_to_stbox")]
    fn from_timestamptz(t: DateTime<Utc>) -> STBox = timestamptz_to_stbox(t);

    /// Return true if the first spatiotemporal box is in front of the the second one.
    #[doc(alias = "front_stbox_stbox")]
    fn front(&self, box2: &STBox) -> bool = front_stbox_stbox(self.inner(), box2.inner());

    /// Return a spatiotemporal box with only the space dimension.
    #[doc(alias = "stbox_get_space")]
    fn get_space(&self) -> STBox = stbox_get_space(self.inner());

    #[cfg(feature = "geos")]
    /// Return a tile in the spatial grid of a spatiotemporal box.
    #[doc(alias = "stbox_get_space_tile")]
    fn get_space_tile(point: &geos::Geometry, xsize: impl Into<f64>, ysize: impl Into<f64>, zsize: impl Into<f64>, sorigin: &geos::Geometry) -> Option<STBox> = stbox_get_space_tile(crate::call::Geometry(point), Into::<f64>::into(xsize), Into::<f64>::into(ysize), Into::<f64>::into(zsize), crate::call::Geometry(sorigin));

    #[cfg(feature = "geos")]
    /// Return a tile in the spatiotemporal grid of a spatiotemporal box.
    #[doc(alias = "stbox_get_space_time_tile")]
    #[allow(clippy::too_many_arguments)]
    fn get_space_time_tile(point: &geos::Geometry, t: DateTime<Utc>, xsize: impl Into<f64>, ysize: impl Into<f64>, zsize: impl Into<f64>, duration: TimeDelta, sorigin: &geos::Geometry, torigin: DateTime<Utc>) -> Option<STBox> = stbox_get_space_time_tile(crate::call::Geometry(point), t, Into::<f64>::into(xsize), Into::<f64>::into(ysize), Into::<f64>::into(zsize), duration, crate::call::Geometry(sorigin), torigin);

    /// Return a tile in the temporal grid of a spatiotemporal box.
    #[doc(alias = "stbox_get_time_tile")]
    fn get_time_tile(t: DateTime<Utc>, duration: TimeDelta, torigin: DateTime<Utc>) -> STBox = stbox_get_time_tile(t, duration, torigin);

    /// Return true if a spatiotemporal box has time dimension.
    #[doc(alias = "stbox_hast")]
    fn has_t(&self) -> bool = stbox_hast(self.inner());

    /// Return true if a spatiotemporal box has value dimension.
    #[doc(alias = "stbox_hasx")]
    fn has_x(&self) -> bool = stbox_hasx(self.inner());

    /// Return true if a spatiotemporal box has Z dimension.
    #[doc(alias = "stbox_hasz")]
    fn has_z(&self) -> bool = stbox_hasz(self.inner());

    /// Return the 64-bit hash of a spatiotemporal box using a seed.
    #[doc(alias = "stbox_hash_extended")]
    fn hash_extended(&self, seed: impl Into<u64>) -> u64 = stbox_hash_extended(self.inner(), Into::<u64>::into(seed));

    /// Return the intersection of the spatiotemporal boxes.
    #[doc(alias = "intersection_stbox_stbox")]
    fn intersection(&self, box2: &STBox) -> Option<STBox> = intersection_stbox_stbox(self.inner(), box2.inner());

    /// Return true if a spatiotemporal box is geodetic.
    #[doc(alias = "stbox_isgeodetic")]
    fn is_geodetic(&self) -> bool = stbox_isgeodetic(self.inner());

    /// Return true if the first spatiotemporal box is to the left of the second one.
    #[doc(alias = "left_stbox_stbox")]
    fn left(&self, box2: &STBox) -> bool = left_stbox_stbox(self.inner(), box2.inner());

    /// Return the nearest approach distance between two spatiotemporal boxes.
    #[doc(alias = "nad_stbox_stbox")]
    fn nad(&self, box2: &STBox) -> Option<f64> = nad_stbox_stbox(self.inner(), box2.inner(), true) [no_answer];

    /// Return true if the first spatiotemporal box does not extend below the second one.
    #[doc(alias = "overabove_stbox_stbox")]
    fn overabove(&self, box2: &STBox) -> bool = overabove_stbox_stbox(self.inner(), box2.inner());

    /// Return true if the first spatiotemporal box does not extend to the front of the second one.
    #[doc(alias = "overback_stbox_stbox")]
    fn overback(&self, box2: &STBox) -> bool = overback_stbox_stbox(self.inner(), box2.inner());

    /// Return true if the first spatiotemporal box does not extend above the second one.
    #[doc(alias = "overbelow_stbox_stbox")]
    fn overbelow(&self, box2: &STBox) -> bool = overbelow_stbox_stbox(self.inner(), box2.inner());

    /// Return true if the first spatiotemporal box does not extend to the back of the second one.
    #[doc(alias = "overfront_stbox_stbox")]
    fn overfront(&self, box2: &STBox) -> bool = overfront_stbox_stbox(self.inner(), box2.inner());

    /// Return true if the first spatiotemporal box does not extend to the right of the second one.
    #[doc(alias = "overleft_stbox_stbox")]
    fn overleft(&self, box2: &STBox) -> bool = overleft_stbox_stbox(self.inner(), box2.inner());

    /// Return true if the first spatiotemporal box does not extend to the left of the second one.
    #[doc(alias = "overright_stbox_stbox")]
    fn overright(&self, box2: &STBox) -> bool = overright_stbox_stbox(self.inner(), box2.inner());

    /// Return the permieter of the spatiotemporal box.
    #[doc(alias = "stbox_perimeter")]
    fn perimeter(&self, spheroid: impl Into<bool>) -> Option<f64> = stbox_perimeter(self.inner(), Into::<bool>::into(spheroid)) [no_answer];

    /// Return a spatiotemporal box split with respect to its space bounds in four quadrants (2D) or eight octants (3D).
    #[doc(alias = "stbox_quad_split")]
    fn quad_split(&self) -> Vec<STBox> = stbox_quad_split(self.inner(), &raw mut count) [block count];

    /// Return true if the first spatiotemporal box is to the right of the second one.
    #[doc(alias = "right_stbox_stbox")]
    fn right(&self, box2: &STBox) -> bool = right_stbox_stbox(self.inner(), box2.inner());

    /// Return a spatiotemporal box with the precision of the coordinates set to a number of decimal places.
    #[doc(alias = "stbox_round")]
    fn round(&self, maxdd: impl Into<i32>) -> STBox = stbox_round(self.inner(), Into::<i32>::into(maxdd));

    /// Return a spatiotemporal box with the time span scaled by an interval.
    #[doc(alias = "stbox_scale_time")]
    fn scale_time(&self, duration: TimeDelta) -> STBox = stbox_scale_time(self.inner(), duration);

    /// Return a spatiotemporal box with the coordinates set to an SRID.
    #[doc(alias = "stbox_set_srid")]
    fn set_srid(&self, srid: impl Into<i32>) -> STBox = stbox_set_srid(self.inner(), Into::<i32>::into(srid));

    /// Return a spatiotemporal box with the time span shifted and scaled by two intervals.
    #[doc(alias = "stbox_shift_scale_time")]
    fn shift_scale_time(&self, shift: TimeDelta, duration: TimeDelta) -> STBox = stbox_shift_scale_time(self.inner(), shift, duration);

    /// Return a spatiotemporal box with the time span shifted by an interval.
    #[doc(alias = "stbox_shift_time")]
    fn shift_time(&self, shift: TimeDelta) -> STBox = stbox_shift_time(self.inner(), shift);

    /// Return the sort key of a spatiotemporal box, the bytes whose unsigned byte order is the order of #stbox_cmp and whose byte equality is #stbox_eq.
    #[doc(alias = "stbox_sortkey")]
    fn sortkey(&self) -> Vec<u8> = stbox_sortkey(self.inner(), &raw mut size_out) [sized size_out];

    #[cfg(feature = "geos")]
    /// Return the spatial grid of a spatiotemporal box.
    #[doc(alias = "stbox_space_tiles")]
    fn space_tiles(&self, xsize: impl Into<f64>, ysize: impl Into<f64>, zsize: impl Into<f64>, sorigin: &geos::Geometry, border_inc: impl Into<bool>) -> Vec<STBox> = stbox_space_tiles(self.inner(), Into::<f64>::into(xsize), Into::<f64>::into(ysize), Into::<f64>::into(zsize), crate::call::Geometry(sorigin), Into::<bool>::into(border_inc), &raw mut count) [block count];

    #[cfg(feature = "geos")]
    /// Return the spatiotemporal grid of a spatiotemporal box.
    #[doc(alias = "stbox_space_time_tiles")]
    #[allow(clippy::too_many_arguments)]
    fn space_time_tiles(&self, xsize: impl Into<f64>, ysize: impl Into<f64>, zsize: impl Into<f64>, duration: TimeDelta, sorigin: &geos::Geometry, torigin: DateTime<Utc>, border_inc: impl Into<bool>) -> Vec<STBox> = stbox_space_time_tiles(self.inner(), Into::<f64>::into(xsize), Into::<f64>::into(ysize), Into::<f64>::into(zsize), duration, crate::call::Geometry(sorigin), torigin, Into::<bool>::into(border_inc), &raw mut count) [block count];

    /// Return the SRID of a spatiotemporal box.
    #[doc(alias = "stbox_srid")]
    fn srid(&self) -> i32 = stbox_srid(self.inner());

    /// Return in the last argument the maximum T value of a spatiotemporal box.
    #[doc(alias = "stbox_tmax")]
    fn t_max(&self) -> Option<DateTime<Utc>> = stbox_tmax(self.inner(), &raw mut result) [found result];

    /// Return in the last argument whether the maximum T value of a spatiotemporal box is inclusive.
    #[doc(alias = "stbox_tmax_inc")]
    fn t_max_inc(&self) -> Option<bool> = stbox_tmax_inc(self.inner(), &raw mut result) [found result];

    /// Return in the last argument the minimum T value of a spatiotemporal box.
    #[doc(alias = "stbox_tmin")]
    fn t_min(&self) -> Option<DateTime<Utc>> = stbox_tmin(self.inner(), &raw mut result) [found result];

    /// Return in the last argument whether the maximum T value of a spatiotemporal box is inclusive.
    #[doc(alias = "stbox_tmin_inc")]
    fn t_min_inc(&self) -> Option<bool> = stbox_tmin_inc(self.inner(), &raw mut result) [found result];

    /// Return the spatiotemporal grid of a spatiotemporal box.
    #[doc(alias = "stbox_time_tiles")]
    fn time_tiles(&self, duration: TimeDelta, torigin: DateTime<Utc>, border_inc: impl Into<bool>) -> Vec<STBox> = stbox_time_tiles(self.inner(), duration, torigin, Into::<bool>::into(border_inc), &raw mut count) [block count];

    #[cfg(feature = "geos")]
    /// Convert a spatiotemporal box, planar or geodetic, into a geography.
    #[doc(alias = "stbox_to_geog")]
    fn to_geog(&self) -> Result<geos::Geometry, geos::Error> = stbox_to_geog(self.inner());

    #[cfg(feature = "geos")]
    /// Convert a spatiotemporal box, planar or geodetic, into a geometry.
    #[doc(alias = "stbox_to_geom")]
    fn to_geom(&self) -> Result<geos::Geometry, geos::Error> = stbox_to_geom(self.inner());

    /// Convert a spatiotemporal box into a timestamptz span.
    #[doc(alias = "stbox_to_tstzspan")]
    fn to_tstzspan(&self) -> TsTzSpan = stbox_to_tstzspan(self.inner());

    /// Return a spatiotemporal box transformed to another SRID.
    #[doc(alias = "stbox_transform")]
    fn transform(&self, srid: impl Into<i32>) -> Option<STBox> = stbox_transform(self.inner(), Into::<i32>::into(srid));

    /// Return a spatiotemporal box transformed to another SRID using a pipeline.
    #[doc(alias = "stbox_transform_pipeline")]
    fn transform_pipeline(&self, pipelinestr: &str, srid: impl Into<i32>, is_forward: impl Into<bool>) -> STBox = stbox_transform_pipeline(self.inner(), pipelinestr, Into::<i32>::into(srid), Into::<bool>::into(is_forward));

    /// Return the union of the spatiotemporal boxes.
    #[doc(alias = "union_stbox_stbox")]
    fn union(&self, box2: &STBox, strict: bool) -> STBox = union_stbox_stbox(self.inner(), box2.inner(), strict);

    /// Return the volume of a 3D spatiotemporal box.
    #[doc(alias = "stbox_volume")]
    fn volume(&self) -> Option<f64> = stbox_volume(self.inner()) [no_answer];

    /// Return in the last argument the maximum X value of a spatiotemporal box.
    #[doc(alias = "stbox_xmax")]
    fn x_max(&self) -> Option<f64> = stbox_xmax(self.inner(), &raw mut result) [found result];

    /// Return in the last argument the minimum X value of a spatiotemporal box.
    #[doc(alias = "stbox_xmin")]
    fn x_min(&self) -> Option<f64> = stbox_xmin(self.inner(), &raw mut result) [found result];

    /// Return in the last argument the maximum Y value of a spatiotemporal box.
    #[doc(alias = "stbox_ymax")]
    fn y_max(&self) -> Option<f64> = stbox_ymax(self.inner(), &raw mut result) [found result];

    /// Return in the last argument the minimum Y value of a spatiotemporal box.
    #[doc(alias = "stbox_ymin")]
    fn y_min(&self) -> Option<f64> = stbox_ymin(self.inner(), &raw mut result) [found result];

    /// Return in the last argument the maximum Z value of a spatiotemporal box.
    #[doc(alias = "stbox_zmax")]
    fn z_max(&self) -> Option<f64> = stbox_zmax(self.inner(), &raw mut result) [found result];

    /// Return in the last argument the minimum Z value of a spatiotemporal box.
    #[doc(alias = "stbox_zmin")]
    fn z_min(&self) -> Option<f64> = stbox_zmin(self.inner(), &raw mut result) [found result];
    }

    /// Return true if a spatiotemporal box and the box of a timestamptz span are adjacent.
    ///
    /// Over each operand type `ops::Adjacent` is implemented for.
    #[doc(alias = "adjacent_stbox_stbox")]
    #[doc(alias = "adjacent_stbox_tstzspan")]
    #[doc(alias = "adjacent_stbox_tstzspanset")]
    pub fn adjacent<O: ops::Adjacent<STBox>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::adjacent_of(self.inner(), other) }
    }

    /// Return true if a spatiotemporal box is after the box of a timestamptz span.
    ///
    /// Over each operand type `ops::After` is implemented for.
    #[doc(alias = "after_stbox_stbox")]
    #[doc(alias = "after_stbox_tstzspan")]
    #[doc(alias = "after_stbox_tstzspanset")]
    pub fn after<O: ops::After<STBox>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::after_of(self.inner(), other) }
    }

    /// Return true if a spatiotemporal box is before the box of a timestamptz span.
    ///
    /// Over each operand type `ops::Before` is implemented for.
    #[doc(alias = "before_stbox_stbox")]
    #[doc(alias = "before_stbox_tstzspan")]
    #[doc(alias = "before_stbox_tstzspanset")]
    pub fn before<O: ops::Before<STBox>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::before_of(self.inner(), other) }
    }

    /// Return true if a spatiotemporal box is contained in the box of a timestamptz span.
    ///
    /// Over each operand type `ops::Contained` is implemented for.
    #[doc(alias = "contained_stbox_stbox")]
    #[doc(alias = "contained_stbox_tstzspan")]
    #[doc(alias = "contained_stbox_tstzspanset")]
    pub fn contained<O: ops::Contained<STBox>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::contained_of(self.inner(), other) }
    }

    /// Return true if a spatiotemporal box contains the box of a timestamptz span.
    ///
    /// Over each operand type `ops::Contains` is implemented for.
    #[doc(alias = "contains_stbox_stbox")]
    #[doc(alias = "contains_stbox_tstzspan")]
    #[doc(alias = "contains_stbox_tstzspanset")]
    pub fn contains<O: ops::Contains<STBox>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::contains_of(self.inner(), other) }
    }

    /// Return true if a spatiotemporal box is not before the box of a timestamptz span.
    ///
    /// Over each operand type `ops::Overafter` is implemented for.
    #[doc(alias = "overafter_stbox_stbox")]
    #[doc(alias = "overafter_stbox_tstzspan")]
    #[doc(alias = "overafter_stbox_tstzspanset")]
    pub fn overafter<O: ops::Overafter<STBox>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overafter_of(self.inner(), other) }
    }

    /// Return true if a spatiotemporal box is not after the box of a timestamptz span.
    ///
    /// Over each operand type `ops::Overbefore` is implemented for.
    #[doc(alias = "overbefore_stbox_stbox")]
    #[doc(alias = "overbefore_stbox_tstzspan")]
    #[doc(alias = "overbefore_stbox_tstzspanset")]
    pub fn overbefore<O: ops::Overbefore<STBox>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overbefore_of(self.inner(), other) }
    }

    /// Return true if a spatiotemporal box and the box of a timestamptz span overlap.
    ///
    /// Over each operand type `ops::Overlaps` is implemented for.
    #[doc(alias = "overlaps_stbox_stbox")]
    #[doc(alias = "overlaps_stbox_tstzspan")]
    #[doc(alias = "overlaps_stbox_tstzspanset")]
    pub fn overlaps<O: ops::Overlaps<STBox>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::overlaps_of(self.inner(), other) }
    }

    /// Return true if a spatiotemporal box and the box of a timestamptz span are equal in the common dimensions.
    ///
    /// Over each operand type `ops::Same` is implemented for.
    #[doc(alias = "same_stbox_stbox")]
    #[doc(alias = "same_stbox_tstzspan")]
    #[doc(alias = "same_stbox_tstzspanset")]
    pub fn same<O: ops::Same<STBox>>(&self, other: O) -> O::Output {
        // SAFETY: the pointer is the receiver's own value, alive for the call.
        unsafe { O::same_of(self.inner(), other) }
    }
}

impl crate::call::FromPtr for STBox {
    type C = meos_sys::STBox;
    fn from_ptr(ptr: *mut meos_sys::STBox) -> Self {
        Self::from_inner(ptr)
    }
}

impl Clone for STBox {
    fn clone(&self) -> Self {
        Self::from_inner(unsafe { meos_call!(meos_sys::stbox_copy(self.inner())) })
    }
}

impl PartialEq for STBox {
    fn eq(&self, other: &Self) -> bool {
        unsafe { meos_call!(meos_sys::stbox_eq(self.inner(), other.inner())) }
    }
}

impl Eq for STBox {}

impl PartialOrd for STBox {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(Ord::cmp(self, other))
    }
}

impl Ord for STBox {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe { meos_call!(meos_sys::stbox_cmp(self.inner(), other.inner())) }.cmp(&0)
    }
}

impl Hash for STBox {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u32(unsafe { meos_call!(meos_sys::stbox_hash(self.inner())) });
    }
}

impl std::fmt::Display for STBox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        crate::utils::write_meos_text(f, |digits, size| unsafe {
            meos_sys::stbox_out(self.inner(), digits, size)
        })
    }
}

impl std::fmt::Debug for STBox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}
impl STBox {
    /// The values of a block of `count` STBoxs MEOS allocated, each copied out and the block released.
    pub(crate) fn from_block(block: *mut meos_sys::STBox, count: i32) -> Vec<Self> {
        let values = (0..usize::try_from(count).unwrap_or(0))
            .map(|i| Self::from_inner(unsafe { meos_call!(meos_sys::stbox_copy(block.add(i))) }))
            .collect();
        unsafe { meos_sys::meos_free(block.cast::<c_void>()) };
        values
    }
}

impl crate::call::FromBlock for STBox {
    type C = meos_sys::STBox;
    fn read_block(block: *mut meos_sys::STBox, count: i32) -> Vec<Self> {
        Self::from_block(block, count)
    }
}
