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

use crate::{
    boxes::STBox,
    collections::base::{impl_collection, Collection},
    errors::ParseError,
    factory,
    temporal::{
        interpolation::TInterpolation,
        tbool::{TBool, TBoolInstant, TBoolSequence, TBoolSequenceSet},
        temporal::{
            impl_always_and_ever_value_equality_functions, impl_simple_traits_for_temporal,
            SimplifiableTemporal, Temporal,
        },
        tinstant::TInstant,
        tsequence::TSequence,
        tsequence_set::TSequenceSet,
    },
    utils::to_meos_timestamp,
    MeosEnum,
};
use chrono::{DateTime, TimeZone};
use geos::Geometry;
use std::{ffi::CString, hash::Hash, mem, ptr, str::FromStr};

use super::tgeo::{
    create_geogset, create_geomset, geometry_to_gserialized, geometry_to_gserialized_geog,
    impl_tgeo_type, impl_tpoint_traits, take_geometry, TGeoTrait,
};

impl_tgeo_type!(
    TGeomPoint,
    false,
    TGeomPoint,
    tpointinst_make,
    tgeompoint_in,
    tgeompoint_from_mfjson
);

impl TGeomPointSequence {
    pub fn direction(&self) -> f64 {
        let mut result = 0.;
        unsafe { meos_call!(meos_sys::tpoint_direction(self.inner(), ptr::addr_of_mut!(result))) };
        result
    }
}

impl TGeomPointSequenceSet {
    pub fn direction(&self) -> f64 {
        let mut result = 0.;
        unsafe { meos_call!(meos_sys::tpoint_direction(self.inner(), ptr::addr_of_mut!(result))) };
        result
    }
}
