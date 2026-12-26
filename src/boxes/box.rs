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

use chrono::{DateTime, TimeDelta, TimeZone, Utc};

use crate::{
    collections::{base::Collection, datetime::TsTzSpan},
    ParseError, WKBVariant,
};

pub trait Box: Collection {
    fn from_wkb(wkb: &[u8]) -> Result<Self, ParseError>;
    fn from_hexwkb(hexwkb: &str) -> Result<Self, ParseError>;
    fn from_time<Tz: TimeZone>(time: DateTime<Tz>) -> Self;
    fn from_temporal_span(span: TsTzSpan) -> Self;
    fn tstzspan(&self) -> TsTzSpan;
    fn as_wkb(&self, variant: WKBVariant) -> Vec<u8>;
    fn as_hexwkb(&self, variant: WKBVariant) -> String;
    fn round(&self, max_decimals: i32) -> Self;
    fn expand_time(&self, other: TimeDelta) -> Self;
    fn is_tmin_inclusive(&self) -> Option<bool>;
    fn is_tmax_inclusive(&self) -> Option<bool>;
    fn shift_scale_time(&self, delta: Option<TimeDelta>, width: Option<TimeDelta>) -> Self;
    fn intersection(&self, other: &Self) -> Option<Self>;
    fn union(&self, other: &Self, strict: bool) -> Option<Self>;
    fn nearest_approach_distance(&self, other: &Self) -> f64;
    fn has_x(&self) -> bool;
    fn has_t(&self) -> bool;
    fn xmin(&self) -> Option<f64>;
    fn xmax(&self) -> Option<f64>;
    fn tmin(&self) -> Option<DateTime<Utc>>;
    fn tmax(&self) -> Option<DateTime<Utc>>;
}
