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

use crate::utils::{take_meos_string, Owned};
use crate::temporal::tinstant::TInstant;
use crate::temporal::JSONCVariant;
use crate::{
    boxes::STBox,
    factory, factory_or_none,
    temporal::{number::tfloat::TFloat, tbool::TBool, temporal::Temporal},
    MeosEnum,
};
use geos::{CoordDimensions, Geom, Geometry, WKBWriter};
use meos_sys::GSERIALIZED;
use std::{
    ffi::CString,
    ptr, slice,
};

/// Converts `geometry` to a geometry MEOS allocated, which the returned owner frees.
pub(super) fn geometry_to_gserialized(geometry: &Geometry) -> Owned<GSERIALIZED> {
    let mut writer = WKBWriter::new().expect("Failed to create WKBWriter");
    writer.set_output_dimension(CoordDimensions::ThreeD);
    let wkb: Vec<u8> = writer.write_wkb(geometry).unwrap();
    let wkb_len = wkb.len();
    Owned::new(unsafe {
        meos_call!(meos_sys::geo_from_ewkb(
            wkb.as_ptr(),
            wkb_len,
            geometry.get_srid().unwrap_or_default(),
        ))
    })
}

/// Converts `geometry` to a geography MEOS allocated, which the returned owner frees.
pub(super) fn geometry_to_gserialized_geog(geometry: &Geometry) -> Owned<GSERIALIZED> {
    let geom = geometry_to_gserialized(geometry);
    Owned::new(unsafe { meos_call!(meos_sys::geom_to_geog(geom.as_ptr())) })
}

/// Converts `geometry` to the value MEOS takes for a type with `GEODETIC` as `geodetic`: a
/// geography for the geography types, a geometry otherwise.
pub(crate) fn to_gserialized(geometry: &Geometry, geodetic: bool) -> Owned<GSERIALIZED> {
    if geodetic {
        geometry_to_gserialized_geog(geometry)
    } else {
        geometry_to_gserialized(geometry)
    }
}

/// Reads a geometry MEOS allocated as a GEOS geometry, then frees it, as `take_meos_string`
/// reads a string.
pub(crate) fn take_geometry(gs: *mut GSERIALIZED) -> Result<Geometry, geos::Error> {
    let gs = Owned::new(gs);
    let mut size = 0;
    let bytes = Owned::new(unsafe {
        meos_call!(meos_sys::geo_as_ewkb(
            gs.as_ptr(),
            meos_sys::WKB_XDR as u8,
            ptr::addr_of_mut!(size)
        ))
    });
    Geometry::new_from_wkb(unsafe { slice::from_raw_parts(bytes.as_ptr(), size) })
}

/// Creates a geometry set (non-geodetic) from a slice of geometries. `geoset_make` copies the
/// values into the set, so they are freed once it is made.
pub(super) fn create_geomset(values: &[Geometry]) -> Owned<meos_sys::Set> {
    let cgeos: Vec<_> = values.iter().map(geometry_to_gserialized).collect();
    let mut ptrs: Vec<_> = cgeos.iter().map(Owned::as_ptr).collect();
    Owned::new(unsafe {
        meos_call!(meos_sys::geoset_make(
            ptrs.as_mut_ptr(),
            values.len() as i32
        ))
    })
}

/// Creates a geography set (geodetic) from a slice of geometries. `geoset_make` copies the
/// values into the set, so they are freed once it is made.
pub(super) fn create_geogset(values: &[Geometry]) -> Owned<meos_sys::Set> {
    let cgeos: Vec<_> = values.iter().map(geometry_to_gserialized_geog).collect();
    let mut ptrs: Vec<_> = cgeos.iter().map(Owned::as_ptr).collect();
    Owned::new(unsafe {
        meos_call!(meos_sys::geoset_make(
            ptrs.as_mut_ptr(),
            values.len() as i32
        ))
    })
}

pub trait TGeoTrait: Temporal {
    /// The temporal point type of the centroid of `Self`: `TGeomPoint` for the geometry
    /// types and `TGeogPoint` for the geography types.
    type TPointType: MeosEnum + TGeoTrait;
    /// Whether the type holds geographies, with geodetic coordinates, rather than geometries:
    /// `true` for `TGeogPoint` and `TGeography`. The geometries the methods take are read as
    /// geographies for these types.
    const GEODETIC: bool;
    /// Returns the temporal point as a WKT string.
    ///
    /// ## Arguments
    ///
    /// * `precision` - The precision of the returned geometry.
    ///
    /// ## Returns
    ///
    /// A `String` representing the temporal point.
    ///
    /// ## MEOS Functions
    ///
    /// `tpoint_out`
    fn as_wkt(&self, precision: i32) -> String {
        let mut size = 0;
        let out_str = unsafe { meos_call!(meos_sys::tspatial_as_text(self.inner(), precision, &raw mut size)) };
        unsafe { take_meos_string(out_str, size) }.unwrap()
    }

    /// Returns the temporal point as an EWKT string.
    ///
    /// ## Arguments
    ///
    /// * `precision` - The precision of the returned geometry.
    ///
    /// ## Returns
    ///
    /// A `String` representing the temporal point.
    ///
    /// ## MEOS Functions
    ///
    /// `tpoint_as_ewkt`
    fn as_ewkt(&self, precision: i32) -> String {
        let mut size = 0;
        let out_str = unsafe { meos_call!(meos_sys::tspatial_as_ewkt(self.inner(), precision, &raw mut size)) };
        unsafe { take_meos_string(out_str, size) }.unwrap()
    }

    /// Returns the trajectory of the temporal point as a `GeoJSON` string.
    ///
    /// ## Arguments
    ///
    /// * `option` - The option to use when serializing the trajectory.
    /// * `precision` - The precision of the returned geometry.
    /// * `srs` - The spatial reference system of the returned geometry.
    ///
    /// ## Returns
    ///
    /// A `String` representing the trajectory of the temporal point.
    ///
    /// ## MEOS Functions
    ///
    /// `gserialized_as_geojson`
    fn as_geojson(&self, variant: JSONCVariant, srs: &str) -> Option<String> {
        let cstring = CString::new(srs).unwrap();
        let trajectory = unsafe { meos_call!(meos_sys::tpoint_trajectory(self.inner(), false)) };
        let mut size = 0;
        let out_str = unsafe {
            meos_call!(meos_sys::geo_as_geojson(trajectory, variant as i32, 5, cstring.as_ptr(), &raw mut size))
        };
        unsafe { take_meos_string(out_str, size) }
    }

    /// Returns the length of the trajectory.
    ///
    /// ## Returns
    ///
    /// A `f64` with the length of the trajectory.
    ///
    /// ## MEOS Functions
    ///
    /// `tpoint_length`
    fn length(&self) -> f64 {
        unsafe { meos_call!(meos_sys::tpoint_length(self.inner(), true)) }
    }

    /// Returns the cumulative length of the trajectory.
    ///
    /// ## Returns
    ///
    /// A `TFloat` with the cumulative length of the trajectory.
    ///
    /// ## MEOS Functions
    ///
    /// `tpoint_cumulative_length`
    fn cumulative_length(&self) -> TFloat {
        factory::<TFloat>(unsafe { meos_call!(meos_sys::tpoint_cumulative_length(self.inner(), true)) })
    }

    /// Returns the speed of the temporal point.
    ///
    /// ## Returns
    ///
    /// A `TFloat` with the speed of the temporal point.
    ///
    /// ## MEOS Functions
    ///
    /// `tpoint_speed`
    fn speed(&self) -> TFloat {
        factory::<TFloat>(unsafe { meos_call!(meos_sys::tpoint_speed(self.inner(), true)) })
    }

    /// Returns the x coordinate of the temporal point.
    ///
    /// ## Returns
    ///
    /// A `TFloat` with the x coordinate of the temporal point.
    ///
    /// ## MEOS Functions
    ///
    /// `tpoint_get_x`
    #[deprecated(note = "use `get_x`")]
    fn x(&self) -> TFloat {
        factory::<TFloat>(unsafe { meos_call!(meos_sys::tpoint_get_x(self.inner())) })
    }

    /// Returns the y coordinate of the temporal point.
    ///
    /// ## Returns
    ///
    /// A `TFloat` with the y coordinate of the temporal point.
    ///
    /// ## MEOS Functions
    ///
    /// `tpoint_get_y`
    #[deprecated(note = "use `get_y`")]
    fn y(&self) -> TFloat {
        factory::<TFloat>(unsafe { meos_call!(meos_sys::tpoint_get_y(self.inner())) })
    }

    /// Returns the z coordinate of the temporal point.
    ///
    /// ## Returns
    ///
    /// A `TFloat` with the z coordinate of the temporal point.
    ///
    /// ## MEOS Functions
    ///
    /// `tpoint_get_z`
    fn z(&self) -> Option<TFloat> {
        if self.has_z() {
            Some(factory::<TFloat>(unsafe {
                meos_call!(meos_sys::tpoint_get_z(self.inner()))
            }))
        } else {
            None
        }
    }

    /// Returns whether the temporal point has a z coordinate.
    ///
    /// ## Returns
    ///
    /// A `bool` indicating whether the temporal point has a z coordinate.
    ///
    /// ## MEOS Functions
    ///
    /// `tpoint_start_value`
    #[allow(deprecated)]
    fn has_z(&self) -> bool {
        let stbox = self.stbox();
        unsafe { meos_call!(meos_sys::stbox_hasz(stbox.inner())) }
    }

    /// Returns a `STBox` representing the bounding box of the temporal point.
    ///
    /// ## Returns
    ///
    /// A `STBox` with the bounding box.
    ///
    /// ## MEOS Functions
    ///
    /// `tspatial_to_stbox`
    #[deprecated(note = "use `to_stbox`")]
    fn stbox(&self) -> STBox {
        STBox::from_inner(unsafe { meos_call!(meos_sys::tspatial_to_stbox(self.inner())) })
    }

    /// Returns a collection of bounding boxes representing the segments of the temporal point.
    ///
    /// ## Returns
    ///
    /// A `Vec<STBox>` with the bounding boxes.
    ///
    /// ## MEOS Functions
    ///
    /// `tpoint_stboxes`
    fn stboxes(&self) -> Vec<STBox> {
        let mut count = 0;
        let result = unsafe { meos_call!(meos_sys::tgeo_stboxes(self.inner(), ptr::addr_of_mut!(count))) };
        if result.is_null() {
            return Vec::new();
        }
        // MEOS returns the boxes in one array: each is copied into a box of its own, which its
        // `STBox` frees, and the array is freed once.
        let array = Owned::new(result);
        (0..count as usize)
            .map(|i| {
                STBox::from_inner(unsafe {
                    meos_call!(meos_sys::stbox_copy(array.as_ptr().add(i)))
                })
            })
            .collect()
    }

    /// Returns whether the temporal point is simple (i.e., does not self-intersect).
    ///
    /// ## Returns
    ///
    /// A `bool` indicating whether the temporal point is simple.
    ///
    /// ## MEOS Functions
    ///
    /// `tpoint_is_simple`
    fn is_simple(&self) -> bool {
        unsafe { meos_call!(meos_sys::tpoint_is_simple(self.inner())) }
    }

    /// Returns the temporal bearing between the temporal point and another point.
    ///
    /// ## Arguments
    ///
    /// * `other` - A `BaseGeometry` or `TPoint` to check the bearing to.
    ///
    /// ## Returns
    ///
    /// A `TFloat` indicating the temporal bearing between the temporal point and `other`, or `None`
    /// if they share no time.
    ///
    /// ## MEOS Functions
    ///
    /// `bearing_tpoint_point`, `bearing_tpoint_tpoint`
    fn bearing(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<TFloat> {
        factory_or_none::<TFloat>(unsafe {
            meos_call!(meos_sys::bearing_tpoint_tpoint(self.inner(), other.inner()))
        })
    }

    /// Returns the temporal bearing between the temporal point and another point.
    ///
    /// ## Arguments
    ///
    /// * `other` - A `BaseGeometry` or `TPoint` to check the bearing to.
    ///
    /// ## Returns
    ///
    /// A `TFloat` indicating the temporal bearing between the temporal point and `other`.
    ///
    /// ## MEOS Functions
    ///
    /// `bearing_tpoint_point`, `bearing_tpoint_tpoint`
    fn bearing_geometry(&self, geometry: &Geometry) -> TFloat {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        factory::<TFloat>(unsafe { meos_call!(meos_sys::bearing_tpoint_point(self.inner(), geo.as_ptr())) })
    }

    /// Returns the temporal azimuth of the temporal point.
    ///
    /// ## Returns
    ///
    /// A `TFloatSequenceSet` indicating the temporal azimuth of the temporal point.
    ///
    /// ## MEOS Functions
    ///
    /// `tpoint_azimuth`
    fn azimuth(&self) -> Option<TFloat> {
        let result = unsafe { meos_call!(meos_sys::tpoint_azimuth(self.inner())) };
        if result.is_null() {
            None
        } else {
            Some(factory::<TFloat>(result))
        }
    }

    /// Returns the angular difference of the temporal point.
    ///
    /// ## Returns
    ///
    /// A `TFloatSequenceSet` indicating the temporal angular difference of the temporal point.
    ///
    /// ## MEOS Functions
    ///
    /// `tpoint_angular_difference`
    fn angular_difference(&self) -> Option<TFloat> {
        let result = unsafe { meos_call!(meos_sys::tpoint_angular_difference(self.inner())) };
        if result.is_null() {
            None
        } else {
            Some(factory::<TFloat>(result))
        }
    }

    /// Returns the time-weighted centroid of the temporal point.
    ///
    /// ## Arguments
    ///
    /// * `precision` - The precision of the returned geometry.
    ///
    /// ## Returns
    ///
    /// A `BaseGeometry` indicating the time-weighted centroid of the temporal point.
    ///
    /// ## MEOS Functions
    ///
    /// `tpoint_twcentroid`
    fn time_weighted_centroid(&self) -> Result<Geometry, geos::Error> {
        let gs = unsafe { meos_call!(meos_sys::tpoint_twcentroid(self.inner())) };
        take_geometry(gs)
    }

    /// Returns the trajectory of the temporal point as a geos geometry.
    ///
    /// ## Arguments
    ///
    /// * `unary_union` - True when the `ST_UnaryUnion` function is applied to
    ///   the result to remove redundant geometry components. Note that applying the
    ///   `ST_UnaryUnion` function is EXTREMELY slow as reported by Issue MobilityDB#679.
    ///
    /// ## Returns
    ///
    /// A `Geometry` representing the trajectory.
    ///
    /// ## MEOS Functions
    ///
    /// `gserialized_to_geos_geometry`
    fn trajectory(&self, unary_union: bool) -> Result<Geometry, geos::Error> {
        let gs = unsafe { meos_call!(meos_sys::tpoint_trajectory(self.inner(), unary_union)) };

        take_geometry(gs)
    }

    // ------------------------- Spatial Reference System ----------------------

    /// Returns the SRID.
    ///
    /// MEOS Functions:
    ///     `tpoint_srid`
    fn srid(&self) -> i32 {
        unsafe { meos_call!(meos_sys::tspatial_srid(self.inner())) }
    }

    /// Returns a new `TPoint` with the given SRID.
    ///
    /// MEOS Functions:
    ///     `tpoint_set_srid`
    #[deprecated(note = "use `set_srid`")]
    fn with_srid(&self, srid: i32) -> Self {
        Self::from_inner_as_temporal(unsafe { meos_call!(meos_sys::tspatial_set_srid(self.inner(), srid)) })
    }

    // ------------------------- Transformations -------------------------------
    /// Round the coordinate values to a number of decimal places.
    ///
    /// Returns:
    ///     A new `TGeomPoint` object.
    ///
    /// MEOS Functions:
    ///     `tpoint_round`
    fn round(&self, max_decimals: i32) -> Self {
        Self::from_inner_as_temporal(unsafe {
            meos_call!(meos_sys::temporal_round(self.inner(), max_decimals))
        })
    }

    /// Split the temporal point into a collection of simple temporal points.
    ///
    /// Returns:
    ///     A `Vec<Self::Enum>`.
    ///
    /// MEOS Functions:
    ///     `tpoint_make_simple`
    fn make_simple(&self) -> Vec<Self::Enum> {
        let mut count = 0;
        let result =
            unsafe { meos_call!(meos_sys::tpoint_make_simple(self.inner(), ptr::addr_of_mut!(count))) };
        if result.is_null() {
            return Vec::new();
        }
        // Each piece is owned by the value `factory` wraps it in; the array holding them is not.
        let array = Owned::new(result);
        unsafe {
            std::slice::from_raw_parts(array.as_ptr(), count as usize)
                .iter()
                .map(|&temporal| factory::<Self::Enum>(temporal))
                .collect()
        }
    }

    /// Expands `self` with `other`.
    /// The result is equal to `self` but with the spatial dimensions
    /// expanded by `other` in all directions.
    ///
    /// Args:
    ///     other: The object to expand `self` with.
    ///
    /// Returns:
    ///     A new `STBox` instance.
    ///
    /// MEOS Functions:
    ///     `tpoint_expand_space`
    #[allow(deprecated)]
    fn expand(&self, distance: f64) -> STBox {
        STBox::from_inner(unsafe { meos_call!(meos_sys::stbox_expand_space(self.stbox().inner(), distance)) })
    }

    /// Returns a new `TPoint` of the same subclass of `self` transformed to another SRID.
    ///
    /// Args:
    ///     srid: The desired SRID
    ///
    /// Returns:
    ///      A new `TPoint` instance.
    ///
    /// MEOS Functions:
    ///     `tpoint_transform`
    fn transform(&self, srid: i32) -> Self {
        Self::from_inner_as_temporal(unsafe { meos_call!(meos_sys::tspatial_transform(self.inner(), srid)) })
    }

    // ------------------------- Position Operations ---------------------------

    /// Returns whether the bounding box of `self` is below to the bounding box of `other`.
    ///
    /// Args:
    ///     other: A box or a temporal object to compare to `self`.
    ///
    /// Returns:
    ///     True if below, False otherwise.
    ///
    /// See Also:
    ///     `TsTzSpan::is_before`
    #[deprecated(note = "use `below`")]
    fn is_below(&self, other: &impl Temporal<Enum = Self::Enum>) -> bool {
        unsafe { meos_call!(meos_sys::below_tspatial_tspatial(self.inner(), other.inner())) }
    }

    /// Returns whether the bounding box of `self` is over or below to the bounding box of `other`.
    ///
    /// Args:
    ///     other: A box or a temporal object to compare to `self`.
    ///
    /// Returns:
    ///     True if over or below, False otherwise.
    ///
    /// See Also:
    ///     `TsTzSpan::is_over_or_before`
    #[deprecated(note = "use `overbelow`")]
    fn is_over_or_below(&self, other: &impl Temporal<Enum = Self::Enum>) -> bool {
        unsafe { meos_call!(meos_sys::overbelow_tspatial_tspatial(self.inner(), other.inner())) }
    }

    /// Returns whether the bounding box of `self` is above to the bounding box of `other`.
    ///
    /// Args:
    ///     other: A box or a temporal object to compare to `self`.
    ///
    /// Returns:
    ///     True if above, False otherwise.
    ///
    /// See Also:
    ///     `TsTzSpan::is_after`
    #[deprecated(note = "use `above`")]
    fn is_above(&self, other: &impl Temporal<Enum = Self::Enum>) -> bool {
        unsafe { meos_call!(meos_sys::above_tspatial_tspatial(self.inner(), other.inner())) }
    }

    /// Returns whether the bounding box of `self` is over or above to the bounding box of `other`.
    ///
    /// Args:
    ///     other: A box or a temporal object to compare to `self`.
    ///
    /// Returns:
    ///     True if over or above, False otherwise.
    ///
    /// See Also:
    ///     `TsTzSpan::is_over_or_before`
    #[deprecated(note = "use `overabove`")]
    fn is_over_or_above(&self, other: &impl Temporal<Enum = Self::Enum>) -> bool {
        unsafe { meos_call!(meos_sys::overabove_tspatial_tspatial(self.inner(), other.inner())) }
    }

    /// Returns whether the bounding box of `self` is front to the bounding box of `other`. Both must have 3rd dimension
    ///
    /// Args:
    ///     other: A box or a temporal object to compare to `self`.
    ///
    /// Returns:
    ///     True if front, False otherwise.
    fn is_front(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<bool> {
        if self.has_z() {
            Some(unsafe { meos_call!(meos_sys::front_tspatial_tspatial(self.inner(), other.inner())) })
        } else {
            None
        }
    }

    /// Returns whether the bounding box of `self` is over or front to the bounding box of `other`.
    ///
    /// Args:
    ///     other: A box or a temporal object to compare to `self`.
    ///
    /// Returns:
    ///     True if over or front, False otherwise.
    ///
    /// See Also:
    ///     `TsTzSpan::is_over_or_before`
    fn is_over_or_front(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<bool> {
        if self.has_z() {
            Some(unsafe { meos_call!(meos_sys::overfront_tspatial_tspatial(self.inner(), other.inner())) })
        } else {
            None
        }
    }

    /// Returns whether the bounding box of `self` is behind to the bounding box of `other`.
    ///
    /// Args:
    ///     other: A box or a temporal object to compare to `self`.
    ///
    /// Returns:
    ///     True if behind, False otherwise.
    fn is_behind(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<bool> {
        if self.has_z() {
            Some(unsafe { meos_call!(meos_sys::back_tspatial_tspatial(self.inner(), other.inner())) })
        } else {
            None
        }
    }

    /// Returns whether the bounding box of `self` is over or behind to the bounding box of `other`.
    ///
    /// Args:
    ///     other: A box or a temporal object to compare to `self`.
    ///
    /// Returns:
    ///     True if over or behind, False otherwise.
    fn is_over_or_behind(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<bool> {
        if self.has_z() {
            Some(unsafe { meos_call!(meos_sys::overback_tspatial_tspatial(self.inner(), other.inner())) })
        } else {
            None
        }
    }

    // ------------------------- Positional vs STBox ---------------------------

    /// Returns true if `self` is spatially to the left of `stbox`. MEOS: `left_tspatial_stbox`
    #[deprecated(note = "use `left`")]
    fn is_left_of_stbox(&self, stbox: &STBox) -> bool {
        unsafe { meos_call!(meos_sys::left_tspatial_stbox(self.inner(), stbox.inner())) }
    }
    /// Returns true if `self` does not extend to the right of `stbox`. MEOS: `overleft_tspatial_stbox`
    #[deprecated(note = "use `overleft`")]
    fn is_over_or_left_of_stbox(&self, stbox: &STBox) -> bool {
        unsafe { meos_call!(meos_sys::overleft_tspatial_stbox(self.inner(), stbox.inner())) }
    }
    /// Returns true if `self` is spatially to the right of `stbox`. MEOS: `right_tspatial_stbox`
    #[deprecated(note = "use `right`")]
    fn is_right_of_stbox(&self, stbox: &STBox) -> bool {
        unsafe { meos_call!(meos_sys::right_tspatial_stbox(self.inner(), stbox.inner())) }
    }
    /// Returns true if `self` does not extend to the left of `stbox`. MEOS: `overright_tspatial_stbox`
    #[deprecated(note = "use `overright`")]
    fn is_over_or_right_of_stbox(&self, stbox: &STBox) -> bool {
        unsafe { meos_call!(meos_sys::overright_tspatial_stbox(self.inner(), stbox.inner())) }
    }
    /// Returns true if `self` is spatially below `stbox`. MEOS: `below_tspatial_stbox`
    #[deprecated(note = "use `below`")]
    fn is_below_stbox(&self, stbox: &STBox) -> bool {
        unsafe { meos_call!(meos_sys::below_tspatial_stbox(self.inner(), stbox.inner())) }
    }
    /// Returns true if `self` does not extend above `stbox`. MEOS: `overbelow_tspatial_stbox`
    #[deprecated(note = "use `overbelow`")]
    fn is_over_or_below_stbox(&self, stbox: &STBox) -> bool {
        unsafe { meos_call!(meos_sys::overbelow_tspatial_stbox(self.inner(), stbox.inner())) }
    }
    /// Returns true if `self` is spatially above `stbox`. MEOS: `above_tspatial_stbox`
    #[deprecated(note = "use `above`")]
    fn is_above_stbox(&self, stbox: &STBox) -> bool {
        unsafe { meos_call!(meos_sys::above_tspatial_stbox(self.inner(), stbox.inner())) }
    }
    /// Returns true if `self` does not extend below `stbox`. MEOS: `overabove_tspatial_stbox`
    #[deprecated(note = "use `overabove`")]
    fn is_over_or_above_stbox(&self, stbox: &STBox) -> bool {
        unsafe { meos_call!(meos_sys::overabove_tspatial_stbox(self.inner(), stbox.inner())) }
    }
    /// Returns true if the bounding boxes of `self` and `stbox` are adjacent. MEOS: `adjacent_tspatial_stbox`
    #[deprecated(note = "use `adjacent`")]
    fn is_adjacent_to_stbox(&self, stbox: &STBox) -> bool {
        unsafe { meos_call!(meos_sys::adjacent_tspatial_stbox(self.inner(), stbox.inner())) }
    }
    /// Returns true if the bounding boxes of `self` and `stbox` overlap. MEOS: `overlaps_tspatial_stbox`
    fn overlaps_stbox(&self, stbox: &STBox) -> bool {
        unsafe { meos_call!(meos_sys::overlaps_tspatial_stbox(self.inner(), stbox.inner())) }
    }
    /// Returns true if the bounding boxes of `self` and `stbox` are the same. MEOS: `same_tspatial_stbox`
    #[deprecated(note = "use `same`")]
    fn is_same_as_stbox(&self, stbox: &STBox) -> bool {
        unsafe { meos_call!(meos_sys::same_tspatial_stbox(self.inner(), stbox.inner())) }
    }
    /// Returns true if the bounding box of `self` is contained in `stbox`. MEOS: `contained_tspatial_stbox`
    #[deprecated(note = "use `contained`")]
    fn is_contained_in_stbox(&self, stbox: &STBox) -> bool {
        unsafe { meos_call!(meos_sys::contained_tspatial_stbox(self.inner(), stbox.inner())) }
    }
    /// Returns true if the bounding box of `self` contains `stbox`. MEOS: `contains_stbox_tspatial`
    fn contains_stbox(&self, stbox: &STBox) -> bool {
        unsafe { meos_call!(meos_sys::contains_stbox_tspatial(stbox.inner(), self.inner())) }
    }

    /// Returns a new temporal boolean indicating whether the temporal point is contained by `container`.
    ///
    /// # Arguments
    ///
    /// * `container` - An object to check for containing `self`.
    ///
    /// # Returns
    ///
    /// A new `TBool` indicating whether the temporal point is contained by `container`.
    ///
    /// # MEOS Functions
    ///
    /// * `tcontains_geo_tgeo`
    fn temporal_contained_in_geometry(&self, container: &Geometry) -> TBool {
        let geo = to_gserialized(container, Self::GEODETIC);
        factory::<TBool>(unsafe {
            meos_call!(meos_sys::tcontains_geo_tgeo(geo.as_ptr(), self.inner()))
        })
    }

    /// Returns a new temporal boolean indicating whether the temporal point is disjoint from `geometry`.
    ///
    /// # Arguments
    ///
    /// * `geometry` - An object to check for disjointness from.
    ///
    /// # Returns
    ///
    /// A new `TBool` indicating whether the temporal point is disjoint from `geometry`.
    ///
    /// # MEOS Functions
    ///
    /// * `tdisjoint_tgeo_geo`
    #[deprecated(note = "use `t_disjoint`")]
    fn temporal_disjoint_geometry(&self, geometry: &Geometry) -> TBool {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        factory::<TBool>(unsafe {
            meos_call!(meos_sys::tdisjoint_tgeo_geo(self.inner(), geo.as_ptr()))
        })
    }

    /// Returns a new temporal boolean indicating whether the temporal point is within `distance` of `other`.
    ///
    /// # Arguments
    ///
    /// * `other` - An object to check the distance to.
    /// * `distance` - The distance to check in units of the spatial reference system.
    ///
    /// # Returns
    ///
    /// A new `TBool` indicating whether the temporal point is within `distance` of `other`, or
    /// `None` if they share no time.
    ///
    /// # MEOS Functions
    ///
    /// * `tdwithin_tgeo_geo`, `tdwithin_tgeo_tgeo`
    fn temporal_within_distance(
        &self,
        other: &impl Temporal<Enum = Self::Enum>,
        distance: f64,
    ) -> Option<TBool> {
        factory_or_none::<TBool>(unsafe {
            meos_call!(meos_sys::tdwithin_tgeo_tgeo(
                self.inner(),
                other.inner(),
                distance,
                true
            ))
        })
    }

    /// Returns a new temporal boolean indicating whether the temporal point is within `distance` of `geometry`.
    ///
    /// # Arguments
    ///
    /// * `geometry` - An object to check the distance to.
    /// * `distance` - The distance to check in units of the spatial reference system.
    ///
    /// # Returns
    ///
    /// A new `TBool` indicating whether the temporal point is within `distance` of `geometry`.
    ///
    /// # MEOS Functions
    ///
    /// * `tdwithin_tgeo_geo`, `tdwithin_tgeo_tgeo`
    fn temporal_within_distance_of_geometry(&self, geometry: &Geometry, distance: f64) -> TBool {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        factory::<TBool>(unsafe {
            meos_call!(meos_sys::tdwithin_tgeo_geo(self.inner(), geo.as_ptr(), distance, true))
        })
    }

    /// Returns a new temporal boolean indicating whether the temporal point intersects `geometry`.
    ///
    /// # Arguments
    ///
    /// * `geometry` - An object to check for intersection with.
    ///
    /// # Returns
    ///
    /// A new `TBool` indicating whether the temporal point intersects `geometry`.
    ///
    /// # MEOS Functions
    ///
    /// * `tintersects_tgeo_geo`
    #[deprecated(note = "use `t_intersects`")]
    fn temporal_intersects_geometry(&self, geometry: &Geometry) -> TBool {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        factory::<TBool>(unsafe {
            meos_call!(meos_sys::tintersects_tgeo_geo(self.inner(), geo.as_ptr()))
        })
    }

    /// Returns a new temporal boolean indicating whether the temporal point touches `other`.
    ///
    /// # Arguments
    ///
    /// * `other` - An object to check for touching with.
    ///
    /// # Returns
    ///
    /// A new `TBool` indicating whether the temporal point touches `other`.
    ///
    /// # MEOS Functions
    ///
    /// * `ttouches_tgeo_geo`
    #[deprecated(note = "use `t_touches`")]
    fn temporal_touches_geometry(&self, geometry: &Geometry) -> TBool {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        factory::<TBool>(unsafe {
            meos_call!(meos_sys::ttouches_tgeo_geo(self.inner(), geo.as_ptr()))
        })
    }

    /// Returns the temporal distance between the temporal point and `other`.
    ///
    /// # Arguments
    ///
    /// * `other` - An object to check the distance to.
    ///
    /// # Returns
    ///
    /// A new `TFloat` indicating the temporal distance between the temporal point and `other`, or
    /// `None` if they share no time.
    ///
    /// # MEOS Functions
    ///
    /// * `distance_tgeo_point`, `distance_tgeo_tgeo`
    #[deprecated(note = "use `t_distance`")]
    fn distance(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<TFloat> {
        factory_or_none::<TFloat>(unsafe {
            meos_call!(meos_sys::tdistance_tgeo_tgeo(self.inner(), other.inner(), true))
        })
    }

    /// Returns the temporal distance between the temporal point and `geometry`.
    ///
    /// # Arguments
    ///
    /// * `geometry` - An object to check the distance to.
    ///
    /// # Returns
    ///
    /// A new `TFloat` indicating the temporal distance between the temporal point and `geometry`.
    ///
    /// # MEOS Functions
    ///
    /// * `tdistance_tgeo_geo`
    fn distance_to_geometry(&self, geometry: &Geometry) -> TFloat {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        factory::<TFloat>(unsafe {
            meos_call!(meos_sys::tdistance_tgeo_geo(
                self.inner(),
                geo.as_ptr(),
                true
            ))
        })
    }

    /// Returns the nearest approach distance between the temporal point and `other`.
    ///
    /// # Arguments
    ///
    /// * `other` - An object to check the nearest approach distance to.
    ///
    /// # Returns
    ///
    /// A `f64` indicating the nearest approach distance between the temporal point and `other`, or
    /// `None` if they share no time.
    ///
    /// # MEOS Functions
    ///
    /// * `nad_tgeo_geo`, `nad_tgeo_stbox`, `nad_tgeo_tgeo`
    #[deprecated(note = "use `nad`")]
    fn nearest_approach_distance(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<f64> {
        // MEOS answers no distance when they share no time
        let distance =
            unsafe { meos_call!(meos_sys::nad_tgeo_tgeo(self.inner(), other.inner(), true)) };
        (!meos_sys::no_answer::nad_tgeo_tgeo(distance)).then_some(distance)
    }

    /// Returns the nearest approach distance between the temporal point and `other`.
    ///
    /// # Arguments
    ///
    /// * `geometry` - An object to check the nearest approach distance to.
    ///
    /// # Returns
    ///
    /// A `f64` indicating the nearest approach distance between the temporal point and `geometry`.
    ///
    /// # MEOS Functions
    ///
    /// * `nad_tgeo_geo`, `nad_tgeo_stbox`, `nad_tgeo_tgeo`
    #[deprecated(note = "use `nad`")]
    fn nearest_approach_distance_to_geometry(&self, geometry: &Geometry) -> f64 {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        unsafe { meos_call!(meos_sys::nad_tgeo_geo(self.inner(), geo.as_ptr(), true)) }
    }

    /// Returns the nearest approach instant between the temporal point and `other`.
    ///
    /// # Arguments
    ///
    /// * `other` - An object to check the nearest approach instant to.
    ///
    /// # Returns
    ///
    /// A new temporal instant indicating the nearest approach instant between the temporal point
    /// and `other`, or `None` if they share no time.
    ///
    /// # MEOS Functions
    ///
    /// * `nai_tgeo_geo`, `nai_tgeo_tgeo`
    #[deprecated(note = "use `nai`")]
    fn nearest_approach_instant(
        &self,
        other: &impl Temporal<Enum = Self::Enum>,
    ) -> Option<Self::TI> {
        let instant =
            unsafe { meos_call!(meos_sys::nai_tgeo_tgeo(self.inner(), other.inner(), true)) };
        factory_or_none::<Self::TI>(instant.cast())
    }

    /// Returns the nearest approach instant between the temporal point and `other`.
    ///
    /// # Arguments
    ///
    /// * `other` - An object to check the nearest approach instant to.
    ///
    /// # Returns
    ///
    /// A new temporal instant indicating the nearest approach instant between the temporal point and `other`.
    ///
    /// # MEOS Functions
    ///
    /// * `nai_tgeo_geo`
    #[deprecated(note = "use `nai`")]
    fn nearest_approach_instant_to_geometry(&self, geometry: &Geometry) -> Self::TI {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        Self::TI::from_inner(unsafe { meos_call!(meos_sys::nai_tgeo_geo(self.inner(), geo.as_ptr(), true)) })
    }

    /// Returns the shortest line between the temporal point and `other`.
    ///
    /// # Arguments
    ///
    /// * `other` - An object to check the shortest line to.
    ///
    /// # Returns
    ///
    /// A new `BaseGeometry` indicating the shortest line between the temporal point and `other`, or
    /// `None` if they share no time.
    ///
    /// # MEOS Functions
    ///
    /// * `shortestline_tgeo_geo`, `shortestline_tgeo_tgeo`
    fn shortest_line(
        &self,
        other: &impl Temporal<Enum = Self::Enum>,
    ) -> Result<Option<Geometry>, geos::Error> {
        let gs = unsafe {
            meos_call!(meos_sys::shortestline_tgeo_tgeo(
                self.inner(),
                other.inner(),
                true
            ))
        };
        if gs.is_null() {
            return Ok(None);
        }
        take_geometry(gs).map(Some)
    }

    /// Returns the shortest line between the temporal point and `other`.
    ///
    /// # Arguments
    ///
    /// * `other` - An object to check the shortest line to.
    ///
    /// # Returns
    ///
    /// A new `BaseGeometry` indicating the shortest line between the temporal point and `other`.
    ///
    /// # MEOS Functions
    ///
    /// * `shortestline_tgeo_geo`, `shortestline_tgeo_tgeo`
    fn shortest_line_to_geometry(&self, geometry: &Geometry) -> Result<Geometry, geos::Error> {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        let gs = unsafe { meos_call!(meos_sys::shortestline_tgeo_geo(self.inner(), geo.as_ptr(), true)) };
        take_geometry(gs)
    }

    // /// Split the temporal point into segments following the tiling of the bounding box.
    // ///
    // /// # Arguments
    // ///
    // /// * `size` - The size of the spatial tiles. If `self` has a spatial dimension and this argument is not provided, the tiling will be only temporal.
    // /// * `duration` - The duration of the temporal tiles. If `self` has a time dimension and this argument is not provided, the tiling will be only spatial.
    // /// * `origin` - The origin of the spatial tiling. If not provided, the origin will be (0, 0, 0).
    // /// * `start` - The start time of the temporal tiling. If not provided, the start time used by default is Monday, January 3, 2000.
    // /// * `remove_empty` - If True, remove the tiles that are empty.
    // ///
    // /// # Returns
    // ///
    // /// A list of `TPoint` objects.
    // ///
    // /// # See Also
    // ///
    // /// `STBox::tile`
    // fn tile(
    //     &self,
    //     size: f64,
    //     duration: Option<&str>,
    //     origin: Option<&impl Geometry>,
    //     start: Option<&str>,
    //     remove_empty: bool,
    // ) -> Vec<Self::Enum> {
    //     let bbox = STBox::from_tpoint(self);
    //     let tiles = bbox.tile(size, duration, origin, start);
    //     if remove_empty {
    //         tiles.iter().filter_map(|tile| self.at(tile)).collect()
    //     } else {
    //         tiles.iter().map(|tile| self.at(tile)).collect()
    //     }
    // }

    // /// Splits `self` into fragments with respect to space buckets.
    // ///
    // /// # Arguments
    // ///
    // /// * `xsize` - Size of the x dimension.
    // /// * `ysize` - Size of the y dimension.
    // /// * `zsize` - Size of the z dimension.
    // /// * `origin` - The origin of the spatial tiling. If not provided, the origin will be (0, 0, 0).
    // /// * `bitmatrix` - If True, use a bitmatrix to speed up the process.
    // /// * `include_border` - If True, include the upper border in the box.
    // ///
    // /// # Returns
    // ///
    // /// A list of temporal points.
    // ///
    // /// # MEOS Functions
    // ///
    // /// * `tpoint_value_split`
    // fn space_split(
    //     &self,
    //     xsize: f64,
    //     ysize: Option<f64>,
    //     zsize: Option<f64>,
    //     origin: Option<&impl Geometry>,
    //     bitmatrix: bool,
    //     include_border: bool,
    // ) -> Vec<Temporal> {
    //     let ysz = ysize.unwrap_or(xsize);
    //     let zsz = zsize.unwrap_or(xsize);
    //     let gs = match origin {
    //         Some(geo) => geo_to_gserialized(geo, self.is_geog_point()),
    //         None => {
    //             if self.is_geog_point() {
    //                 pgis_geography_in("Point(0 0 0)", -1)
    //             } else {
    //                 pgis_geometry_in("Point(0 0 0)", -1)
    //             }
    //         }
    //     };
    //     let (fragments, values, count) =
    //         tpoint_space_split(self.inner(), xsize, ysz, zsz, gs, bitmatrix, include_border);
    //     (0..count).map(|i| Temporal::new(fragments[i])).collect()
    // }

    // ------------------------- Ever/Always spatial relations -----------------

    /// Returns true if `self` is ever spatially equal to `geometry`. MEOS: `ever_eq_tgeo_geo`
    #[deprecated(note = "use `e_equal`")]
    fn ever_eq_geometry(&self, geometry: &Geometry) -> bool {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        unsafe { meos_call!(meos_sys::ever_eq_tgeo_geo(self.inner(), geo.as_ptr())) == 1 }
    }

    /// Returns true if `self` is ever spatially not equal to `geometry`. MEOS: `ever_ne_tgeo_geo`
    #[deprecated(note = "use `e_not_equal`")]
    fn ever_ne_geometry(&self, geometry: &Geometry) -> bool {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        unsafe { meos_call!(meos_sys::ever_ne_tgeo_geo(self.inner(), geo.as_ptr())) == 1 }
    }

    /// Returns true if `self` is always spatially equal to `geometry`. MEOS: `always_eq_tgeo_geo`
    #[deprecated(note = "use `a_equal`")]
    fn always_eq_geometry(&self, geometry: &Geometry) -> bool {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        unsafe { meos_call!(meos_sys::always_eq_tgeo_geo(self.inner(), geo.as_ptr())) == 1 }
    }

    /// Returns true if `self` is always spatially not equal to `geometry`. MEOS: `always_ne_tgeo_geo`
    #[deprecated(note = "use `a_not_equal`")]
    fn always_ne_geometry(&self, geometry: &Geometry) -> bool {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        unsafe { meos_call!(meos_sys::always_ne_tgeo_geo(self.inner(), geo.as_ptr())) == 1 }
    }

    /// Returns true if `self` ever contains `geometry`. MEOS: `econtains_tgeo_geo`
    #[deprecated(note = "use `e_contains`")]
    fn ever_contains_geometry(&self, geometry: &Geometry) -> bool {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        unsafe { meos_call!(meos_sys::econtains_tgeo_geo(self.inner(), geo.as_ptr())) == 1 }
    }

    /// Returns whether `self` ever contains `other`, or `None` if they share no time. MEOS:
    /// `econtains_tgeo_tgeo`
    fn ever_contains(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<bool> {
        let result =
            unsafe { meos_call!(meos_sys::econtains_tgeo_tgeo(self.inner(), other.inner())) };
        if meos_sys::no_answer::econtains_tgeo_tgeo(result) {
            None
        } else {
            Some(result == 1)
        }
    }

    /// Returns true if `self` ever covers `geometry`. MEOS: `ecovers_tgeo_geo`
    #[deprecated(note = "use `e_covers`")]
    fn ever_covers_geometry(&self, geometry: &Geometry) -> bool {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        unsafe { meos_call!(meos_sys::ecovers_tgeo_geo(self.inner(), geo.as_ptr())) == 1 }
    }

    /// Returns whether `self` ever covers `other`, or `None` if they share no time. MEOS:
    /// `ecovers_tgeo_tgeo`
    fn ever_covers(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<bool> {
        let result =
            unsafe { meos_call!(meos_sys::ecovers_tgeo_tgeo(self.inner(), other.inner())) };
        if meos_sys::no_answer::ecovers_tgeo_tgeo(result) {
            None
        } else {
            Some(result == 1)
        }
    }

    /// Returns true if `self` is ever disjoint from `geometry`. MEOS: `edisjoint_tgeo_geo`
    #[deprecated(note = "use `e_disjoint`")]
    fn ever_disjoint_geometry(&self, geometry: &Geometry) -> bool {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        unsafe { meos_call!(meos_sys::edisjoint_tgeo_geo(self.inner(), geo.as_ptr())) == 1 }
    }

    /// Returns true if `self` ever intersects `geometry`. MEOS: `eintersects_tgeo_geo`
    #[deprecated(note = "use `e_intersects`")]
    fn ever_intersects_geometry(&self, geometry: &Geometry) -> bool {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        unsafe { meos_call!(meos_sys::eintersects_tgeo_geo(self.inner(), geo.as_ptr())) == 1 }
    }

    /// Returns whether `self` ever intersects `other`, or `None` if they share no time. MEOS:
    /// `eintersects_tgeo_tgeo`
    fn ever_intersects(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<bool> {
        let result =
            unsafe { meos_call!(meos_sys::eintersects_tgeo_tgeo(self.inner(), other.inner())) };
        if meos_sys::no_answer::eintersects_tgeo_tgeo(result) {
            None
        } else {
            Some(result == 1)
        }
    }

    /// Returns true if `self` ever touches `geometry`. MEOS: `etouches_tgeo_geo`
    fn ever_touches_geometry(&self, geometry: &Geometry) -> bool {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        unsafe { meos_call!(meos_sys::etouches_tgeo_geo(self.inner(), geo.as_ptr())) == 1 }
    }

    /// Returns whether `self` ever touches `other`, or `None` if they share no time. MEOS:
    /// `etouches_tgeo_tgeo`
    fn ever_touches(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<bool> {
        let result =
            unsafe { meos_call!(meos_sys::etouches_tgeo_tgeo(self.inner(), other.inner())) };
        if meos_sys::no_answer::etouches_tgeo_tgeo(result) {
            None
        } else {
            Some(result == 1)
        }
    }

    /// Returns true if `self` is ever within `dist` of `geometry`. MEOS: `edwithin_tgeo_geo`
    fn ever_within_distance_of_geometry(&self, geometry: &Geometry, dist: f64) -> bool {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        unsafe { meos_call!(meos_sys::edwithin_tgeo_geo(self.inner(), geo.as_ptr(), dist, true)) == 1 }
    }

    /// Returns whether `self` is ever within `dist` of `other`, or `None` if they share no time.
    /// MEOS: `edwithin_tgeo_tgeo`
    fn ever_within_distance(
        &self,
        other: &impl Temporal<Enum = Self::Enum>,
        dist: f64,
    ) -> Option<bool> {
        let result = unsafe {
            meos_call!(meos_sys::edwithin_tgeo_tgeo(
                self.inner(),
                other.inner(),
                dist,
                true
            ))
        };
        if meos_sys::no_answer::edwithin_tgeo_tgeo(result) {
            None
        } else {
            Some(result == 1)
        }
    }

    /// Returns true if `self` always contains `geometry`. MEOS: `acontains_tgeo_geo`
    #[deprecated(note = "use `a_contains`")]
    fn always_contains_geometry(&self, geometry: &Geometry) -> bool {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        unsafe { meos_call!(meos_sys::acontains_tgeo_geo(self.inner(), geo.as_ptr())) == 1 }
    }

    /// Returns whether `self` always contains `other`, or `None` if they share no time. MEOS:
    /// `acontains_tgeo_tgeo`
    fn always_contains(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<bool> {
        let result =
            unsafe { meos_call!(meos_sys::acontains_tgeo_tgeo(self.inner(), other.inner())) };
        if meos_sys::no_answer::acontains_tgeo_tgeo(result) {
            None
        } else {
            Some(result == 1)
        }
    }

    /// Returns true if `self` always intersects `geometry`. MEOS: `aintersects_tgeo_geo`
    #[deprecated(note = "use `a_intersects`")]
    fn always_intersects_geometry(&self, geometry: &Geometry) -> bool {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        unsafe { meos_call!(meos_sys::aintersects_tgeo_geo(self.inner(), geo.as_ptr())) == 1 }
    }

    /// Returns whether `self` always intersects `other`, or `None` if they share no time. MEOS:
    /// `aintersects_tgeo_tgeo`
    fn always_intersects(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<bool> {
        let result =
            unsafe { meos_call!(meos_sys::aintersects_tgeo_tgeo(self.inner(), other.inner())) };
        if meos_sys::no_answer::aintersects_tgeo_tgeo(result) {
            None
        } else {
            Some(result == 1)
        }
    }

    /// Returns true if `self` always touches `geometry`. MEOS: `atouches_tgeo_geo`
    fn always_touches_geometry(&self, geometry: &Geometry) -> bool {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        unsafe { meos_call!(meos_sys::atouches_tgeo_geo(self.inner(), geo.as_ptr())) == 1 }
    }

    /// Returns whether `self` always touches `other`, or `None` if they share no time. MEOS:
    /// `atouches_tgeo_tgeo`
    fn always_touches(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<bool> {
        let result =
            unsafe { meos_call!(meos_sys::atouches_tgeo_tgeo(self.inner(), other.inner())) };
        if meos_sys::no_answer::atouches_tgeo_tgeo(result) {
            None
        } else {
            Some(result == 1)
        }
    }

    /// Returns true if `self` is always within `dist` of `geometry`. MEOS: `adwithin_tgeo_geo`
    fn always_within_distance_of_geometry(&self, geometry: &Geometry, dist: f64) -> bool {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        unsafe { meos_call!(meos_sys::adwithin_tgeo_geo(self.inner(), geo.as_ptr(), dist, true)) == 1 }
    }

    /// Returns whether `self` is always within `dist` of `other`, or `None` if they share no time.
    /// MEOS: `adwithin_tgeo_tgeo`
    fn always_within_distance(
        &self,
        other: &impl Temporal<Enum = Self::Enum>,
        dist: f64,
    ) -> Option<bool> {
        let result = unsafe {
            meos_call!(meos_sys::adwithin_tgeo_tgeo(
                self.inner(),
                other.inner(),
                dist,
                true
            ))
        };
        if meos_sys::no_answer::adwithin_tgeo_tgeo(result) {
            None
        } else {
            Some(result == 1)
        }
    }

    // ------------------------- Geometry restrictions -------------------------

    /// Returns the portion of `self` whose trajectory intersects `geometry`. MEOS: `tgeo_at_geom`
    fn at_geom(&self, geometry: &Geometry) -> Option<Self::Enum> {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        let result = unsafe { meos_call!(meos_sys::tgeo_at_geom(self.inner(), geo.as_ptr())) };
        if result.is_null() {
            None
        } else {
            Some(factory::<Self::Enum>(result))
        }
    }

    /// Returns the portion of `self` whose trajectory does not intersect `geometry`. MEOS: `tgeo_minus_geom`
    fn minus_geom(&self, geometry: &Geometry) -> Option<Self::Enum> {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        let result = unsafe { meos_call!(meos_sys::tgeo_minus_geom(self.inner(), geo.as_ptr())) };
        if result.is_null() {
            None
        } else {
            Some(factory::<Self::Enum>(result))
        }
    }

    /// Returns the portions of `self` that intersect any of `geometries`. MEOS: `tgeo_at_geom`
    #[allow(deprecated)]
    fn at_geometries(&self, geometries: &[Geometry]) -> Option<Self::Enum> {
        let mut union = geometries.iter().try_fold(None::<Geometry>, |acc, g| {
            let next = match acc {
                None => Geometry::new_from_wkt(&g.to_wkt().unwrap()).unwrap(),
                Some(a) => a.union(g).ok()?,
            };
            Some(Some(next))
        })??;
        // WKT carries no SRID, so the copy above loses it.
        union.set_srid(geometries[0].get_srid().unwrap_or_default());
        self.at_geom(&union)
    }

    /// Returns the portions of `self` that do not intersect any of `geometries`. MEOS: `tgeo_minus_geom`
    fn minus_geometries(&self, geometries: &[Geometry]) -> Option<Self::Enum> {
        // Each step's result replaces the last one, which its value frees.
        let mut result =
            factory::<Self::Enum>(unsafe { meos_call!(meos_sys::temporal_copy(self.inner())) });
        for g in geometries {
            let geo = to_gserialized(g, Self::GEODETIC);
            let next =
                unsafe { meos_call!(meos_sys::tgeo_minus_geom(result.inner(), geo.as_ptr())) };
            if next.is_null() {
                return None;
            }
            result = factory::<Self::Enum>(next);
        }
        Some(result)
    }

    /// Returns the portion of `self` within `stbox`. MEOS: `tgeo_at_stbox`
    fn at_stbox(&self, stbox: &STBox, border_inc: bool) -> Option<Self::Enum> {
        let result = unsafe { meos_call!(meos_sys::tgeo_at_stbox(self.inner(), stbox.inner(), border_inc)) };
        if result.is_null() {
            None
        } else {
            Some(factory::<Self::Enum>(result))
        }
    }

    /// Returns the portion of `self` outside `stbox`. MEOS: `tgeo_minus_stbox`
    fn minus_stbox(&self, stbox: &STBox, border_inc: bool) -> Option<Self::Enum> {
        let result = unsafe { meos_call!(meos_sys::tgeo_minus_stbox(self.inner(), stbox.inner(), border_inc)) };
        if result.is_null() {
            None
        } else {
            Some(factory::<Self::Enum>(result))
        }
    }

    // ------------------------- Spatial aggregates ----------------------------

    /// Returns the centroid of `self` as a temporal point: at each instant, the centroid of the
    /// value at that instant. For the centroid of the whole trajectory weighted by time, see
    /// `time_weighted_centroid`. MEOS: `tgeo_centroid`
    fn centroid(&self) -> Self::TPointType {
        factory::<Self::TPointType>(unsafe {
            meos_call!(meos_sys::tgeo_centroid(self.inner(), true))
        })
    }

    /// Returns the convex hull of the trajectory of `self`. MEOS: `tgeo_convex_hull`
    fn convex_hull(&self) -> Result<Geometry, geos::Error> {
        take_geometry(unsafe { meos_call!(meos_sys::tgeo_convex_hull(self.inner())) })
    }

    /// Returns the area traversed by `self`. Only valid for polygon temporal types. MEOS: `tgeo_traversed_area`
    fn traversed_area(&self, unary_union: bool) -> Option<Result<Geometry, geos::Error>> {
        let gs = unsafe { meos_call!(meos_sys::tgeo_traversed_area(self.inner(), unary_union)) };
        if gs.is_null() {
            None
        } else {
            Some(take_geometry(gs))
        }
    }

    /// Returns the nearest approach distance between `self` and `stbox`. MEOS: `nad_tgeo_stbox`
    #[deprecated(note = "use `nad`")]
    fn nearest_approach_distance_to_stbox(&self, stbox: &STBox) -> f64 {
        unsafe { meos_call!(meos_sys::nad_tgeo_stbox(self.inner(), stbox.inner(), true)) }
    }

    /// Returns the nth geometry value of `self` (1-based). MEOS: `tgeo_value_n`
    fn value_n(&self, n: usize) -> Result<Option<Geometry>, geos::Error> {
        let mut result: *mut meos_sys::GSERIALIZED = ptr::null_mut();
        let found =
            unsafe { meos_call!(meos_sys::tgeo_value_n(self.inner(), n as i32, ptr::addr_of_mut!(result))) };
        if found {
            take_geometry(result).map(Some)
        } else {
            Ok(None)
        }
    }

    /// Returns a `TBool` indicating whether `self` temporally contains `geometry`. MEOS: `tcontains_tgeo_geo`
    #[deprecated(note = "use `t_contains`")]
    fn temporal_contains_geometry(&self, geometry: &Geometry) -> TBool {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        factory::<TBool>(unsafe {
            meos_call!(meos_sys::tcontains_tgeo_geo(self.inner(), geo.as_ptr()))
        })
    }

    /// Returns a `TBool` indicating whether `self` temporally contains `other`, or `None` if they
    /// share no time. MEOS: `tcontains_tgeo_tgeo`
    fn temporal_contains(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<TBool> {
        factory_or_none::<TBool>(unsafe {
            meos_call!(meos_sys::tcontains_tgeo_tgeo(self.inner(), other.inner()))
        })
    }

    /// Returns a `TBool` indicating whether `self` temporally covers `geometry`. MEOS: `tcovers_tgeo_geo`
    #[deprecated(note = "use `t_covers`")]
    fn temporal_covers_geometry(&self, geometry: &Geometry) -> TBool {
        let geo = to_gserialized(geometry, Self::GEODETIC);
        factory::<TBool>(unsafe {
            meos_call!(meos_sys::tcovers_tgeo_geo(self.inner(), geo.as_ptr()))
        })
    }

    /// Returns a `TBool` indicating whether `self` temporally covers `other`, or `None` if they
    /// share no time. MEOS: `tcovers_tgeo_tgeo`
    fn temporal_covers(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<TBool> {
        factory_or_none::<TBool>(unsafe {
            meos_call!(meos_sys::tcovers_tgeo_tgeo(self.inner(), other.inner()))
        })
    }

    /// Returns a `TBool` indicating whether `self` is temporally disjoint from `other`, or `None`
    /// if they share no time. MEOS: `tdisjoint_tgeo_tgeo`
    fn temporal_disjoint(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<TBool> {
        factory_or_none::<TBool>(unsafe {
            meos_call!(meos_sys::tdisjoint_tgeo_tgeo(self.inner(), other.inner()))
        })
    }

    /// Returns a `TBool` indicating whether `self` temporally touches `other`, or `None` if they
    /// share no time. MEOS: `ttouches_tgeo_tgeo`
    fn temporal_touches(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<TBool> {
        factory_or_none::<TBool>(unsafe {
            meos_call!(meos_sys::ttouches_tgeo_tgeo(self.inner(), other.inner()))
        })
    }

    // ------------------------- Splits and Subtypes ---------------------------

    // /// Splits `self` into fragments with respect to space and tstzspan buckets.
    // ///
    // /// # Arguments
    // ///
    // /// * `xsize` - Size of the x dimension.
    // /// * `duration` - Duration of the tstzspan buckets.
    // /// * `ysize` - Size of the y dimension.
    // /// * `zsize` - Size of the z dimension.
    // /// * `origin` - The origin of the spatial tiling. If not provided, the origin will be (0, 0, 0).
    // /// * `time_start` - Start time of the first tstzspan bucket. If None, the start time used by default is Monday, January 3, 2000.
    // /// * `bitmatrix` - If True, use a bitmatrix to speed up the process.
    // /// * `include_border` - If True, include the upper border in the box.
    // ///
    // /// # Returns
    // ///
    // /// A list of temporal floats.
    // ///
    // /// # MEOS Functions
    // ///
    // /// * `tfloat_value_time_split`
    // fn space_time_split(
    //     &self,
    //     xsize: f64,
    //     duration: &str,
    //     ysize: Option<f64>,
    //     zsize: Option<f64>,
    //     origin: Option<&impl Geometry>,
    //     time_start: Option<&str>,
    //     bitmatrix: bool,
    //     include_border: bool,
    // ) -> Vec<Temporal> {
    //     let ysz = ysize.unwrap_or(xsize);
    //     let zsz = zsize.unwrap_or(xsize);
    //     let dt = pg_interval_in(duration, -1);
    //     let gs = match origin {
    //         Some(geo) => geo_to_gserialized(geo, self.is_geog_point()),
    //         None => {
    //             if self.is_geog_point() {
    //                 pgis_geography_in("Point(0 0 0)", -1)
    //             } else {
    //                 pgis_geometry_in("Point(0 0 0)", -1)
    //             }
    //         }
    //     };
    //     let st = match time_start {
    //         Some(start) => pg_timestamptz_in(start, -1),
    //         None => pg_timestamptz_in("2000-01-03", -1),
    //     };
    //     let (fragments, points, times, count) = tpoint_space_time_split(
    //         self.inner(),
    //         xsize,
    //         ysz,
    //         zsz,
    //         dt,
    //         gs,
    //         st,
    //         bitmatrix,
    //         include_border,
    //     );
    //     (0..count).map(|i| Temporal::new(fragments[i])).collect()
    // }
}

macro_rules! impl_tpoint_traits {
    ($type:ty, $temporal_type:ident, $geodetic:expr, $tpoint:ty, $enum_prefix:ident) => {
        paste::paste! {
            impl TGeoTrait for $type {
                type TPointType = $tpoint;
                const GEODETIC: bool = $geodetic;
            }
            impl Collection for $type {
                impl_collection!(tspatial, Geometry);
                fn contains(&self, element: &Self::Type) -> bool {
                    let geo = to_gserialized(element, Self::GEODETIC);
                    let stbox = STBox::from_inner(unsafe { meos_call!(meos_sys::geo_to_stbox(geo.as_ptr())) });
                    unsafe { meos_call!(meos_sys::contains_tspatial_stbox(self.inner(), stbox.inner())) }
                }
            }

            impl_simple_traits_for_temporal!($type, with_drop);
            impl core::fmt::Debug for $type {
                fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                    f.write_str(&self.as_wkt(5))
                }
            }
            impl SimplifiableTemporal for $type {}

            impl From<$type> for [<$enum_prefix>] {
                fn from(value: $type) -> Self {
                    Self::$temporal_type(value)
                }
            }

            impl Temporal for $type {
                type TI = [<$enum_prefix Instant>];
                type TS = [<$enum_prefix Sequence>];
                type TSS = [<$enum_prefix SequenceSet>];
                type TBB = STBox;
                type Enum = [<$enum_prefix>];

                impl_always_and_ever_value_equality_functions!(geo, |geometry: &Geometry| to_gserialized(geometry, Self::GEODETIC));
                fn from_inner_as_temporal(inner: *mut meos_sys::Temporal) -> Self {
                    Self {
                        #[allow(clippy::cast_ptr_alignment)]
                        _inner: ptr::NonNull::new(inner.cast::<meos_sys::[<T $temporal_type>]>()).expect("Null pointers not allowed"),
                    }
                }

                fn inner(&self) -> *const meos_sys::Temporal {
                    self._inner.as_ptr() as *const meos_sys::Temporal
                }

                fn bounding_box(&self) -> Self::TBB {
                    STBox::from_inner(unsafe { meos_call!(meos_sys::tspatial_to_stbox(self.inner())) })
                }

                fn values(&self) -> Vec<Self::Type> {
                    let mut count = 0;
                    unsafe {
                        let values = meos_call!(meos_sys::tgeo_values(self.inner(), ptr::addr_of_mut!(count)));
                        if values.is_null() {
                            return Vec::new();
                        }
                        // The values are copies, each freed as it is read, in an array freed after.
                        let array = crate::utils::Owned::new(values);
                        std::slice::from_raw_parts(array.as_ptr(), count as usize)
                            .iter()
                            .map(|&gs| take_geometry(gs))
                            .map(Result::unwrap)
                            .collect()
                    }
                }

                fn start_value(&self) -> Self::Type {
                    take_geometry(unsafe { meos_call!(meos_sys::tgeo_start_value(self.inner())) }).unwrap()
                }

                fn end_value(&self) -> Self::Type {
                    take_geometry(unsafe { meos_call!(meos_sys::tgeo_end_value(self.inner())) }).unwrap()
                }

                fn value_at_timestamp<Tz: TimeZone>(
                    &self,
                    timestamp: DateTime<Tz>,
                ) -> Option<Self::Type> {
                    let mut result: mem::MaybeUninit<*mut meos_sys::GSERIALIZED> = mem::MaybeUninit::uninit();
                    unsafe {
                        let success = meos_call!(meos_sys::tgeo_value_at_timestamptz(
                            self.inner(),
                            to_meos_timestamp(&timestamp),
                            true,
                            result.as_mut_ptr(),
                        ));
                        if success {
                            Some(take_geometry(result.assume_init()).unwrap())
                        } else {
                            None
                        }
                    }
                }

                fn at_value(&self, value: &Self::Type) -> Option<Self::Enum> {
                    let result = unsafe { meos_call!(meos_sys::tgeo_at_value(self.inner(), to_gserialized(value, Self::GEODETIC).as_ptr())) };
                    if !result.is_null() { Some(factory::<Self::Enum>(result)) } else { None }
                }
                fn at_values(&self, values: &[Self::Type]) -> Option<Self::Enum> {
                    unsafe {
                        let set = if $geodetic { create_geogset(values) } else { create_geomset(values) };
                        let result = meos_call!(meos_sys::temporal_at_values(self.inner(), set.as_ptr()));
                        if !result.is_null() { Some(factory::<Self::Enum>(result)) } else { None }
                    }
                }
                fn minus_value(&self, value: &Self::Type) -> Option<Self::Enum> {
                    crate::factory_or_none::<Self::Enum>(unsafe {
                        meos_call!(meos_sys::tgeo_minus_value(self.inner(), to_gserialized(value, Self::GEODETIC).as_ptr()))
                    })
                }
                fn minus_values(&self, values: &[Self::Type]) -> Option<Self::Enum> {
                    crate::factory_or_none::<Self::Enum>(unsafe {
                        let set = if $geodetic { create_geogset(values) } else { create_geomset(values) };
                        meos_call!(meos_sys::temporal_minus_values(self.inner(), set.as_ptr()))
                    })
                }

                fn temporal_eq_value(&self, value: &Self::Type) -> TBool {
                    factory::<TBool>(unsafe {
                        meos_call!(meos_sys::teq_tgeo_geo(self.inner(), to_gserialized(value, Self::GEODETIC).as_ptr()))
                    })
                }

                fn temporal_ne_value(&self, value: &Self::Type) -> TBool {
                    factory::<TBool>(unsafe {
                        meos_call!(meos_sys::tne_tgeo_geo(self.inner(), to_gserialized(value, Self::GEODETIC).as_ptr()))
                    })
                }
            }
        }
    };
}

pub(super) use impl_tpoint_traits;

/// Generates all concrete structs, enum, and trait impls for a geo temporal type.
///
/// Parameters:
/// - `$prefix`:      e.g. `TGeomPoint`, `TGeometry`
/// - `$geodetic`:    `true` / `false`
/// - `$tpoint`:      the temporal point type of its centroid, `TGeomPoint` or `TGeogPoint`
/// - `$inst_make`:   C function to create an instant, e.g. `tpointinst_make` or `tgeoinst_make`
/// - `$in_fn`:       C parse function, e.g. `tgeompoint_in`
/// - `$mfjson_fn`:   C mfjson function, e.g. `tgeompoint_from_mfjson`
macro_rules! impl_tgeo_type {
    ($prefix:ident, $geodetic:expr, $tpoint:ty, $inst_make:ident, $in_fn:ident, $mfjson_fn:ident) => {
        paste::paste! {
            pub struct [<$prefix Instant>] {
                _inner: ptr::NonNull<meos_sys::TInstant>,
            }
            impl_tpoint_traits!([<$prefix Instant>], Instant, $geodetic, $tpoint, $prefix);
            impl TInstant for [<$prefix Instant>] {
                fn from_inner(inner: *mut meos_sys::TInstant) -> Self {
                    Self { _inner: ptr::NonNull::new(inner).expect("Null pointers not allowed") }
                }
                fn inner_as_tinstant(&self) -> *const meos_sys::TInstant { self._inner.as_ptr() }
                fn from_value_and_timestamp<Tz: TimeZone>(value: Self::Type, timestamp: DateTime<Tz>) -> Self {
                    Self::from_inner(unsafe {
                        meos_call!(meos_sys::$inst_make(to_gserialized(&value, Self::GEODETIC).as_ptr(), to_meos_timestamp(&timestamp)))
                    })
                }
            }
            impl<Tz: TimeZone> From<(Geometry, DateTime<Tz>)> for [<$prefix Instant>] {
                #[allow(deprecated)]
                fn from((value, timestamp): (Geometry, DateTime<Tz>)) -> Self {
                    Self::from_value_and_timestamp(value, timestamp)
                }
            }

            pub struct [<$prefix Sequence>] {
                _inner: ptr::NonNull<meos_sys::TSequence>,
            }
            impl_tpoint_traits!([<$prefix Sequence>], Sequence, $geodetic, $tpoint, $prefix);
            impl TSequence for [<$prefix Sequence>] {
                fn from_inner(inner: *mut meos_sys::TSequence) -> Self {
                    Self { _inner: ptr::NonNull::new(inner).expect("Null pointers not allowed") }
                }
                fn inner_mut_as_tsequence(&self) -> *mut meos_sys::TSequence { self._inner.as_ptr() }
            }
            impl FromIterator<[<$prefix Instant>]> for [<$prefix Sequence>] {
                fn from_iter<T: IntoIterator<Item = [<$prefix Instant>]>>(iter: T) -> Self {
                    let vec: Vec<_> = iter.into_iter().collect();
                    Self::new(&vec, TInterpolation::Linear)
                }
            }
            impl<'a> FromIterator<&'a [<$prefix Instant>]> for [<$prefix Sequence>] {
                fn from_iter<T: IntoIterator<Item = &'a [<$prefix Instant>]>>(iter: T) -> Self {
                    let vec: Vec<_> = iter.into_iter().collect();
                    Self::new(&vec, TInterpolation::Linear)
                }
            }
            impl<Tz: TimeZone> FromIterator<(Geometry, DateTime<Tz>)> for [<$prefix Sequence>] {
                fn from_iter<T: IntoIterator<Item = (Geometry, DateTime<Tz>)>>(iter: T) -> Self {
                    iter.into_iter().map(Into::<[<$prefix Instant>]>::into).collect()
                }
            }

            pub struct [<$prefix SequenceSet>] {
                _inner: ptr::NonNull<meos_sys::TSequenceSet>,
            }
            impl_tpoint_traits!([<$prefix SequenceSet>], SequenceSet, $geodetic, $tpoint, $prefix);
            impl TSequenceSet for [<$prefix SequenceSet>] {
                fn from_inner(inner: *mut meos_sys::TSequenceSet) -> Self {
                    Self { _inner: ptr::NonNull::new(inner).expect("Null pointers not allowed") }
                }
            }

            #[derive(Debug)]
            pub enum $prefix {
                Instant([<$prefix Instant>]),
                Sequence([<$prefix Sequence>]),
                SequenceSet([<$prefix SequenceSet>]),
            }
            impl TGeoTrait for $prefix {
                type TPointType = $tpoint;
                const GEODETIC: bool = $geodetic;
            }
            impl MeosEnum for $prefix {
                fn from_instant(inner: *mut meos_sys::TInstant) -> Self {
                    Self::Instant([<$prefix Instant>]::from_inner(inner))
                }
                fn from_sequence(inner: *mut meos_sys::TSequence) -> Self {
                    Self::Sequence([<$prefix Sequence>]::from_inner(inner))
                }
                fn from_sequence_set(inner: *mut meos_sys::TSequenceSet) -> Self {
                    Self::SequenceSet([<$prefix SequenceSet>]::from_inner(inner))
                }
                fn from_mfjson(mfjson: &str) -> Result<Self, ParseError> {
                    crate::read_text(mfjson, |text| unsafe { meos_sys::$mfjson_fn(text) }).map(factory::<Self>)
                }
            }
            impl FromStr for $prefix {
                type Err = ParseError;
                fn from_str(s: &str) -> Result<Self, Self::Err> {
                    crate::read_text(s, |text| unsafe { meos_sys::$in_fn(text) }).map(factory::<Self>)
                }
            }
            impl Collection for $prefix {
                impl_collection!(tspatial, Geometry);
                fn contains(&self, element: &Self::Type) -> bool {
                    let geo = to_gserialized(element, Self::GEODETIC);
                    let stbox = STBox::from_inner(unsafe { meos_call!(meos_sys::geo_to_stbox(geo.as_ptr())) });
                    unsafe { meos_call!(meos_sys::contains_tspatial_stbox(self.inner(), stbox.inner())) }
                }
            }
            impl_simple_traits_for_temporal!($prefix);
            impl SimplifiableTemporal for $prefix {}
            impl Temporal for $prefix {
                type TI = [<$prefix Instant>];
                type TS = [<$prefix Sequence>];
                type TSS = [<$prefix SequenceSet>];
                type TBB = STBox;
                type Enum = $prefix;
                impl_always_and_ever_value_equality_functions!(geo, |geometry: &Geometry| to_gserialized(geometry, Self::GEODETIC));
                fn from_inner_as_temporal(inner: *mut meos_sys::Temporal) -> Self { factory::<Self>(inner) }
                fn inner(&self) -> *const meos_sys::Temporal {
                    match self {
                        $prefix::Instant(v) => v.inner(),
                        $prefix::Sequence(v) => v.inner(),
                        $prefix::SequenceSet(v) => v.inner(),
                    }
                }
                fn bounding_box(&self) -> Self::TBB {
                    STBox::from_inner(unsafe { meos_call!(meos_sys::tspatial_to_stbox(self.inner())) })
                }
                fn values(&self) -> Vec<Self::Type> {
                    let mut count = 0;
                    unsafe {
                        let values = meos_call!(meos_sys::tgeo_values(self.inner(), ptr::addr_of_mut!(count)));
                        if values.is_null() {
                            return Vec::new();
                        }
                        // The values are copies, each freed as it is read, in an array freed after.
                        let array = crate::utils::Owned::new(values);
                        std::slice::from_raw_parts(array.as_ptr(), count as usize)
                            .iter().map(|&gs| take_geometry(gs).unwrap()).collect()
                    }
                }
                fn start_value(&self) -> Self::Type {
                    take_geometry(unsafe { meos_call!(meos_sys::tgeo_start_value(self.inner())) }).unwrap()
                }
                fn end_value(&self) -> Self::Type {
                    take_geometry(unsafe { meos_call!(meos_sys::tgeo_end_value(self.inner())) }).unwrap()
                }
                fn value_at_timestamp<Tz: TimeZone>(&self, timestamp: DateTime<Tz>) -> Option<Self::Type> {
                    let mut result: mem::MaybeUninit<*mut meos_sys::GSERIALIZED> = mem::MaybeUninit::uninit();
                    unsafe {
                        let success = meos_call!(meos_sys::tgeo_value_at_timestamptz(self.inner(), to_meos_timestamp(&timestamp), true, result.as_mut_ptr()));
                        if success { Some(take_geometry(result.assume_init()).unwrap()) } else { None }
                    }
                }
                fn at_value(&self, value: &Self::Type) -> Option<Self::Enum> {
                    let result = unsafe { meos_call!(meos_sys::tgeo_at_value(self.inner(), to_gserialized(value, Self::GEODETIC).as_ptr())) };
                    if result.is_null() { None } else { Some(factory::<Self::Enum>(result)) }
                }
                fn at_values(&self, values: &[Self::Type]) -> Option<Self::Enum> {
                    unsafe {
                        let set = if $geodetic { create_geogset(values) } else { create_geomset(values) };
                        let result = meos_call!(meos_sys::temporal_at_values(self.inner(), set.as_ptr()));
                        if result.is_null() { None } else { Some(factory::<Self::Enum>(result)) }
                    }
                }
                fn minus_value(&self, value: &Self::Type) -> Option<Self::Enum> {
                    crate::factory_or_none::<Self::Enum>(unsafe { meos_call!(meos_sys::tgeo_minus_value(self.inner(), to_gserialized(value, Self::GEODETIC).as_ptr())) })
                }
                fn minus_values(&self, values: &[Self::Type]) -> Option<Self::Enum> {
                    crate::factory_or_none::<Self::Enum>(unsafe {
                        let set = if $geodetic { create_geogset(values) } else { create_geomset(values) };
                        meos_call!(meos_sys::temporal_minus_values(self.inner(), set.as_ptr()))
                    })
                }
                fn temporal_eq_value(&self, value: &Self::Type) -> TBool {
                    factory::<TBool>(unsafe { meos_call!(meos_sys::teq_tgeo_geo(self.inner(), to_gserialized(value, Self::GEODETIC).as_ptr())) })
                }
                fn temporal_ne_value(&self, value: &Self::Type) -> TBool {
                    factory::<TBool>(unsafe { meos_call!(meos_sys::tne_tgeo_geo(self.inner(), to_gserialized(value, Self::GEODETIC).as_ptr())) })
                }
            }
        }
    }
}
pub(super) use impl_tgeo_type;

#[cfg(test)]
#[serial_test::serial]
mod tests {
    use super::TGeoTrait;
    use crate::{
        meos_initialize, meos_initialize_timezone, Box as _, Collection, TBool, TFloat, TGeogPoint,
        TGeogPointInstant, TGeography, TGeomPoint, TGeomPointInstant, TGeometry, Temporal,
    };
    use chrono::{TimeDelta, TimeZone, Utc};
    use geos::{Geom, Geometry};

    fn init() {
        meos_initialize();
        meos_initialize_timezone("UTC");
    }

    fn geometry(wkt: &str) -> Geometry {
        Geometry::new_from_wkt(wkt).unwrap()
    }

    #[test]
    fn the_centroid_of_a_temporal_geometry_is_a_temporal_point() {
        init();
        let squares: TGeometry = "{POLYGON((0 0,2 0,2 2,0 2,0 0))@2001-01-01, \
                                  POLYGON((2 0,4 0,4 2,2 2,2 0))@2001-01-02}"
            .parse()
            .unwrap();
        let centroid: TGeomPoint = squares.centroid();
        assert_eq!(centroid.num_instants(), 2);
        assert!(centroid
            .start_value()
            .equals_exact(&geometry("POINT(1 1)"), 1e-9)
            .unwrap());
        assert!(centroid
            .end_value()
            .equals_exact(&geometry("POINT(3 1)"), 1e-9)
            .unwrap());
    }

    #[test]
    fn the_centroid_of_a_temporal_point_is_the_temporal_point() {
        init();
        let tpoint: TGeomPoint = "[POINT(0 0)@2001-01-01, POINT(2 2)@2001-01-02]"
            .parse()
            .unwrap();
        assert_eq!(tpoint.centroid(), tpoint);
    }

    #[test]
    fn the_centroid_of_a_temporal_geography_is_a_temporal_geography_point() {
        init();
        let tgeography: TGeography = "POINT(1 1)@2001-01-01".parse().unwrap();
        let expected: TGeogPoint = "POINT(1 1)@2001-01-01".parse().unwrap();
        assert_eq!(tgeography.centroid(), expected);
    }

    #[test]
    fn value_n_counts_from_one() {
        init();
        let tpoint: TGeomPoint = "{POINT(0 0)@2001-01-01, POINT(1 1)@2001-01-02}"
            .parse()
            .unwrap();
        assert!(tpoint
            .value_n(1)
            .unwrap()
            .unwrap()
            .equals(&geometry("POINT(0 0)"))
            .unwrap());
        assert!(tpoint
            .value_n(2)
            .unwrap()
            .unwrap()
            .equals(&geometry("POINT(1 1)"))
            .unwrap());
        assert!(tpoint.value_n(3).unwrap().is_none());
    }

    #[test]
    fn a_temporal_geometry_point_restricts_to_a_set_of_geometries() {
        init();
        let tpoint: TGeomPoint =
            "{POINT(0 0)@2001-01-01, POINT(1 1)@2001-01-02, POINT(0 0)@2001-01-03}"
                .parse()
                .unwrap();
        let origin = [geometry("POINT(0 0)")];
        let at: TGeomPoint = "{POINT(0 0)@2001-01-01, POINT(0 0)@2001-01-03}"
            .parse()
            .unwrap();
        let minus: TGeomPoint = "{POINT(1 1)@2001-01-02}".parse().unwrap();
        assert_eq!(tpoint.at_values(&origin), Some(at));
        assert_eq!(tpoint.minus_values(&origin), Some(minus));
    }

    #[test]
    fn a_temporal_geography_point_restricts_to_a_set_of_geographies() {
        init();
        let tpoint: TGeogPoint =
            "{POINT(0 0)@2001-01-01, POINT(1 1)@2001-01-02, POINT(0 0)@2001-01-03}"
                .parse()
                .unwrap();
        let origin = [geometry("POINT(0 0)")];
        let at: TGeogPoint = "{POINT(0 0)@2001-01-01, POINT(0 0)@2001-01-03}"
            .parse()
            .unwrap();
        let minus: TGeogPoint = "{POINT(1 1)@2001-01-02}".parse().unwrap();
        assert_eq!(tpoint.at_values(&origin), Some(at));
        assert_eq!(tpoint.minus_values(&origin), Some(minus));
    }

    #[test]
    #[allow(deprecated)]
    fn a_temporal_point_restricts_to_the_union_of_geometries() {
        init();
        let tpoint: TGeomPoint =
            "{POINT(0 0)@2001-01-01, POINT(5 5)@2001-01-02, POINT(10 10)@2001-01-03}"
                .parse()
                .unwrap();
        let squares = [
            geometry("POLYGON((-1 -1,1 -1,1 1,-1 1,-1 -1))"),
            geometry("POLYGON((9 9,11 9,11 11,9 11,9 9))"),
        ];
        let inside: TGeomPoint = "{POINT(0 0)@2001-01-01, POINT(10 10)@2001-01-03}"
            .parse()
            .unwrap();
        let outside: TGeomPoint = "{POINT(5 5)@2001-01-02}".parse().unwrap();
        assert_eq!(tpoint.at_geometries(&squares), Some(inside));
        assert_eq!(tpoint.minus_geometries(&squares), Some(outside));
    }

    #[test]
    fn the_distance_to_a_geometry_is_a_temporal_float() {
        init();
        let tpoint: TGeomPoint = "{POINT(0 0)@2001-01-01, POINT(3 4)@2001-01-02}"
            .parse()
            .unwrap();
        let expected: TFloat = "{0@2001-01-01, 5@2001-01-02}".parse().unwrap();
        assert_eq!(
            tpoint.distance_to_geometry(&geometry("POINT(0 0)")),
            expected
        );
    }

    #[test]
    fn each_box_of_a_temporal_point_is_its_own() {
        init();
        let tpoint: TGeomPoint = "{POINT(0 0)@2001-01-01, POINT(2 2)@2001-01-02}"
            .parse()
            .unwrap();
        let boxes = tpoint.stboxes();
        let xmins: Vec<_> = boxes.iter().map(|b| b.xmin()).collect();
        assert_eq!(xmins, [Some(0.0), Some(2.0)]);
        let copy = boxes[1].clone();
        drop(boxes);
        assert_eq!(copy.xmin(), Some(2.0));
    }

    #[test]
    fn a_planar_temporal_point_has_no_z() {
        init();
        let tpoint: TGeomPoint = "[POINT(0 0)@2001-01-01, POINT(2 2)@2001-01-02]"
            .parse()
            .unwrap();
        assert!(tpoint.z().is_none());
    }

    #[test]
    fn the_values_of_a_temporal_point_are_read_once() {
        init();
        let tpoint: TGeomPoint = "{POINT(0 0)@2001-01-01, POINT(1 1)@2001-01-02}"
            .parse()
            .unwrap();
        let values = tpoint.values();
        assert_eq!(values.len(), 2);
        for expected in [geometry("POINT(0 0)"), geometry("POINT(1 1)")] {
            assert!(values.iter().any(|v| v.equals(&expected).unwrap()));
        }
        let at_noon = Utc.with_ymd_and_hms(2001, 1, 1, 12, 0, 0).unwrap();
        let linear: TGeomPoint = "[POINT(0 0)@2001-01-01, POINT(2 2)@2001-01-02]"
            .parse()
            .unwrap();
        assert!(linear
            .value_at_timestamp(at_noon)
            .unwrap()
            .equals_exact(&geometry("POINT(1 1)"), 1e-9)
            .unwrap());
        assert!(linear
            .trajectory(false)
            .unwrap()
            .equals(&geometry("LINESTRING(0 0,2 2)"))
            .unwrap());
    }

    #[test]
    fn a_temporal_point_compares_with_a_geometry() {
        init();
        let tpoint: TGeomPoint = "{POINT(0 0)@2001-01-01, POINT(1 1)@2001-01-02}"
            .parse()
            .unwrap();
        let one = || geometry("POINT(1 1)");
        assert_eq!(tpoint.e_equal(&one()), Some(true));
        assert_eq!(tpoint.a_equal(&one()), Some(false));
        assert_eq!(tpoint.e_not_equal(&one()), Some(true));
        assert_eq!(tpoint.a_not_equal(&one()), Some(false));
        let expected: TBool = "{f@2001-01-01, t@2001-01-02}".parse().unwrap();
        assert_eq!(tpoint.t_equal(&one()), Some(expected));
        assert!(Collection::contains(&tpoint, &one()));
        assert!(!Collection::contains(&tpoint, &geometry("POINT(5 5)")));
    }

    #[test]
    fn a_temporal_geography_point_restricts_to_a_geography() {
        init();
        let tpoint: TGeogPoint = "{POINT(0 0)@2001-01-01, POINT(1 1)@2001-01-02}"
            .parse()
            .unwrap();
        let at: TGeogPoint = "{POINT(0 0)@2001-01-01}".parse().unwrap();
        let minus: TGeogPoint = "{POINT(1 1)@2001-01-02}".parse().unwrap();
        assert_eq!(tpoint.at_value(&geometry("POINT(0 0)")), Some(at));
        assert_eq!(tpoint.minus_value(&geometry("POINT(0 0)")), Some(minus));
    }

    #[test]
    fn an_instant_is_built_from_a_geometry() {
        init();
        let instant = TGeomPointInstant::make(
            &geometry("POINT(1 1)"),
            Utc.with_ymd_and_hms(2001, 1, 1, 0, 0, 0).unwrap(),
        );
        let expected: TGeomPoint = "POINT(1 1)@2001-01-01".parse().unwrap();
        assert_eq!(TGeomPoint::from(instant), expected);
    }

    #[test]
    fn a_self_crossing_trajectory_splits_into_simple_pieces() {
        init();
        let bowtie: TGeomPoint = "[POINT(0 0)@2001-01-01, POINT(2 2)@2001-01-02, \
                                  POINT(2 0)@2001-01-03, POINT(0 2)@2001-01-04]"
            .parse()
            .unwrap();
        assert!(!bowtie.is_simple());
        let pieces = bowtie.make_simple();
        assert!(pieces.len() > 1);
        assert!(pieces.iter().all(TGeoTrait::is_simple));
    }

    #[test]
    fn a_temporal_geography_point_measures_its_distance_to_a_geography() {
        init();
        let tpoint: TGeogPoint = "POINT(0 0)@2001-01-01".parse().unwrap();
        let expected: TFloat = "0@2001-01-01".parse().unwrap();
        assert_eq!(
            tpoint.distance_to_geometry(&geometry("POINT(0 0)")),
            expected
        );
    }

    #[test]
    fn a_temporal_point_minus_its_only_value_is_none() {
        init();
        let tpoint: TGeomPoint = "POINT(1 1)@2001-01-01".parse().unwrap();
        assert_eq!(tpoint.minus_value(&geometry("POINT(1 1)")), None);
        assert_eq!(tpoint.minus_values(&[geometry("POINT(1 1)")]), None);
        let instant = TGeomPointInstant::make(
            &geometry("POINT(1 1)"),
            Utc.with_ymd_and_hms(2001, 1, 1, 0, 0, 0).unwrap(),
        );
        assert_eq!(instant.minus_value(&geometry("POINT(1 1)")), None);
    }

    #[test]
    fn a_temporal_geography_point_instant_is_built_from_a_geometry() {
        init();
        let instant = TGeogPointInstant::make(
            &geometry("POINT(1 1)"),
            Utc.with_ymd_and_hms(2001, 1, 1, 0, 0, 0).unwrap(),
        );
        let expected: TGeogPoint = "POINT(1 1)@2001-01-01".parse().unwrap();
        assert_eq!(TGeogPoint::from(instant), expected);
    }

    #[test]
    fn a_temporal_geography_point_compares_with_a_geometry() {
        init();
        let tpoint: TGeogPoint = "{POINT(0 0)@2001-01-01, POINT(1 1)@2001-01-02}"
            .parse()
            .unwrap();
        let one = || geometry("POINT(1 1)");
        assert_eq!(tpoint.e_equal(&one()), Some(true));
        assert_eq!(tpoint.a_equal(&one()), Some(false));
        assert_eq!(tpoint.e_not_equal(&one()), Some(true));
        assert_eq!(tpoint.a_not_equal(&one()), Some(false));
        let equal: TBool = "{f@2001-01-01, t@2001-01-02}".parse().unwrap();
        assert_eq!(tpoint.t_equal(&one()), Some(equal));
        let not_equal: TBool = "{t@2001-01-01, f@2001-01-02}".parse().unwrap();
        assert_eq!(tpoint.t_not_equal(&one()), Some(not_equal));
        assert!(Collection::contains(&tpoint, &one()));
        assert!(!Collection::contains(&tpoint, &geometry("POINT(5 5)")));
    }

    /// A trajectory along the equator, which is its own geodesic, so the values below are exact.
    fn along_the_equator() -> TGeogPoint {
        "[POINT(0 0)@2001-01-01, POINT(2 0)@2001-01-02]"
            .parse()
            .unwrap()
    }

    #[test]
    fn a_temporal_geography_point_relates_to_a_geometry() {
        init();
        let tpoint = along_the_equator();
        let start = geometry("POINT(0 0)");
        let far = geometry("POINT(50 50)");
        let at_start: TBool = "{[t@2001-01-01], (f@2001-01-01, f@2001-01-02]}"
            .parse()
            .unwrap();
        assert_eq!(tpoint.t_intersects(&start), Some(at_start));
        assert_eq!(tpoint.e_intersects(&geometry("POINT(1 0)")), Some(true));
        assert_eq!(tpoint.a_intersects(&start), Some(false));
        let always: TBool = "{[t@2001-01-01, t@2001-01-02]}".parse().unwrap();
        assert_eq!(tpoint.t_disjoint(&far), Some(always));
        assert_eq!(tpoint.e_disjoint(&far), Some(true));
        let never: TBool = "{[f@2001-01-01, f@2001-01-02]}".parse().unwrap();
        assert_eq!(
            tpoint.temporal_within_distance_of_geometry(&far, 10.0),
            never
        );
        assert!(!tpoint.ever_within_distance_of_geometry(&far, 10.0));
        assert!(!tpoint.always_within_distance_of_geometry(&far, 10.0));
    }

    #[test]
    fn a_temporal_geography_point_measures_a_geometry_in_meters() {
        init();
        let tpoint = along_the_equator();
        let east = geometry("POINT(3 0)");
        let one_degree_of_equator = 6_378_137.0 * 1_f64.to_radians();
        let distance = tpoint.nad(&east).unwrap();
        assert!(
            (distance - one_degree_of_equator).abs() < 1e-3,
            "{distance} m"
        );
        let closest: TGeogPoint = "POINT(2 0)@2001-01-02".parse().unwrap();
        assert_eq!(
            TGeogPoint::from(tpoint.nai(&east).unwrap()),
            closest
        );
        let line = tpoint.shortest_line_to_geometry(&east).unwrap();
        assert!(line
            .equals_exact(&geometry("LINESTRING(2 0, 3 0)"), 1e-9)
            .unwrap());
        let bearing = tpoint.bearing_geometry(&east);
        for value in [bearing.start_value(), bearing.end_value()] {
            assert!(
                (value - std::f64::consts::FRAC_PI_2).abs() < 1e-9,
                "{value} rad"
            );
        }
    }

    #[test]
    #[allow(deprecated)]
    fn a_temporal_geography_point_restricts_to_a_polygon() {
        init();
        let tpoint = along_the_equator();
        let square = || geometry("POLYGON((-1 -1, 1 -1, 1 1, -1 1, -1 -1))");
        let noon = Utc.with_ymd_and_hms(2001, 1, 1, 12, 0, 0).unwrap();
        let at = tpoint.at_geometry(&square()).unwrap();
        assert_eq!(
            at.start_timestamptz(),
            Utc.with_ymd_and_hms(2001, 1, 1, 0, 0, 0).unwrap()
        );
        assert!((at.end_timestamptz() - noon).num_milliseconds().abs() < 1);
        let minus = tpoint.minus_geometry(&square()).unwrap();
        assert!((minus.start_timestamptz() - noon).num_milliseconds().abs() < 1);
        assert_eq!(tpoint.at_geometries(&[square()]), Some(at));
        assert_eq!(tpoint.minus_geometries(&[square()]), Some(minus));
    }

    #[test]
    fn temporal_points_without_a_common_time_combine_into_none() {
        init();
        let early: TGeomPoint = "[POINT(0 0)@2001-01-01, POINT(1 1)@2001-01-02]"
            .parse()
            .unwrap();
        let late: TGeomPoint = "[POINT(0 0)@2001-01-05, POINT(1 1)@2001-01-06]"
            .parse()
            .unwrap();
        assert_eq!(early.t_distance(&late), None);
        assert_eq!(early.nad(&late), None);
        assert_eq!(early.nai(&late), None);
        assert!(early.shortest_line(&late).unwrap().is_none());
        assert_eq!(early.bearing(&late), None);
        assert_eq!(early.temporal_within_distance(&late, 1.0), None);
        assert_eq!(early.temporal_contains(&late), None);
        assert_eq!(early.temporal_covers(&late), None);
        assert_eq!(early.temporal_disjoint(&late), None);
        assert_eq!(early.temporal_touches(&late), None);
        assert_eq!(early.ever_intersects(&late), None);
        assert_eq!(early.always_intersects(&late), None);
        assert_eq!(early.ever_within_distance(&late, 1.0), None);
        assert_eq!(early.always_within_distance(&late, 1.0), None);
        assert_eq!(early.ever_contains(&late), None);
        assert_eq!(early.ever_covers(&late), None);
        assert_eq!(early.ever_touches(&late), None);
        assert_eq!(early.always_contains(&late), None);
        assert_eq!(early.always_touches(&late), None);
    }

    #[test]
    fn temporal_points_combine_over_their_common_time() {
        init();
        // Over 2001-01-02 one goes from (1 0) to (2 0) and the other back: they meet at noon
        let east: TGeomPoint = "[POINT(0 0)@2001-01-01, POINT(2 0)@2001-01-03]"
            .parse()
            .unwrap();
        let west: TGeomPoint = "[POINT(2 0)@2001-01-02, POINT(0 0)@2001-01-04]"
            .parse()
            .unwrap();
        let distance: TFloat = "[1@2001-01-02, 0@2001-01-02 12:00, 1@2001-01-03]"
            .parse()
            .unwrap();
        assert_eq!(east.t_distance(&west), Some(distance));
        assert_eq!(east.nad(&west), Some(0.0));
        let meeting: TGeomPoint = "POINT(1.5 0)@2001-01-02 12:00".parse().unwrap();
        let instant = east.nai(&west).unwrap();
        assert_eq!(TGeomPoint::from(instant), meeting);
        let line = east.shortest_line(&west).unwrap().unwrap();
        assert!(line
            .equals_exact(&geometry("LINESTRING(1.5 0, 1.5 0)"), 1e-9)
            .unwrap());
        let bearing = east.bearing(&west).unwrap();
        assert!((bearing.start_value() - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
        assert_eq!(east.ever_intersects(&west), Some(true));
        assert_eq!(east.always_intersects(&west), Some(false));
        assert_eq!(east.ever_within_distance(&west, 0.5), Some(true));
        assert_eq!(east.always_within_distance(&west, 0.5), Some(false));
        assert!(east.temporal_within_distance(&west, 0.5).is_some());
        assert!(east.temporal_disjoint(&west).is_some());
    }

    #[test]
    fn a_point_sequence_meeting_a_geometry_at_an_instant_gives_a_sequence_set() {
        init();
        let TGeomPoint::Sequence(path) = "[POINT(0 0)@2001-01-01, POINT(2 0)@2001-01-03]"
            .parse()
            .unwrap()
        else {
            unreachable!("the text is a sequence")
        };
        let middle = geometry("POINT(1 0)");
        let at_noon: TBool = "{[f@2001-01-01, t@2001-01-02], (f@2001-01-02, f@2001-01-03]}"
            .parse()
            .unwrap();
        let intersects = path.t_intersects(&middle).unwrap();
        assert!(
            matches!(intersects, TBool::SequenceSet(_)),
            "{intersects:?}"
        );
        assert_eq!(intersects, at_noon);
        let equal = path.t_equal(&middle).unwrap();
        assert!(matches!(equal, TBool::SequenceSet(_)), "{equal:?}");
        assert_eq!(equal, at_noon);
    }

    #[test]
    fn a_temporal_point_that_never_stops_has_no_stops() {
        init();
        let moving: TGeomPoint = "[POINT(0 0)@2001-01-01, POINT(10 10)@2001-01-02]"
            .parse()
            .unwrap();
        assert!(moving.stops(1.0, TimeDelta::minutes(10)).is_none());
        let resting: TGeomPoint = "[POINT(0 0)@2001-01-01, POINT(0 0)@2001-01-02, \
                                   POINT(10 10)@2001-01-03]"
            .parse()
            .unwrap();
        let stops = resting.stops(1.0, TimeDelta::hours(1)).unwrap();
        assert_eq!(
            stops.start_timestamptz(),
            Utc.with_ymd_and_hms(2001, 1, 1, 0, 0, 0).unwrap()
        );
    }

    #[test]
    #[allow(deprecated)]
    fn a_temporal_point_restricts_to_geometries_in_its_srid() {
        init();
        let tpoint: TGeomPoint = "SRID=3857;[POINT(0 0)@2001-01-01, POINT(2 2)@2001-01-02]"
            .parse()
            .unwrap();
        let mut square = geometry("POLYGON((0 0, 1 0, 1 1, 0 1, 0 0))");
        square.set_srid(3857);
        let at: TGeomPoint = "SRID=3857;{[POINT(0 0)@2001-01-01, POINT(1 1)@2001-01-01 12:00]}"
            .parse()
            .unwrap();
        assert_eq!(tpoint.at_geometries(&[square]), Some(at));
    }

    #[test]
    fn a_temporal_point_compares_with_any_subtype_of_its_family() {
        init();
        let TGeomPoint::Sequence(sequence) = "[Point(0 0)@2001-01-01, Point(2 0)@2001-01-03]"
            .parse::<TGeomPoint>()
            .unwrap()
        else {
            unreachable!("the text is a sequence")
        };
        let point: TGeomPoint = "Point(1 1)@2001-01-02".parse().unwrap();
        let TGeomPoint::Instant(instant) = point.clone() else {
            unreachable!("the text is an instant")
        };
        assert_eq!(sequence.nad(&instant), Some(1.0));
        assert_eq!(sequence.nad(&point), Some(1.0));
        assert!(sequence.temporally_contains(&instant));
    }
}
