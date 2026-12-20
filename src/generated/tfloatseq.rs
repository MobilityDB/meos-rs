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

use super::{TsTzSet, TsTzSpan};
use crate::TFloatSequence;

/// The members the catalog gives TFloatSeq, as methods of each Rust type `$t` of the class.
macro_rules! tfloatseq_members {
    ($t:ty) => {
        impl $t {
            /// Return a temporal float discrete sequence from a float and a timestamptz set.
            #[doc(alias = "tfloatseq_from_base_tstzset")]
            pub fn from_base_tstzset(d: impl Into<f64>, s: &TsTzSet) -> TFloatSequence {
                <TFloatSequence as crate::TSequence>::from_inner(unsafe {
                    meos_call!(meos_sys::tfloatseq_from_base_tstzset(d.into(), s.inner()))
                })
            }

            /// Return a temporal float sequence from a float and a timestamptz span.
            #[doc(alias = "tfloatseq_from_base_tstzspan")]
            pub fn from_base_tstzspan(
                d: impl Into<f64>,
                s: &TsTzSpan,
                interp: &str,
            ) -> TFloatSequence {
                let interp = std::ffi::CString::new(interp).expect("a C string holds no NUL");
                <TFloatSequence as crate::TSequence>::from_inner(unsafe {
                    meos_call!(meos_sys::tfloatseq_from_base_tstzspan(
                        d.into(),
                        s.inner(),
                        meos_sys::interptype_from_string(interp.as_ptr())
                    ))
                })
            }
        }
    };
}

tfloatseq_members!(TFloatSequence);
