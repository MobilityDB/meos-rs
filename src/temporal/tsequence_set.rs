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

use super::{temporal::Temporal, tsequence::TSequence};

pub trait TSequenceSet: Temporal {
    /// ## Arguments
    /// * `values` - A slice of temporal sequences (`TSequence`) that represent the values of the temporal sequence set.
    /// * `normalize` - A boolean indicating whether to normalize the temporal sequence set.
    ///
    /// ## Returns
    /// Returns an instance of a type implementing the `TSequenceSet` trait.
    fn new(values: &[Self::TS], normalize: bool) -> Self {
        let mut t_list: Vec<_> = values.iter().map(TSequence::inner_as_tsequence).collect();
        TSequenceSet::from_inner(unsafe {
            meos_call!(meos_sys::tsequenceset_make(t_list.as_mut_ptr().cast::<*mut _>(), t_list.len() as i32, normalize))
        })
    }

    fn from_inner(inner: *mut meos_sys::TSequenceSet) -> Self;
}
