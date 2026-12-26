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

use chrono::{DateTime, TimeZone, Utc};

use super::temporal::Temporal;

pub trait TInstant: Temporal {
    fn from_inner(inner: *mut meos_sys::TInstant) -> Self;
    fn inner_as_tinstant(&self) -> *const meos_sys::TInstant;

    /// ## Returns
    /// The value of the temporal instant.
    fn value(&self) -> Self::Type {
        self.start_value()
    }
    /// Creates a temporal object from a value and a time object.
    ///
    /// ## Arguments
    /// * `value` - Base value.
    /// * `timestamp` - Time object to use as the temporal dimension.
    ///
    /// ## Returns
    /// A new temporal object.
    #[deprecated(note = "use `make`")]
    fn from_value_and_timestamp<Tz: TimeZone>(value: Self::Type, timestamp: DateTime<Tz>) -> Self;

    /// Returns the timestamp of the temporal instant.
    ///
    /// ## Returns
    /// A `chrono::DateTime` object.
    #[allow(deprecated)]
    #[deprecated(note = "use `start_timestamptz`")]
    fn timestamp(&self) -> DateTime<Utc> {
        self.start_timestamp()
    }
}
