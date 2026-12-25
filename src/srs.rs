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

//! The names of the coordinate reference systems of the SRIDs, as the OGC
//! standards write them, through MEOS's `srs_srid` and `srid_srs`.

use std::ffi::{CStr, CString};

/// Returns the SRID of a coordinate reference system from its name, in one of
/// the spellings the OGC standards write (`EPSG:4326`,
/// `http://www.opengis.net/def/crs/EPSG/0/4326`, `urn:ogc:def:crs:EPSG::4326`,
/// `[EPSG:4326]`, `OGC:CRS84`, ...).
///
/// # Panics
///
/// Panics with the MEOS error when MEOS reads no coordinate reference system
/// in `srs`, as every call of the crate into MEOS reports an error.
///
/// ## Example
/// ```
/// # use meos::{meos_initialize, srs_srid};
/// meos_initialize();
/// assert_eq!(srs_srid("EPSG:3857"), 3857);
/// assert_eq!(srs_srid("http://www.opengis.net/def/crs/EPSG/0/4326"), 4326);
/// assert_eq!(srs_srid("urn:ogc:def:crs:EPSG::3857"), 3857);
/// assert_eq!(srs_srid("http://www.opengis.net/def/crs/OGC/1.3/CRS84"), 4326);
/// ```
///
/// A name MEOS does not read is refused:
/// ```should_panic
/// # use meos::{meos_initialize, srs_srid};
/// meos_initialize();
/// srs_srid("EPSG/4326");
/// ```
pub fn srs_srid(srs: &str) -> i32 {
    #[allow(clippy::missing_panics_doc)]
    let name = CString::new(srs).expect("a coordinate reference system name holds no NUL byte");
    unsafe { meos_call!(meos_sys::srs_srid(name.as_ptr())) }
}

/// Returns the name of the coordinate reference system of an SRID, as the
/// `GeoJSON` and MF-JSON representations state it: `EPSG:<srid>` when `short_crs`
/// holds, else `urn:ogc:def:crs:EPSG::<srid>`. MEOS keeps the name it answers,
/// so the name is copied and never freed.
///
/// # Panics
///
/// Panics with the MEOS error when MEOS finds no coordinate reference system
/// of the SRID.
///
/// ## Example
/// ```
/// # use meos::{meos_initialize, srid_srs, srs_srid};
/// meos_initialize();
/// assert_eq!(srid_srs(3857, true), "EPSG:3857");
/// assert_eq!(srid_srs(3857, false), "urn:ogc:def:crs:EPSG::3857");
/// assert_eq!(srs_srid(&srid_srs(32631, false)), 32631);
/// ```
pub fn srid_srs(srid: i32, short_crs: bool) -> String {
    let name = unsafe { meos_call!(meos_sys::srid_srs(srid, short_crs)) };
    assert!(!name.is_null(), "MEOS answered no name for the SRID {srid}");
    unsafe { CStr::from_ptr(name) }.to_string_lossy().into_owned()
}
