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

use super::{interpolation::TInterpolation, temporal::Temporal, tinstant::TInstant};

pub trait TSequence: Temporal {
    /// ## Arguments
    /// * `values` - A slice of temporal instants (`TInstant`) that represent the values of the temporal sequence.
    /// * `interpolation` - The interpolation method to use for the temporal sequence.
    ///
    /// ## Returns
    /// Returns an instance of a type implementing the `TSequence` trait.
    ///
    /// ## Note
    /// We assume that the lower bound will be inclusive and
    /// the upper one exclusive (except for Discrete interpolations and instantaneous sequences, where it's inclusive), if you find yourself needing another variant, report it.
    fn new<Inst: AsRef<Self::TI>>(values: &[Inst], interpolation: TInterpolation) -> Self {
        let mut t_list: Vec<_> = values
            .iter()
            .map(|i| i.as_ref().inner_as_tinstant().cast_mut())
            .collect();
        // The default for discrete instances or instantaneous sequences is an inclusive upper bound
        let upper_inclusive = matches!(
            interpolation,
            TInterpolation::Discrete | TInterpolation::Stepwise
        ) || values.len() == 1;
        TSequence::from_inner(unsafe {
            meos_call!(meos_sys::tsequence_make(
                t_list.as_mut_ptr(),
                t_list.len() as i32,
                true,
                upper_inclusive,
                interpolation as u32,
                true,
            ))
        })
    }

    fn from_inner(inner: *mut meos_sys::TSequence) -> Self;
    fn inner_mut_as_tsequence(&self) -> *mut meos_sys::TSequence;
    fn inner_as_tsequence(&self) -> *const meos_sys::TSequence {
        self.inner_mut_as_tsequence().cast()
    }

    #[deprecated(note = "use `lower_inc`")]
    fn is_lower_inclusive(&self) -> bool {
        unsafe { meos_call!(meos_sys::temporal_lower_inc(self.inner())) }
    }
    #[deprecated(note = "use `upper_inc`")]
    fn is_upper_inclusive(&self) -> bool {
        unsafe { meos_call!(meos_sys::temporal_upper_inc(self.inner())) }
    }
}
