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

use std::fmt::Debug;

pub trait Collection: PartialEq + Debug + Clone {
    type Type;
    // Topological Operations

    /// Returns whether `self` is contained in `container`.
    ///
    /// ## Arguments
    ///
    /// * `container` - The container to compare with.
    ///
    /// ## Returns
    ///
    /// * `true` if contained, `false` otherwise.
    #[deprecated(note = "use `contained`")]
    fn is_contained_in(&self, container: &Self) -> bool;

    /// Determines if the collection contains the specified item.
    ///
    /// # Arguments
    ///
    /// * `content` - The item to check for containment within the collection.
    ///
    /// # Returns
    ///
    /// * `true` if the collection contains the specified item, `false` otherwise.
    fn contains(&self, content: &Self::Type) -> bool;

    /// Returns whether `self` overlaps `other`. That is, both share at least an element.
    ///
    /// ## Arguments
    ///
    /// * `other` - The object to compare with.
    ///
    /// ## Returns
    ///
    /// * `true` if overlaps, `false` otherwise.
    fn overlaps(&self, other: &Self) -> bool;

    // Position Operations

    /// Returns whether `self` is strictly before `other`. That is, `self` ends before `other` starts.
    ///
    /// ## Arguments
    ///
    /// * `other` - The object to compare with.
    ///
    /// ## Returns
    ///
    /// * `true` if before, `false` otherwise.
    fn is_left(&self, other: &Self) -> bool;

    /// Returns whether `self` is before `other` allowing overlap. That is, `self` ends before `other` ends (or at the same time).
    ///
    /// ## Arguments
    ///
    /// * `other` - The object to compare with.
    ///
    /// ## Returns
    ///
    /// * `true` if before, `false` otherwise.
    fn is_over_or_left(&self, other: &Self) -> bool;

    /// Returns whether `self` is after `other` allowing overlap. That is, `self` starts after `other` starts (or at the same time).
    ///
    /// ## Arguments
    ///
    /// * `other` - The object to compare with.
    ///
    /// ## Returns
    ///
    /// * `true` if overlapping or after, `false` otherwise.
    fn is_over_or_right(&self, other: &Self) -> bool;

    /// Returns whether `self` is strictly after `other`. That is, `self` starts after `other` ends.
    ///
    /// ## Arguments
    ///
    /// * `other` - The object to compare with.
    ///
    /// ## Returns
    ///
    /// * `true` if after, `false` otherwise.
    fn is_right(&self, other: &Self) -> bool;

    /// Returns whether `self` is adjacent to `other`. That is, `self` starts just after `other` ends.
    ///
    /// ## Arguments
    ///
    /// * `other` - The object to compare with.
    ///
    /// ## Returns
    ///
    /// * `true` if adjacent, `false` otherwise.
    #[deprecated(note = "use `adjacent`")]
    fn is_adjacent(&self, other: &Self) -> bool;
}

// Rust doesn't support yet generating multiple blanket implementations for the same type: see https://stackoverflow.com/questions/73782573/why-do-blanket-implementations-for-two-different-traits-conflict.
// therefore, to avoid implementing manually per each specific instance of span, set, etc. we use this macro to generate some methods automatically.
// We can therefore just generate all of the collection functions with the kind of container (span, set, ect.), and the kind of element (int, float, etc.)

// Parameters:
//  $type: The type of the container: spanset, span, set, etc.
//  $subtype: The type of what is contained: float, int, geo, etc.
macro_rules! impl_collection {
    ($type:ident, $subtype_type:ty) => {
        type Type = $subtype_type;
        paste::paste! {
            fn is_contained_in(&self, container: &Self) -> bool {
                unsafe { meos_call!(meos_sys::[<contained _ $type _ $type>](self.inner(), container.inner())) }
            }

            fn overlaps(&self, other: &Self) -> bool {
                unsafe { meos_call!(meos_sys::[<overlaps _ $type _ $type>](self.inner(), other.inner())) }
            }

            fn is_left(&self, other: &Self) -> bool {
                unsafe { meos_call!(meos_sys::[<left _ $type _ $type>](self.inner(), other.inner())) }
            }

            fn is_over_or_left(&self, other: &Self) -> bool {
                unsafe { meos_call!(meos_sys::[<overleft _ $type _ $type>](self.inner(), other.inner())) }
            }

            fn is_over_or_right(&self, other: &Self) -> bool {
                unsafe { meos_call!(meos_sys::[<overright _ $type _ $type>](self.inner(), other.inner())) }
            }

            fn is_right(&self, other: &Self) -> bool {
                unsafe { meos_call!(meos_sys::[<right _ $type _ $type>](self.inner(), other.inner())) }
            }

            fn is_adjacent(&self, other: &Self) -> bool {
                unsafe { meos_call!(meos_sys::[<adjacent _ $type _ $type>](self.inner(), other.inner())) }
            }
        }
    };
}

pub(crate) use impl_collection;

// The operations of a temporal value whose bounding box is its time span, a temporal boolean or
// text: they compare the time spans, `is_left` as `before`, as a `TsTzSpan` compares itself.
//
// Parameters:
//  $subtype_type: The type of the values: bool or String.
macro_rules! impl_collection_of_time_span {
    ($subtype_type:ty) => {
        type Type = $subtype_type;

        fn is_contained_in(&self, container: &Self) -> bool {
            unsafe {
                meos_call!(meos_sys::contained_temporal_temporal(
                    self.inner(),
                    container.inner()
                ))
            }
        }

        fn overlaps(&self, other: &Self) -> bool {
            unsafe {
                meos_call!(meos_sys::overlaps_temporal_temporal(
                    self.inner(),
                    other.inner()
                ))
            }
        }

        fn is_left(&self, other: &Self) -> bool {
            unsafe {
                meos_call!(meos_sys::before_temporal_temporal(
                    self.inner(),
                    other.inner()
                ))
            }
        }

        fn is_over_or_left(&self, other: &Self) -> bool {
            unsafe {
                meos_call!(meos_sys::overbefore_temporal_temporal(
                    self.inner(),
                    other.inner()
                ))
            }
        }

        fn is_over_or_right(&self, other: &Self) -> bool {
            unsafe {
                meos_call!(meos_sys::overafter_temporal_temporal(
                    self.inner(),
                    other.inner()
                ))
            }
        }

        fn is_right(&self, other: &Self) -> bool {
            unsafe {
                meos_call!(meos_sys::after_temporal_temporal(
                    self.inner(),
                    other.inner()
                ))
            }
        }

        fn is_adjacent(&self, other: &Self) -> bool {
            unsafe {
                meos_call!(meos_sys::adjacent_temporal_temporal(
                    self.inner(),
                    other.inner()
                ))
            }
        }
    };
}

pub(crate) use impl_collection_of_time_span;
