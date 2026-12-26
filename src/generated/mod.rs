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

//! The classes of the object layer, generated from the MEOS-API catalog by
//! tools/objectgen.py; regenerate rather than edit.

mod bigintset;
mod bigintspan;
mod bigintspanset;
mod dateset;
mod datespan;
mod datespanset;
mod floatset;
mod floatspan;
mod floatspanset;
mod intset;
mod intspan;
mod intspanset;
mod jsonbset;
pub mod ops;
mod stbox;
mod tbool;
mod tboolinst;
mod tboolseq;
mod tboolseqset;
mod tbox;
mod textset;
mod tfloat;
mod tfloatinst;
mod tfloatseq;
mod tfloatseqset;
#[cfg(feature = "geos")]
mod tgeogpoint;
#[cfg(feature = "geos")]
mod tgeogpointinst;
#[cfg(feature = "geos")]
mod tgeogpointseq;
#[cfg(feature = "geos")]
mod tgeogpointseqset;
#[cfg(feature = "geos")]
mod tgeography;
#[cfg(feature = "geos")]
mod tgeographyinst;
#[cfg(feature = "geos")]
mod tgeographyseq;
#[cfg(feature = "geos")]
mod tgeographyseqset;
#[cfg(feature = "geos")]
mod tgeometry;
#[cfg(feature = "geos")]
mod tgeometryinst;
#[cfg(feature = "geos")]
mod tgeometryseq;
#[cfg(feature = "geos")]
mod tgeometryseqset;
#[cfg(feature = "geos")]
mod tgeompoint;
#[cfg(feature = "geos")]
mod tgeompointinst;
#[cfg(feature = "geos")]
mod tgeompointseq;
#[cfg(feature = "geos")]
mod tgeompointseqset;
mod tint;
mod tintinst;
mod tintseq;
mod tintseqset;
mod tpcbox;
mod tstzset;
mod tstzspan;
mod tstzspanset;
mod ttext;
mod ttextinst;
mod ttextseq;
mod ttextseqset;

pub use bigintset::BigIntSet;
pub use bigintspan::BigIntSpan;
pub use bigintspanset::BigIntSpanSet;
pub use dateset::DateSet;
pub use datespan::DateSpan;
pub use datespanset::DateSpanSet;
pub use floatset::FloatSet;
pub use floatspan::FloatSpan;
pub use floatspanset::FloatSpanSet;
pub use intset::IntSet;
pub use intspan::IntSpan;
pub use intspanset::IntSpanSet;
pub use jsonbset::JsonbSet;
pub use stbox::STBox;
pub use tbox::TBox;
pub use textset::TextSet;
pub use tpcbox::TPCBox;
pub use tstzset::TsTzSet;
pub use tstzspan::TsTzSpan;
pub use tstzspanset::TsTzSpanSet;
