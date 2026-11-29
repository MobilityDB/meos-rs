use crate::{
    boxes::STBox,
    collections::base::{impl_collection, Collection},
    errors::ParseError,
    factory,
    temporal::{
        interpolation::TInterpolation,
        tbool::TBool,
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
use std::{hash::Hash, mem, ptr, str::FromStr};

use super::tgeo::{
    create_geogset, create_geomset, impl_tgeo_type, impl_tpoint_traits, take_geometry,
    to_gserialized, TGeoTrait,
};
use super::tgeogpoint::TGeogPoint;

impl_tgeo_type!(
    TGeography,
    true,
    TGeogPoint,
    tgeoinst_make,
    tgeography_in,
    tgeography_from_mfjson
);
