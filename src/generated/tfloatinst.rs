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

use crate::{TFloatInstant, Temporal as _};
use chrono::{DateTime, Utc};

/// The members the catalog gives TFloatInst, as methods of each Rust type `$t` of the class.
macro_rules! tfloatinst_members {
    ($t:ty) => {
        impl $t {
            /// Return a temporal float instant from a float and a timestamptz.
            #[doc(alias = "tfloatinst_make")]
            pub fn make(d: impl Into<f64>, t: DateTime<Utc>) -> TFloatInstant {
                <TFloatInstant as crate::TInstant>::from_inner(unsafe {
                    meos_call!(meos_sys::tfloatinst_make(
                        d.into(),
                        crate::utils::to_meos_timestamp(&t)
                    ))
                })
            }

            /// Return the timestamptz of a temporal instant.
            #[doc(alias = "tinstant_timestamptz")]
            pub fn timestamptz(&self) -> DateTime<Utc> {
                crate::utils::from_meos_timestamp(unsafe {
                    meos_call!(meos_sys::tinstant_timestamptz(self.inner().cast()))
                })
            }
        }
    };
}

tfloatinst_members!(TFloatInstant);
