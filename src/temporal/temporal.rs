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

use std::{ffi::CStr, hash::Hash, ptr};

use crate::{
    collections::{
        base::{Collection},
        datetime::{TsTzSpan, TsTzSpanSet},
    },
    factory, factory_or_none,
    utils::{create_interval, from_meos_timestamp, from_owned_interval, to_meos_timestamp, Owned},
    BoundingBox, MeosEnum,
};
use chrono::{DateTime, TimeDelta, TimeZone, Utc};

use super::{
    interpolation::TInterpolation, tbool::TBool, tinstant::TInstant, tsequence::TSequence,
    tsequence_set::TSequenceSet,
};

pub trait Temporal: Collection + Hash {
    type TI: TInstant;
    type TS: TSequence;
    type TSS: TSequenceSet;
    type TBB: BoundingBox;
    type Enum: MeosEnum;

    fn from_inner_as_temporal(inner: *mut meos_sys::Temporal) -> Self;

    fn inner(&self) -> *const meos_sys::Temporal;

    /// Returns the bounding box of the temporal object.
    ///
    /// ## Returns
    /// The bounding box of the temporal object.
    fn bounding_box(&self) -> Self::TBB;

    /// Returns the interpolation method of the temporal object.
    ///
    /// ## Returns
    /// The interpolation method.
    fn interpolation(&self) -> TInterpolation {
        let string = unsafe { CStr::from_ptr(meos_call!(meos_sys::temporal_interp(self.inner()))) };
        string.to_str().unwrap().parse().unwrap()
    }

    // /// Returns the set of unique values in the temporal object.
    // ///
    // /// ## Returns
    // /// A set of unique values.
    // fn value_set(&self) -> HashSet<Self::Type>;

    /// Returns the list of values taken by the temporal object.
    ///
    /// ## Returns
    /// A list of values.
    fn values(&self) -> Vec<Self::Type>;

    /// Returns the starting value of the temporal object.
    ///
    /// ## Returns
    /// The starting value.
    fn start_value(&self) -> Self::Type;

    /// Returns the ending value of the temporal object.
    ///
    /// ## Returns
    /// The ending value.
    fn end_value(&self) -> Self::Type;

    /// Returns the value of the temporal object at a specific timestamp.
    ///
    /// ## Arguments
    /// * `timestamp` - The timestamp.
    ///
    /// ## Returns
    /// The value at the given timestamp.
    fn value_at_timestamp<Tz: TimeZone>(&self, timestamp: DateTime<Tz>) -> Option<Self::Type>;

    /// Returns the time span on which the temporal object is defined.
    ///
    /// ## Returns
    /// The time span.
    #[doc(alias = "temporal_time")]
    fn time(&self) -> TsTzSpanSet {
        TsTzSpanSet::from_inner(unsafe { meos_call!(meos_sys::temporal_time(self.inner())) })
    }

    /// Returns the time span on which the temporal object is defined.
    ///
    /// ## Returns
    /// The time span.
    #[doc(alias = "temporal_to_tstzspan")]
    #[deprecated(note = "use `to_tstzspan`")]
    fn timespan(&self) -> TsTzSpan {
        unsafe { TsTzSpan::from_inner(meos_call!(meos_sys::temporal_to_tstzspan(self.inner()))) }
    }

    /// Returns the duration of the temporal object.
    ///
    /// ## Arguments
    /// * `ignore_gaps` - Whether to ignore gaps in the temporal value.
    ///
    /// ## Returns
    /// The duration of the temporal object.
    #[doc(alias = "temporal_duration")]
    fn duration(&self, ignore_gaps: bool) -> TimeDelta {
        from_owned_interval(unsafe { meos_call!(meos_sys::temporal_duration(self.inner(), ignore_gaps)) })
    }

    /// Returns the number of instants in the temporal object.
    ///
    /// ## Returns
    /// The number of instants.
    #[doc(alias = "temporal_num_instants")]
    fn num_instants(&self) -> i32 {
        unsafe { meos_call!(meos_sys::temporal_num_instants(self.inner())) }
    }

    /// Returns the first instant in the temporal object.
    ///
    /// ## Returns
    /// The first instant.
    #[doc(alias = "temporal_start_instant")]
    fn start_instant(&self) -> Self::TI {
        <Self::TI as TInstant>::from_inner(unsafe {
            meos_call!(meos_sys::temporal_start_instant(self.inner()))
        })
    }

    /// Returns the last instant in the temporal object.
    ///
    /// ## Returns
    /// The last instant.
    #[doc(alias = "temporal_end_instant")]
    fn end_instant(&self) -> Self::TI {
        <Self::TI as TInstant>::from_inner(unsafe { meos_call!(meos_sys::temporal_end_instant(self.inner())) })
    }

    /// Returns the instant with the minimum value in the temporal object.
    ///
    /// ## Returns
    /// The instant with the minimum value.
    #[doc(alias = "temporal_min_instant")]
    fn min_instant(&self) -> Self::TI {
        <Self::TI as TInstant>::from_inner(unsafe { meos_call!(meos_sys::temporal_min_instant(self.inner())) })
    }

    /// Returns the instant with the maximum value in the temporal object.
    ///
    /// ## Returns
    /// The instant with the maximum value.
    #[doc(alias = "temporal_max_instant")]
    fn max_instant(&self) -> Self::TI {
        <Self::TI as TInstant>::from_inner(unsafe { meos_call!(meos_sys::temporal_max_instant(self.inner())) })
    }

    /// Returns the n-th instant in the temporal object.
    ///
    /// ## Arguments
    /// * `n` - The index (0-based).
    ///
    /// ## Return
    /// The n-th instant if exists, None otherwise.
    #[doc(alias = "temporal_instant_n")]
    fn instant_n(&self, n: i32) -> Option<Self::TI> {
        let result = unsafe { meos_call!(meos_sys::temporal_instant_n(self.inner(), n)) };
        if result.is_null() {
            None
        } else {
            Some(<Self::TI as TInstant>::from_inner(result))
        }
    }

    /// Returns the list of instants in the temporal object.
    ///
    /// ## Returns
    /// A list of instants.
    #[doc(alias = "temporal_instants")]
    fn instants(&self) -> Vec<Self::TI> {
        let mut count = 0;
        unsafe {
            let instants = meos_call!(meos_sys::temporal_instants(self.inner(), ptr::addr_of_mut!(count)));
            if instants.is_null() {
                return Vec::new();
            }
            // The values built below free the instants; `array` frees the array that holds them.
            let array = Owned::new(instants);
            std::slice::from_raw_parts(array.as_ptr(), count as usize)
                .iter()
                .map(|&instant| <Self::TI as TInstant>::from_inner(instant))
                .collect()
        }
    }

    /// Returns the number of timestamps in the temporal object.
    ///
    /// ## Returns
    /// The number of timestamps.
    #[doc(alias = "temporal_num_timestamps")]
    fn num_timestamps(&self) -> i32 {
        unsafe { meos_call!(meos_sys::temporal_num_timestamps(self.inner())) }
    }

    /// Returns the first timestamp in the temporal object.
    ///
    /// ## Returns
    /// The first timestamp.
    #[doc(alias = "temporal_start_timestampz")]
    #[deprecated(note = "use `start_timestamptz`")]
    fn start_timestamp(&self) -> DateTime<Utc> {
        from_meos_timestamp(unsafe { meos_call!(meos_sys::temporal_start_timestamptz(self.inner())) })
    }

    /// Returns the last timestamp in the temporal object.
    ///
    /// ## Returns
    /// The last timestamp.
    #[doc(alias = "temporal_end_timestampz")]
    #[deprecated(note = "use `end_timestamptz`")]
    fn end_timestamp(&self) -> DateTime<Utc> {
        from_meos_timestamp(unsafe { meos_call!(meos_sys::temporal_end_timestamptz(self.inner())) })
    }

    /// Returns the n-th timestamp in the temporal object.
    ///
    /// ## Arguments
    /// * `n` - The index (0-based).
    ///
    /// ## Returns
    /// The n-th timestamp if exists, None otherwise.
    #[doc(alias = "temporal_timestampz_n")]
    #[deprecated(note = "use `timestamptz_n`")]
    fn timestamp_n(&self, n: i32) -> Option<DateTime<Utc>> {
        let mut timestamp = 0;
        unsafe {
            let success =
                meos_call!(meos_sys::temporal_timestamptz_n(self.inner(), n, ptr::addr_of_mut!(timestamp)));
            if success {
                Some(from_meos_timestamp(timestamp))
            } else {
                None
            }
        }
    }

    /// Returns the list of timestamps in the temporal object.
    ///
    /// ## Returns
    /// A list of timestamps.
    #[doc(alias = "temporal_timestamps")]
    fn timestamps(&self) -> Vec<DateTime<Utc>> {
        let mut count = 0;
        let timestamps =
            unsafe { meos_call!(meos_sys::temporal_timestamps(self.inner(), ptr::addr_of_mut!(count))) };
        if timestamps.is_null() {
            return Vec::new();
        }
        let array = Owned::new(timestamps);
        unsafe {
            std::slice::from_raw_parts(array.as_ptr(), count as usize)
                .iter()
                .map(|&timestamp| from_meos_timestamp(timestamp))
                .collect()
        }
    }

    /// Returns the list of segments in the temporal object.
    ///
    /// ## Returns
    /// A list of segments.
    #[doc(alias = "temporal_segments")]
    fn segments(&self) -> Vec<Self::TS> {
        let mut count = 0;
        let segments =
            unsafe { meos_call!(meos_sys::temporal_segments(self.inner(), ptr::addr_of_mut!(count))) };
        if segments.is_null() {
            return Vec::new();
        }
        // The values built below free the segments; `array` frees the array that holds them.
        let array = Owned::new(segments);
        unsafe {
            std::slice::from_raw_parts(array.as_ptr(), count as usize)
                .iter()
                .map(|&segment| <Self::TS as TSequence>::from_inner(segment))
                .collect()
        }
    }

    // ------------------------- Transformations -------------------------------

    /// Returns a new `Temporal` object with the given interpolation.
    #[doc(alias = "temporal_set_interp")]
    #[deprecated(note = "use `set_interp`")]
    fn set_interpolation(&self, interpolation: TInterpolation) -> Self {
        Self::from_inner_as_temporal(unsafe {
            meos_call!(meos_sys::temporal_set_interp(self.inner(), interpolation as u32))
        })
    }

    /// Returns a new `Temporal` with the temporal dimension shifted by `delta`.
    ///
    /// ## Arguments
    /// * `delta` - `TimeDelta` to shift the temporal dimension.
    #[doc(alias = "temporal_shift_scale_time")]
    fn shift_time(&self, delta: TimeDelta) -> Self {
        self.shift_scale_time(Some(delta), None)
    }

    /// Returns a new `Temporal` scaled so the temporal dimension has duration `duration`.
    ///
    /// ## Arguments
    /// * `duration` - `TimeDelta` representing the new temporal duration.
    #[doc(alias = "temporal_shift_scale_time")]
    fn scale_time(&self, duration: TimeDelta) -> Self {
        self.shift_scale_time(None, Some(duration))
    }

    /// Returns a new `Temporal` with the time dimension shifted and scaled.
    ///
    /// ## Arguments
    /// * `shift` - `TimeDelta` to shift the time dimension.
    /// * `duration` - `TimeDelta` representing the new temporal duration.
    #[doc(alias = "temporal_shift_scale_time")]
    fn shift_scale_time(&self, shift: Option<TimeDelta>, duration: Option<TimeDelta>) -> Self {
        let d = {
            if let Some(d) = shift {
                &raw const *Box::new(create_interval(d))
            } else {
                std::ptr::null()
            }
        };

        let w = {
            if let Some(w) = duration {
                &raw const *Box::new(create_interval(w))
            } else {
                std::ptr::null()
            }
        };

        let modified = unsafe { meos_call!(meos_sys::temporal_shift_scale_time(self.inner(), d, w)) };
        Self::from_inner_as_temporal(modified)
    }

    /// Returns a new `Temporal` downsampled with respect to `duration`, or `None` if no sampling
    /// time falls within it. A sequence set sampled with discrete interpolation is a sequence.
    ///
    /// ## Arguments
    /// * `duration` - `TimeDelta` of the temporal tiles.
    /// * `start` - Start time of the temporal tiles.
    /// * `interpolation`- Interpolation of the resulting temporal object.
    #[doc(alias = "temporal_tsample")]
    #[deprecated(note = "use `tsample`")]
    fn temporal_sample<Tz: TimeZone>(
        self,
        duration: TimeDelta,
        start: DateTime<Tz>,
        interpolation: TInterpolation,
    ) -> Option<Self::Enum> {
        let interval = create_interval(duration);
        factory_or_none::<Self::Enum>(unsafe {
            meos_call!(meos_sys::temporal_tsample(
                self.inner(),
                ptr::addr_of!(interval),
                to_meos_timestamp(&start),
                interpolation as u32,
            ))
        })
    }

    /// Returns a new `Temporal` with precision reduced to `duration`.
    ///
    /// ## Arguments
    /// * `duration` - `TimeDelta` of the temporal tiles.
    /// * `start` - Start time of the temporal tiles.
    #[doc(alias = "temporal_tprecision")]
    fn temporal_precision<Tz: TimeZone>(self, duration: TimeDelta, start: DateTime<Tz>) -> Self {
        let interval = create_interval(duration);
        Self::from_inner_as_temporal(unsafe {
            meos_call!(meos_sys::temporal_tprecision(
                self.inner(),
                ptr::addr_of!(interval),
                to_meos_timestamp(&start),
            ))
        })
    }

    /// Converts `self` into a `TInstant`.
    #[doc(alias = "temporal_to_instant")]
    #[deprecated(note = "use `as_tinstant`")]
    fn to_instant(&self) -> Self::TI {
        TInstant::from_inner(unsafe { meos_call!(meos_sys::temporal_as_tinstant(self.inner())) })
    }

    /// Converts `self` into a `TSequence`.
    ///
    /// ## Arguments
    /// * `interpolation` - The interpolation type for the sequence.
    #[doc(alias = "temporal_to_tsequence")]
    fn to_sequence(&self, interpolation: TInterpolation) -> Self::TS {
        TSequence::from_inner(unsafe {
            meos_call!(meos_sys::temporal_tsequence(self.inner(), interpolation as u32))
        })
    }

    /// Converts `self` into a `TSequenceSet`.
    ///
    /// ## Arguments
    /// * `interpolation` - The interpolation type for the sequence set.
    #[doc(alias = "temporal_to_tsequenceset")]
    fn to_sequence_set(&self, interpolation: TInterpolation) -> Self::TSS {
        TSequenceSet::from_inner(unsafe {
            meos_call!(meos_sys::temporal_tsequenceset(self.inner(), interpolation as u32))
        })
    }

    // ------------------------- Modifications ---------------------------------

    /// Appends `instant` to `self`.
    ///
    /// ## Arguments
    /// * `instant` - Instant to append.
    /// * `max_dist` - Maximum distance for defining a gap.
    /// * `max_time` - Maximum time for defining a gap.
    #[doc(alias = "temporal_append_tinstant")]
    fn append_instant(
        self,
        instant: Self::TI,
        interpolation: TInterpolation,
        max_dist: Option<f64>,
        max_time: Option<TimeDelta>,
    ) -> Self::Enum {
        let td = create_interval(max_time.unwrap_or_default());
        let max_time_ptr = if max_time.is_some() {
            ptr::addr_of!(td)
        } else {
            ptr::null()
        };
        factory::<Self::Enum>(unsafe {
            meos_call!(meos_sys::temporal_append_tinstant(
                self.inner().cast_mut(),
                instant.inner_as_tinstant(),
                interpolation as u32,
                max_dist.unwrap_or_default(),
                max_time_ptr,
                false,
            ))
        })
    }

    /// Appends `sequence` to `self`.
    ///
    /// ## Arguments
    /// * `sequence` - Sequence to append.
    #[doc(alias = "temporal_append_tsequence")]
    fn append_sequence(&self, sequence: Self::TS) -> Self::Enum {
        factory::<Self::Enum>(unsafe {
            meos_call!(meos_sys::temporal_append_tsequence(
                self.inner().cast_mut(),
                sequence.inner_as_tsequence(),
                false,
            ))
        })
    }

    /// Merges `self` with `other`.
    ///
    /// ## Arguments
    /// * `other` - Another temporal object
    #[doc(alias = "temporal_merge")]
    #[deprecated(note = "use `merge`")]
    fn merge_other(&self, other: &impl Temporal<Enum = Self::Enum>) -> Self::Enum {
        factory::<Self::Enum>(unsafe { meos_call!(meos_sys::temporal_merge(self.inner(), other.inner())) })
    }

    /// Inserts `other` into `self`.
    ///
    /// ## Arguments
    /// * `other` - Temporal object to insert.
    /// * `connect` - Whether to connect inserted elements with existing ones.
    #[doc(alias = "temporal_insert")]
    fn insert(&self, other: &impl Temporal<Enum = Self::Enum>, connect: bool) -> Self::Enum {
        factory::<Self::Enum>(unsafe {
            meos_call!(meos_sys::temporal_insert(self.inner(), other.inner(), connect))
        })
    }

    /// Updates `self` with `other`.
    ///
    /// ## Arguments
    /// * `other` - Temporal object to update with.
    /// * `connect` - Whether to connect updated elements with existing ones.
    #[doc(alias = "temporal_update")]
    fn update(&self, other: &impl Temporal<Enum = Self::Enum>, connect: bool) -> Self::Enum {
        factory::<Self::Enum>(unsafe {
            meos_call!(meos_sys::temporal_update(self.inner(), other.inner(), connect))
        })
    }

    /// Deletes elements from `self` at `other`, or `None` if nothing is left.
    ///
    /// ## Arguments
    /// * `other` - Time object specifying the elements to delete.
    /// * `connect` - Whether to connect the potential gaps generated by the deletions.
    #[doc(alias = "temporal_delete_timestamptz")]
    #[deprecated(note = "use `delete_timestamptz`")]
    fn delete_at_timestamp<Tz: TimeZone>(
        &self,
        other: DateTime<Tz>,
        connect: bool,
    ) -> Option<Self::Enum> {
        factory_or_none::<Self::Enum>(unsafe {
            meos_call!(meos_sys::temporal_delete_timestamptz(self.inner(), to_meos_timestamp(&other), connect))
        })
    }

    /// Deletes elements from `self` at `time_span`, or `None` if nothing is left.
    ///
    /// ## Arguments
    /// * `time_span` - Time span object specifying the elements to delete.
    /// * `connect` - Whether to connect the potential gaps generated by the deletions.
    #[doc(alias = "temporal_delete_tstzspan")]
    #[deprecated(note = "use `delete_tstzspan`")]
    fn delete_at_tstz_span(&self, time_span: TsTzSpan, connect: bool) -> Option<Self::Enum> {
        factory_or_none::<Self::Enum>(unsafe {
            meos_call!(meos_sys::temporal_delete_tstzspan(self.inner(), time_span.inner(), connect))
        })
    }

    /// Deletes elements from `self` at `time_span_set`, or `None` if nothing is left.
    ///
    /// ## Arguments
    /// * `time_span_set` - Time span set object specifying the elements to delete.
    /// * `connect` - Whether to connect the potential gaps generated by the deletions.
    #[doc(alias = "temporal_delete_tstzspanset")]
    #[deprecated(note = "use `delete_tstzspanset`")]
    fn delete_at_tstz_span_set(
        &self,
        time_span_set: TsTzSpanSet,
        connect: bool,
    ) -> Option<Self::Enum> {
        factory_or_none::<Self::Enum>(unsafe {
            meos_call!(meos_sys::temporal_delete_tstzspanset(self.inner(), time_span_set.inner(), connect))
        })
    }

    // ------------------------- Restrictions ----------------------------------

    /// Returns a new temporal object with values restricted to the time `other`, or `None` if
    /// `self` has no value then.
    ///
    /// ## Arguments
    /// * `other` - A timestamp to restrict the values to.
    #[doc(alias = "temporal_at_timestamptz")]
    #[deprecated(note = "use `at_timestamptz`")]
    fn at_timestamp<Tz: TimeZone>(&self, other: DateTime<Tz>) -> Option<Self::TI> {
        factory_or_none::<Self::TI>(unsafe {
            meos_call!(meos_sys::temporal_at_timestamptz(self.inner(), to_meos_timestamp(&other)))
        })
    }

    /// Returns a new temporal object with values restricted to the time `time_span`, or `None`
    /// if `self` has no value then.
    ///
    /// ## Arguments
    /// * `time_span` - A time span to restrict the values to.
    #[doc(alias = "temporal_at_tstzspan")]
    #[deprecated(note = "use `at_tstzspan`")]
    fn at_tstz_span(&self, time_span: TsTzSpan) -> Option<Self> {
        factory_or_none::<Self>(unsafe {
            meos_call!(meos_sys::temporal_at_tstzspan(self.inner(), time_span.inner()))
        })
    }

    /// Returns a new temporal object with values restricted to the time `time_span_set`, or
    /// `None` if `self` has no value then. The result of a continuous sequence is a sequence set.
    ///
    /// ## Arguments
    /// * `time_span_set` - A time span set to restrict the values to.
    #[doc(alias = "temporal_at_tstzspanset")]
    #[deprecated(note = "use `at_tstzspanset`")]
    fn at_tstz_span_set(&self, time_span_set: TsTzSpanSet) -> Option<Self::Enum> {
        factory_or_none::<Self::Enum>(unsafe {
            meos_call!(meos_sys::temporal_at_tstzspanset(self.inner(), time_span_set.inner()))
        })
    }

    /// Returns a new temporal object containing the times `self` is at `value`.
    fn at_value(&self, value: &Self::Type) -> Option<Self::Enum>;

    /// Returns a new temporal object containing the times `self` is in any of the values of `values`.
    fn at_values(&self, values: &[Self::Type]) -> Option<Self::Enum>;

    /// Returns a new temporal object with values at `timestamp` removed, or `None` if none are
    /// left.
    ///
    /// ## Arguments
    /// * `timestamp` - A timestamp specifying the values to remove.
    #[doc(alias = "temporal_minus_timestampz")]
    #[deprecated(note = "use `minus_timestamptz`")]
    fn minus_timestamp<Tz: TimeZone>(&self, timestamp: DateTime<Tz>) -> Option<Self::Enum> {
        factory_or_none::<Self::Enum>(unsafe {
            meos_call!(meos_sys::temporal_minus_timestamptz(self.inner(), to_meos_timestamp(&timestamp)))
        })
    }

    /// Returns a new temporal object with values at any of the values of `timestamps` removed, or
    /// `None` if none are left.
    ///
    /// ## Arguments
    /// * `timestamps` - A timestamp specifying the values to remove.
    #[doc(alias = "temporal_minus_tstzset")]
    fn minus_timestamp_set<Tz: TimeZone>(&self, timestamps: &[DateTime<Tz>]) -> Option<Self::Enum> {
        let timestamps: Vec<_> = timestamps.iter().map(to_meos_timestamp).collect();
        let set = Owned::new(unsafe {
            meos_call!(meos_sys::tstzset_make(
                timestamps.as_ptr(),
                timestamps.len() as i32
            ))
        });
        factory_or_none::<Self::Enum>(unsafe {
            meos_call!(meos_sys::temporal_minus_tstzset(self.inner(), set.as_ptr()))
        })
    }

    /// Returns a new temporal object with values at `time_span` removed, or `None` if none are
    /// left.
    ///
    /// ## Arguments
    /// * `time_span` - A time span specifying the values to remove.
    #[doc(alias = "temporal_minus_tstzspan")]
    #[deprecated(note = "use `minus_tstzspan`")]
    fn minus_tstz_span(&self, time_span: TsTzSpan) -> Option<Self::Enum> {
        factory_or_none::<Self::Enum>(unsafe {
            meos_call!(meos_sys::temporal_minus_tstzspan(self.inner(), time_span.inner()))
        })
    }

    /// Returns a new temporal object with values at `time_span_set` removed, or `None` if none
    /// are left.
    ///
    /// ## Arguments
    /// * `time_span_set` - A time span set specifying the values to remove.
    #[doc(alias = "temporal_minus_tstzspanset")]
    #[deprecated(note = "use `minus_tstzspanset`")]
    fn minus_tstz_span_set(&self, time_span_set: TsTzSpanSet) -> Option<Self::Enum> {
        factory_or_none::<Self::Enum>(unsafe {
            meos_call!(meos_sys::temporal_minus_tstzspanset(self.inner(), time_span_set.inner()))
        })
    }

    /// Returns a new temporal object containing the times `self` is not at `value`, or `None` if
    /// `self` is always at `value`.
    fn minus_value(&self, value: &Self::Type) -> Option<Self::Enum>;

    /// Returns a new temporal object containing the times `self` is not at `values`, or `None` if
    /// `self` is always at one of them.
    fn minus_values(&self, values: &[Self::Type]) -> Option<Self::Enum>;

    // ------------------------- Topological Operations ------------------------

    /// Returns whether the time span of `self` is adjacent to the time span of `other`.
    ///
    /// ## Arguments
    /// * `other` - A temporal object to compare.
    ///
    /// See also:
    ///     `Collection.is_adjacent`, which compares the bounding boxes
    #[doc(alias = "adjacent_temporal_temporal")]
    fn is_temporally_adjacent(&self, other: &impl Temporal<Enum = Self::Enum>) -> bool {
        unsafe {
            meos_call!(meos_sys::adjacent_temporal_temporal(
                self.inner(),
                other.inner()
            ))
        }
    }

    /// Returns whether the time span of `self` is contained in the time span of `other`.
    ///
    /// ## Arguments
    /// * `other` - A temporal object to compare.
    ///
    /// See also:
    ///     `Collection.is_contained_in`, which compares the bounding boxes
    #[doc(alias = "contained_temporal_temporal")]
    fn is_temporally_contained_in(&self, other: &impl Temporal<Enum = Self::Enum>) -> bool {
        unsafe {
            meos_call!(meos_sys::contained_temporal_temporal(
                self.inner(),
                other.inner()
            ))
        }
    }

    /// Returns whether the time span of `self` contains the time span of `other`.
    ///
    /// ## Arguments
    /// * `other` - A temporal object to compare.
    #[doc(alias = "contains_temporal_temporal")]
    fn temporally_contains(&self, other: &impl Temporal<Enum = Self::Enum>) -> bool {
        unsafe {
            meos_call!(meos_sys::contains_temporal_temporal(
                self.inner(),
                other.inner()
            ))
        }
    }

    /// Returns whether the time span of `self` overlaps the time span of `other`.
    ///
    /// ## Arguments
    /// * `other` - A temporal object to compare.
    ///
    /// See also:
    ///     `Collection.overlaps`, which compares the bounding boxes
    #[doc(alias = "overlaps_temporal_temporal")]
    fn temporally_overlaps(&self, other: &impl Temporal<Enum = Self::Enum>) -> bool {
        unsafe {
            meos_call!(meos_sys::overlaps_temporal_temporal(
                self.inner(),
                other.inner()
            ))
        }
    }

    // ------------------------- Position Operations ---------------------------
    /// Returns whether `self` is before `other`.
    ///
    /// ## Arguments
    /// * `other` - A time or temporal object to compare.
    ///
    /// ## Returns
    /// True if `self` is before `other`, False otherwise.
    ///
    /// See also:
    ///     `TsTzSpan.is_left`
    #[doc(alias = "before_temporal_temporal")]
    #[deprecated(note = "use `before`")]
    fn is_before(&self, other: &impl Temporal<Enum = Self::Enum>) -> bool {
        unsafe { meos_call!(meos_sys::before_temporal_temporal(self.inner(), other.inner())) }
    }

    /// Returns whether `self` is before `other` allowing overlap.
    ///
    /// ## Arguments
    /// * `other` - A time or temporal object to compare.
    ///
    /// ## Returns
    /// True if `self` is before `other` allowing overlap, False otherwise.
    ///
    /// See also:
    ///     `TsTzSpan.is_over_or_left`
    #[doc(alias = "overbefore_temporal_temporal")]
    #[deprecated(note = "use `overbefore`")]
    fn is_over_or_before(&self, other: &impl Temporal<Enum = Self::Enum>) -> bool {
        unsafe { meos_call!(meos_sys::overbefore_temporal_temporal(self.inner(), other.inner())) }
    }

    /// Returns whether `self` is after `other`.
    ///
    /// ## Arguments
    /// * `other` - A time or temporal object to compare.
    ///
    /// ## Returns
    /// True if `self` is after `other`, False otherwise.
    ///
    /// See also:
    ///     `TsTzSpan.is_right`
    #[doc(alias = "after_temporal_temporal")]
    #[deprecated(note = "use `after`")]
    fn is_after(&self, other: &impl Temporal<Enum = Self::Enum>) -> bool {
        unsafe { meos_call!(meos_sys::after_temporal_temporal(self.inner(), other.inner())) }
    }

    /// Returns whether `self` is after `other` allowing overlap.
    ///
    /// ## Arguments
    /// * `other` - A time or temporal object to compare.
    ///
    /// ## Returns
    /// True if `self` is after `other` allowing overlap, False otherwise.
    ///
    /// See also:
    ///     `TsTzSpan.is_over_or_right`
    #[doc(alias = "overafter_temporal_temporal")]
    #[deprecated(note = "use `overafter`")]
    fn is_over_or_after(&self, other: &impl Temporal<Enum = Self::Enum>) -> bool {
        unsafe { meos_call!(meos_sys::overafter_temporal_temporal(self.inner(), other.inner())) }
    }

    // ------------------------- Similarity Operations -------------------------
    /// Returns the Frechet distance between `self` and `other`.
    ///
    /// ## Arguments
    /// * `other` - A temporal object to compare.
    ///
    /// ## Returns
    /// A float with the Frechet distance.
    #[doc(alias = "temporal_frechet_distance")]
    fn frechet_distance(&self, other: &impl Temporal<Enum = Self::Enum>) -> f64 {
        unsafe { meos_call!(meos_sys::temporal_frechet_distance(self.inner(), other.inner(), true)) }
    }

    /// Returns the Dynamic Time Warp distance between `self` and `other`.
    ///
    /// ## Arguments
    /// * `other` - A temporal object to compare.
    ///
    /// ## Returns
    /// A float with the Dynamic Time Warp distance.
    #[doc(alias = "temporal_dyn_time_warp_distance")]
    fn dyntimewarp_distance(&self, other: &impl Temporal<Enum = Self::Enum>) -> f64 {
        unsafe { meos_call!(meos_sys::temporal_dyn_time_warp_distance(self.inner(), other.inner(), true)) }
    }

    /// Returns the Hausdorff distance between `self` and `other`.
    ///
    /// ## Arguments
    /// * `other` - A temporal object to compare.
    ///
    /// ## Returns
    /// A float with the Hausdorff distance.
    #[doc(alias = "temporal_hausdorff_distance")]
    fn hausdorff_distance(&self, other: &impl Temporal<Enum = Self::Enum>) -> f64 {
        unsafe { meos_call!(meos_sys::temporal_hausdorff_distance(self.inner(), other.inner(), true)) }
    }

    // ------------------------- Split Operations ------------------------------
    /// Splits the temporal object into multiple pieces based on the given duration.
    ///
    /// ## Arguments
    /// * `duration` - Duration of each temporal tile.
    /// * `start` - Start time for the tiles.
    ///
    /// ## Returns
    /// A list of temporal objects representing the split tiles.
    #[doc(alias = "temporal_time_split")]
    fn time_split<Tz: TimeZone>(&self, duration: TimeDelta, start: DateTime<Tz>) -> Vec<Self> {
        let duration = create_interval(duration);
        let start = to_meos_timestamp(&start);
        let mut count = 0;
        // MEOS writes the start of each bin through this pointer, to an array it allocates.
        let mut bins: *mut meos_sys::TimestampTz = ptr::null_mut();
        let temps = unsafe {
            meos_call!(meos_sys::temporal_time_split(
                self.inner(),
                ptr::addr_of!(duration),
                start,
                true,
                ptr::addr_of_mut!(bins),
                ptr::addr_of_mut!(count),
            ))
        };
        unsafe { meos_sys::meos_free(bins.cast()) };
        if temps.is_null() {
            return Vec::new();
        }
        // The values built below free the fragments; `array` frees the array that holds them.
        let array = Owned::new(temps);
        unsafe {
            std::slice::from_raw_parts(array.as_ptr(), count as usize)
                .iter()
                .map(|&t| Temporal::from_inner_as_temporal(t))
                .collect()
        }
    }

    /// Splits the temporal object into `n` equal-duration parts.
    ///
    /// ## Arguments
    /// * `n` - Number of parts to split into.
    ///
    /// ## Returns
    /// A list of temporal objects representing the split parts.
    #[allow(deprecated)]
    fn time_split_n(&self, n: usize) -> Vec<Self> {
        let start = self.start_timestamp();
        let duration = (self.end_timestamp() - start) / n as i32;
        self.time_split(duration, start)
    }

    /// Extracts the subsequences where the object stays within a certain distance for a specified duration.
    ///
    /// ## Arguments
    /// * `max_distance` - Maximum distance of a stop.
    /// * `min_duration` - Minimum duration of a stop.
    ///
    /// ## Returns
    /// A sequence set of stops, or `None` if there are none.
    #[doc(alias = "temporal_stops")]
    fn stops(&self, max_distance: f64, min_duration: TimeDelta) -> Option<Self::TSS> {
        let interval = create_interval(min_duration);
        let stops = unsafe {
            meos_call!(meos_sys::temporal_stops(
                self.inner(),
                max_distance,
                ptr::addr_of!(interval),
            ))
        };
        factory_or_none::<Self::TSS>(stops.cast())
    }

    /// Returns whether the values of `self` are always equal to `other`.
    ///
    /// ## Arguments
    ///
    /// * `other` - Another temporal instance to compare against.
    ///
    /// ## Returns
    ///
    /// `true` if the values of `self` are always equal to `other`, `false` otherwise.
    #[doc(alias = "always_eq_temporal_temporal")]
    fn always_eq(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<bool> {
        let result = unsafe { meos_call!(meos_sys::always_eq_temporal_temporal(self.inner(), other.inner())) };
        if meos_sys::no_answer::always_eq_temporal_temporal(result) {
            None
        } else {
            Some(result == 1)
        }
    }

    /// Returns whether the values of `self` are always not equal to `other`.
    ///
    /// ## Arguments
    ///
    /// * `other` - Another temporal instance to compare against.
    ///
    /// ## Returns
    ///
    /// `true` if the values of `self` are always not equal to `other`, `false` otherwise.
    #[doc(alias = "always_ne_temporal_temporal")]
    fn always_ne(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<bool> {
        let result = unsafe { meos_call!(meos_sys::always_ne_temporal_temporal(self.inner(), other.inner())) };
        if meos_sys::no_answer::always_ne_temporal_temporal(result) {
            None
        } else {
            Some(result == 1)
        }
    }

    /// Returns whether the values of `self` are ever equal to `other`.
    ///
    /// ## Arguments
    ///
    /// * `other` - Another temporal instance to compare against.
    ///
    /// ## Returns
    ///
    /// `true` if the values of `self` are ever equal to `other`, `false` otherwise.
    #[doc(alias = "ever_eq_temporal_temporal")]
    fn ever_eq(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<bool> {
        let result = unsafe { meos_call!(meos_sys::ever_eq_temporal_temporal(self.inner(), other.inner())) };
        if meos_sys::no_answer::ever_eq_temporal_temporal(result) {
            None
        } else {
            Some(result == 1)
        }
    }

    /// Returns whether the values of `self` are ever not equal to `other`.
    ///
    /// ## Arguments
    ///
    /// * `other` - Another temporal instance to compare against.
    ///
    /// ## Returns
    ///
    /// `true` if the values of `self` are ever not equal to `other`, `false` otherwise.
    #[doc(alias = "ever_ne_temporal_temporal")]
    fn ever_ne(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<bool> {
        let result = unsafe { meos_call!(meos_sys::ever_ne_temporal_temporal(self.inner(), other.inner())) };
        if meos_sys::no_answer::ever_ne_temporal_temporal(result) {
            None
        } else {
            Some(result == 1)
        }
    }

    /// Returns whether the values of `self` are always equal to `value`.
    ///
    /// ## Arguments
    ///
    /// * `value` - Value to compare against.
    ///
    /// ## Returns
    ///
    /// `true` if the values of `self` are always equal to `value`, `false` otherwise.
    #[deprecated(note = "use `a_equal`")]
    fn always_eq_value(&self, value: &Self::Type) -> Option<bool>;

    /// Returns whether the values of `self` are always not equal to `value`.
    ///
    /// ## Arguments
    ///
    /// * `value` - Value to compare against.
    ///
    /// ## Returns
    ///
    /// `true` if the values of `self` are always not equal to `value`, `false` otherwise.
    #[deprecated(note = "use `a_not_equal`")]
    fn always_ne_value(&self, value: &Self::Type) -> Option<bool>;

    /// Returns whether the values of `self` are ever equal to `value`.
    ///
    /// ## Arguments
    ///
    /// * `value` - Value to compare against.
    ///
    /// ## Returns
    ///
    /// `true` if the values of `self` are ever equal to `value`, `false` otherwise.
    #[deprecated(note = "use `e_equal`")]
    fn ever_eq_value(&self, value: &Self::Type) -> Option<bool>;

    /// Returns whether the values of `self` are ever not equal to `value`.
    ///
    /// ## Arguments
    ///
    /// * `value` - Value to compare against.
    ///
    /// ## Returns
    ///
    /// `true` if the values of `self` are ever not equal to `value`, `false` otherwise.
    #[deprecated(note = "use `e_not_equal`")]
    fn ever_ne_value(&self, value: &Self::Type) -> Option<bool>;

    /// Returns a `TBool` representing whether `self` is equal to `other` accross time.
    ///
    /// ## Arguments
    ///
    /// * `other` - A reference to another temporal object to compare with.
    ///
    /// ## Returns
    ///
    /// A temporal boolean indicating if `self` is equal to `other`, or `None` if they share no
    /// time.
    #[deprecated(note = "use `t_equal`")]
    fn temporal_eq(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<TBool> {
        factory_or_none::<TBool>(unsafe {
            meos_call!(meos_sys::teq_temporal_temporal(self.inner(), other.inner()))
        })
    }

    /// Returns a `TBool` representing whether `self` is not equal to `other` accross time.
    ///
    /// ## Arguments
    ///
    /// * `other` - A reference to another temporal object to compare with.
    ///
    /// ## Returns
    ///
    /// A temporal boolean indicating if `self` is not equal to `other`, or `None` if they share no
    /// time.
    #[deprecated(note = "use `t_not_equal`")]
    fn temporal_ne(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<TBool> {
        factory_or_none::<TBool>(unsafe {
            meos_call!(meos_sys::tne_temporal_temporal(self.inner(), other.inner()))
        })
    }

    /// Returns a `TBool` representing whether `self` is equal to the given value accross time.
    ///
    /// ## Arguments
    ///
    /// * `other` - A reference to a value to compare with.
    ///
    /// ## Returns
    ///
    /// A temporal boolean indicating if `self` is equal to the given value.
    #[deprecated(note = "use `t_equal`")]
    fn temporal_eq_value(&self, other: &Self::Type) -> TBool;

    /// Returns a `TBool` representing whether `self` is not equal to the given value accross time.
    ///
    /// ## Arguments
    ///
    /// * `other` - A reference to a value to compare with.
    ///
    /// ## Returns
    ///
    /// A temporal boolean indicating if `self` is not equal to the given value.
    #[deprecated(note = "use `t_not_equal`")]
    fn temporal_ne_value(&self, other: &Self::Type) -> TBool;
}

pub trait OrderedTemporal: Temporal {
    /// Returns the minimum value of the temporal object.
    ///
    /// ## Returns
    /// The minimum value.
    fn min_value(&self) -> Self::Type;

    /// Returns the maximum value of the temporal object.
    ///
    /// ## Returns
    /// The maximum value.
    fn max_value(&self) -> Self::Type;

    /// Returns a new temporal object containing the times `self` is at its minimum value, or
    /// `None` if it only reaches it at an exclusive bound. The result of a continuous sequence is
    /// a sequence set.
    fn at_min(&self) -> Option<Self::Enum> {
        factory_or_none::<Self::Enum>(unsafe {
            meos_call!(meos_sys::temporal_at_min(self.inner()))
        })
    }

    /// Returns a new temporal object containing the times `self` is at its maximum value, or
    /// `None` if it only reaches it at an exclusive bound. The result of a continuous sequence is
    /// a sequence set.
    fn at_max(&self) -> Option<Self::Enum> {
        factory_or_none::<Self::Enum>(unsafe {
            meos_call!(meos_sys::temporal_at_max(self.inner()))
        })
    }
    /// Returns a new temporal object containing the times `self` is not at its minimum value, or
    /// `None` if `self` is constant.
    fn minus_min(&self) -> Option<Self::Enum> {
        factory_or_none::<Self::Enum>(unsafe {
            meos_call!(meos_sys::temporal_minus_min(self.inner()))
        })
    }

    /// Returns a new temporal object containing the times `self` is not at its maximum value, or
    /// `None` if `self` is constant.
    fn minus_max(&self) -> Option<Self::Enum> {
        factory_or_none::<Self::Enum>(unsafe {
            meos_call!(meos_sys::temporal_minus_max(self.inner()))
        })
    }

    /// Returns a `TBool` representing whether `self` is greater than `other` accross time.
    ///
    /// ## Arguments
    ///
    /// * `other` - A reference to another temporal object to compare with.
    ///
    /// ## Returns
    ///
    /// A temporal boolean indicating if `self` is greater than `other`, or `None` if they share no
    /// time.
    #[deprecated(note = "use `t_greater_than`")]
    fn temporal_gt(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<TBool> {
        factory_or_none::<TBool>(unsafe {
            meos_call!(meos_sys::tgt_temporal_temporal(self.inner(), other.inner()))
        })
    }

    /// Returns a `TBool` representing whether `self` is greater than or equal to `other` accross time.
    ///
    /// ## Arguments
    ///
    /// * `other` - A reference to another temporal object to compare with.
    ///
    /// ## Returns
    ///
    /// A temporal boolean indicating if `self` is greater than or equal to `other`, or `None` if
    /// they share no time.
    #[deprecated(note = "use `t_greater_equal`")]
    fn temporal_ge(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<TBool> {
        factory_or_none::<TBool>(unsafe {
            meos_call!(meos_sys::tge_temporal_temporal(self.inner(), other.inner()))
        })
    }

    /// Returns a `TBool` representing whether `self` is less than `other` accross time.
    ///
    /// ## Arguments
    ///
    /// * `other` - A reference to another temporal object to compare with.
    ///
    /// ## Returns
    ///
    /// A temporal boolean indicating if `self` is less than `other`, or `None` if they share no
    /// time.
    #[deprecated(note = "use `t_less_than`")]
    fn temporal_lt(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<TBool> {
        factory_or_none::<TBool>(unsafe {
            meos_call!(meos_sys::tlt_temporal_temporal(self.inner(), other.inner()))
        })
    }

    /// Returns a `TBool` representing whether `self` is less than or equal to `other` accross time.
    ///
    /// ## Arguments
    ///
    /// * `other` - A reference to another temporal object to compare with.
    ///
    /// ## Returns
    ///
    /// A temporal boolean indicating if `self` is less than or equal to `other`, or `None` if they
    /// share no time.
    #[deprecated(note = "use `t_less_equal`")]
    fn temporal_le(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<TBool> {
        factory_or_none::<TBool>(unsafe {
            meos_call!(meos_sys::tle_temporal_temporal(self.inner(), other.inner()))
        })
    }

    /// Returns a `TBool` representing whether `self` is greater than the given value accross time.
    ///
    /// ## Arguments
    ///
    /// * `other` - A reference to a value to compare with.
    ///
    /// ## Returns
    ///
    /// A temporal boolean indicating if `self` is greater than the given value.
    #[deprecated(note = "use `t_greater_than`")]
    fn temporal_gt_value(&self, other: &Self::Type) -> TBool;

    /// Returns a `TBool` representing whether `self` is greater than or equal to the given value accross time.
    ///
    /// ## Arguments
    ///
    /// * `other` - A reference to a value to compare with.
    ///
    /// ## Returns
    ///
    /// A temporal boolean indicating if `self` is greater than or equal to the given value.
    #[deprecated(note = "use `t_greater_equal`")]
    fn temporal_ge_value(&self, other: &Self::Type) -> TBool;

    /// Returns a `TBool` representing whether `self` is less than the given value accross time.
    ///
    /// ## Arguments
    ///
    /// * `other` - A reference to a value to compare with.
    ///
    /// ## Returns
    ///
    /// A temporal boolean indicating if `self` is less than the given value.
    #[deprecated(note = "use `t_less_than`")]
    fn temporal_lt_value(&self, other: &Self::Type) -> TBool;

    /// Returns a `TBool` representing whether `self` is less than or equal to the given value accross time.
    ///
    /// ## Arguments
    ///
    /// * `other` - A reference to a value to compare with.
    ///
    /// ## Returns
    ///
    /// A temporal boolean indicating if `self` is less than or equal to the given value.
    #[deprecated(note = "use `t_less_equal`")]
    fn temporal_le_value(&self, other: &Self::Type) -> TBool;

    /// Returns whether the values of `self` are always less than `other`.
    ///
    /// ## Arguments
    ///
    /// * `other` - Another temporal instance to compare against.
    ///
    /// ## Returns
    ///
    /// `true` if the values of `self` are always less than `other`, `false` otherwise.
    #[doc(alias = "always_lt_temporal_temporal")]
    fn always_lt(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<bool> {
        let result = unsafe { meos_call!(meos_sys::always_lt_temporal_temporal(self.inner(), other.inner())) };
        if meos_sys::no_answer::always_lt_temporal_temporal(result) {
            None
        } else {
            Some(result == 1)
        }
    }

    /// Returns whether the values of `self` are always less than or equal to `other`.
    ///
    /// ## Arguments
    ///
    /// * `other` - Another temporal instance to compare against.
    ///
    /// ## Returns
    ///
    /// `true` if the values of `self` are always less than or equal to `other`, `false` otherwise.
    #[doc(alias = "always_le_temporal_temporal")]
    fn always_le(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<bool> {
        let result = unsafe { meos_call!(meos_sys::always_le_temporal_temporal(self.inner(), other.inner())) };
        if meos_sys::no_answer::always_le_temporal_temporal(result) {
            None
        } else {
            Some(result == 1)
        }
    }

    /// Returns whether the values of `self` are always greater than or equal to `other`.
    ///
    /// ## Arguments
    ///
    /// * `other` - Another temporal instance to compare against.
    ///
    /// ## Returns
    ///
    /// `true` if the values of `self` are always greater than or equal to `other`, `false` otherwise.
    #[doc(alias = "always_ge_temporal_temporal")]
    fn always_ge(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<bool> {
        let result = unsafe { meos_call!(meos_sys::always_ge_temporal_temporal(self.inner(), other.inner())) };
        if meos_sys::no_answer::always_ge_temporal_temporal(result) {
            None
        } else {
            Some(result == 1)
        }
    }

    /// Returns whether the values of `self` are always greater than `other`.
    ///
    /// ## Arguments
    ///
    /// * `other` - Another temporal instance to compare against.
    ///
    /// ## Returns
    ///
    /// `true` if the values of `self` are always greater than `other`, `false` otherwise.
    #[doc(alias = "always_gt_temporal_temporal")]
    fn always_gt(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<bool> {
        let result = unsafe { meos_call!(meos_sys::always_gt_temporal_temporal(self.inner(), other.inner())) };
        if meos_sys::no_answer::always_gt_temporal_temporal(result) {
            None
        } else {
            Some(result == 1)
        }
    }
    /// Returns whether the values of `self` are ever less than `other`.
    ///
    /// ## Arguments
    ///
    /// * `other` - Another temporal instance to compare against.
    ///
    /// ## Returns
    ///
    /// `true` if the values of `self` are ever less than `other`, `false` otherwise.
    #[doc(alias = "ever_lt_temporal_temporal")]
    fn ever_lt(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<bool> {
        let result = unsafe { meos_call!(meos_sys::ever_lt_temporal_temporal(self.inner(), other.inner())) };
        if meos_sys::no_answer::ever_lt_temporal_temporal(result) {
            None
        } else {
            Some(result == 1)
        }
    }
    /// Returns whether the values of `self` are ever less than or equal to `other`.
    ///
    /// ## Arguments
    ///
    /// * `other` - Another temporal instance to compare against.
    ///
    /// ## Returns
    ///
    /// `true` if the values of `self` are ever less than or equal to `other`, `false` otherwise.
    #[doc(alias = "ever_le_temporal_temporal")]
    fn ever_le(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<bool> {
        let result = unsafe { meos_call!(meos_sys::ever_le_temporal_temporal(self.inner(), other.inner())) };
        if meos_sys::no_answer::ever_le_temporal_temporal(result) {
            None
        } else {
            Some(result == 1)
        }
    }

    /// Returns whether the values of `self` are ever greater than or equal to `other`.
    ///
    /// ## Arguments
    ///
    /// * `other` - Another temporal instance to compare against.
    ///
    /// ## Returns
    ///
    /// `true` if the values of `self` are ever greater than or equal to `other`, `false` otherwise.
    #[doc(alias = "ever_ge_temporal_temporal")]
    fn ever_ge(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<bool> {
        let result = unsafe { meos_call!(meos_sys::ever_ge_temporal_temporal(self.inner(), other.inner())) };
        if meos_sys::no_answer::ever_ge_temporal_temporal(result) {
            None
        } else {
            Some(result == 1)
        }
    }

    /// Returns whether the values of `self` are ever greater than `other`.
    ///
    /// ## Arguments
    ///
    /// * `other` - Another temporal instance to compare against.
    ///
    /// ## Returns
    ///
    /// `true` if the values of `self` are ever greater than `other`, `false` otherwise.
    #[doc(alias = "ever_gt_temporal_temporal")]
    fn ever_gt(&self, other: &impl Temporal<Enum = Self::Enum>) -> Option<bool> {
        let result = unsafe { meos_call!(meos_sys::ever_gt_temporal_temporal(self.inner(), other.inner())) };
        if meos_sys::no_answer::ever_gt_temporal_temporal(result) {
            None
        } else {
            Some(result == 1)
        }
    }

    /// Returns whether the values of `self` are always less than `value`.
    ///
    /// ## Arguments
    ///
    /// * `value` - Value to compare against.
    ///
    /// ## Returns
    ///
    /// `true` if the values of `self` are always less than `value`, `false` otherwise.
    #[deprecated(note = "use `a_less_than`")]
    fn always_lt_value(&self, value: &Self::Type) -> Option<bool>;

    /// Returns whether the values of `self` are always less than or equal to `value`.
    ///
    /// ## Arguments
    ///
    /// * `value` - Value to compare against.
    ///
    /// ## Returns
    ///
    /// `true` if the values of `self` are always less than or equal to `value`, `false` otherwise.
    #[deprecated(note = "use `a_less_equal`")]
    fn always_le_value(&self, value: &Self::Type) -> Option<bool>;

    /// Returns whether the values of `self` are always greater than or equal to `value`.
    ///
    /// ## Arguments
    ///
    /// * `value` - Value to compare against.
    ///
    /// ## Returns
    ///
    /// `true` if the values of `self` are always greater than or equal to `value`, `false` otherwise.
    #[deprecated(note = "use `a_greater_equal`")]
    fn always_ge_value(&self, value: &Self::Type) -> Option<bool>;

    /// Returns whether the values of `self` are always greater than `value`.
    ///
    /// ## Arguments
    ///
    /// * `value` - Value to compare against.
    ///
    /// ## Returns
    ///
    /// `true` if the values of `self` are always greater than `value`, `false` otherwise.
    #[deprecated(note = "use `a_greater_than`")]
    fn always_gt_value(&self, value: &Self::Type) -> Option<bool>;

    /// Returns whether the values of `self` are ever less than `value`.
    ///
    /// ## Arguments
    ///
    /// * `value` - Value to compare against.
    ///
    /// ## Returns
    ///
    /// `true` if the values of `self` are ever less than `value`, `false` otherwise.
    #[deprecated(note = "use `e_less_than`")]
    fn ever_lt_value(&self, value: &Self::Type) -> Option<bool>;

    /// Returns whether the values of `self` are ever less than or equal to `value`.
    ///
    /// ## Arguments
    ///
    /// * `value` - Value to compare against.
    ///
    /// ## Returns
    ///
    /// `true` if the values of `self` are ever less than or equal to `value`, `false` otherwise.
    #[deprecated(note = "use `e_less_equal`")]
    fn ever_le_value(&self, value: &Self::Type) -> Option<bool>;

    /// Returns whether the values of `self` are ever greater than or equal to `value`.
    ///
    /// ## Arguments
    ///
    /// * `value` - Value to compare against.
    ///
    /// ## Returns
    ///
    /// `true` if the values of `self` are ever greater than or equal to `value`, `false` otherwise.
    #[deprecated(note = "use `e_greater_equal`")]
    fn ever_ge_value(&self, value: &Self::Type) -> Option<bool>;

    /// Returns whether the values of `self` are ever greater than `value`.
    ///
    /// ## Arguments
    ///
    /// * `value` - Value to compare against.
    ///
    /// ## Returns
    ///
    /// `true` if the values of `self` are ever greater than `value`, `false` otherwise.
    #[deprecated(note = "use `e_greater_than`")]
    fn ever_gt_value(&self, value: &Self::Type) -> Option<bool>;
}

/// A trait for simplifying temporal values in various ways.
pub trait SimplifiableTemporal: Temporal {
    /// Simplifies a temporal value ensuring that consecutive values are at least
    /// a certain distance apart.
    ///
    /// ## Arguments
    ///
    /// * `distance` - A `f64` representing the minimum distance between two points.
    ///
    /// ## Returns
    ///
    /// A simplified instance of the implementing type with the same subtype as the input.
    ///
    /// ## MEOS Functions
    #[doc(alias = "temporal_min_dist_simplify")]
    #[deprecated(note = "use `min_dist_simplify`")]
    fn simplify_min_distance(&self, distance: f64) -> Self::Enum {
        factory::<Self::Enum>(unsafe {
            meos_call!(meos_sys::temporal_min_dist_simplify(self.inner(), distance))
        })
    }

    /// Simplifies a temporal value ensuring that consecutive values are at least
    /// a certain time apart.
    ///
    /// ## Arguments
    ///
    /// * `distance` - A `Duration` indicating the minimum time between two points.
    ///
    /// ## Returns
    ///
    /// A simplified instance of the implementing type with the same subtype as the input.
    #[doc(alias = "temporal_min_time_delta_simplify")]
    #[deprecated(note = "use `min_time_delta_simplify`")]
    fn simplify_min_tdelta(&self, distance: TimeDelta) -> Self::Enum {
        let interval = create_interval(distance);
        factory::<Self::Enum>(unsafe {
            meos_call!(meos_sys::temporal_min_time_delta_simplify(self.inner(), ptr::addr_of!(interval)))
        })
    }

    /// Simplifies a temporal value using the Douglas-Peucker line simplification algorithm.
    ///
    /// ## Arguments
    ///
    /// * `distance` - A `f64` representing the minimum distance between two points.
    /// * `synchronized` - A `bool` indicating if the Synchronized Distance should be used.
    ///   If `false`, the spatial-only distance will be used.
    ///
    /// ## Returns
    ///
    /// A simplified instance of the implementing type with the same subtype as the input.
    #[doc(alias = "temporal_douglas_peucker_simplify")]
    #[deprecated(note = "use `douglas_peucker_simplify`")]
    fn simplify_douglas_peucker(&self, distance: f64, synchronized: bool) -> Self::Enum {
        factory::<Self::Enum>(unsafe {
            meos_call!(meos_sys::temporal_douglas_peucker_simplify(self.inner(), distance, synchronized))
        })
    }

    /// Simplifies a temporal value using a single-pass Douglas-Peucker line simplification algorithm.
    ///
    /// ## Arguments
    ///
    /// * `distance` - A `f64` representing the minimum distance between two points.
    /// * `synchronized` - A `bool` indicating if the Synchronized Distance should be used.
    ///   If `false`, the spatial-only distance will be used.
    ///
    /// ## Returns
    ///
    /// A simplified instance of the implementing type with the same subtype as the input.
    #[doc(alias = "temporal_max_dist_simplify")]
    #[deprecated(note = "use `max_dist_simplify`")]
    fn simplify_max_distance(&self, distance: f64, synchronized: bool) -> Self::Enum {
        factory::<Self::Enum>(unsafe {
            meos_call!(meos_sys::temporal_max_dist_simplify(self.inner(), distance, synchronized))
        })
    }
}

macro_rules! impl_simple_traits_for_temporal {
    ($type:ty) => {
        paste::paste! {
            impl AsRef<$type> for $type {
                fn as_ref(&self) -> &$type {
                    self
                }
            }

            impl Clone for $type {
                fn clone(&self) -> Self {
                    Temporal::from_inner_as_temporal(unsafe { meos_call!(meos_sys::temporal_copy(self.inner())) })
                }
            }
            impl PartialEq for $type {
                fn eq(&self, other: &Self) -> bool {
                    unsafe { meos_call!(meos_sys::temporal_eq(self.inner(), other.inner())) }
                }
            }

            impl Hash for $type {
                fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
                    let hash = unsafe { meos_call!(meos_sys::temporal_hash(self.inner())) };
                    state.write_u32(hash);

                    let _ = state.finish();
                }
            }

            impl std::fmt::Display for $type {
                /// Writes the value as MEOS writes it, which `FromStr` reads, its floats with 15
                /// decimal digits or the precision of the format, as `{:.3}` states.
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    crate::utils::write_meos_text(f, |digits, size| unsafe {
                        meos_sys::temporal_out(self.inner(), digits, size)
                    })
                }
            }
        }
    };
    ($type:ty, with_drop) => {
        impl_simple_traits_for_temporal!($type);

        // SAFETY: a MEOS value is one block MEOS allocated, which holds no reference to the
        // thread that made it and which `Drop` frees with `free`. MEOS sets up the state a call
        // needs per thread (time zone, collation, PROJ context) on the first call in each
        // thread, so a value made on one thread can be used and dropped on another.
        unsafe impl Send for $type {}

        impl Drop for $type {
            fn drop(&mut self) {
                unsafe {
                    meos_sys::meos_free(self._inner.as_ptr().cast());
                }
            }
        }
    }
}

macro_rules! impl_always_and_ever_value_equality_functions {
    ($type:ident, $transform_function:expr) => {
        paste::paste! {
            fn always_eq_value(&self, value: &Self::Type) -> Option<bool> {
                let arg = ($transform_function)(value);
                let result = unsafe { meos_call!(meos_sys::[<always_eq_t $type _ $type>](self.inner(), crate::utils::MeosArg::as_arg(&arg))) };
                if result != -1 {
                    Some(result == 1)
                } else {
                    None
                }
            }
            fn always_ne_value(&self, value: &Self::Type) -> Option<bool> {
                let arg = ($transform_function)(value);
                let result = unsafe { meos_call!(meos_sys::[<always_ne_t $type _ $type>](self.inner(), crate::utils::MeosArg::as_arg(&arg))) };
                if result != -1 {
                    Some(result == 1)
                } else {
                    None
                }
            }
            fn ever_eq_value(&self, value: &Self::Type) -> Option<bool> {
                let arg = ($transform_function)(value);
                let result = unsafe { meos_call!(meos_sys::[<ever_eq_t $type _ $type>](self.inner(), crate::utils::MeosArg::as_arg(&arg))) };
                if result != -1 {
                    Some(result == 1)
                } else {
                    None
                }
            }
            fn ever_ne_value(&self, value: &Self::Type) -> Option<bool> {
                let arg = ($transform_function)(value);
                let result = unsafe { meos_call!(meos_sys::[<ever_ne_t $type _ $type>](self.inner(), crate::utils::MeosArg::as_arg(&arg))) };
                if result != -1 {
                    Some(result == 1)
                } else {
                    None
                }

            }
        }
    };
    ($type:ident) => {
        impl_always_and_ever_value_equality_functions!($type, |x: &Self::Type| *x);
    };
}

macro_rules! impl_ordered_temporal_functions {

    ($type:ident, $transform_function:expr) => {
        paste::paste! {
            fn always_lt_value(&self, value: &Self::Type) -> Option<bool> {
                let arg = ($transform_function)(value);
                let result = unsafe { meos_call!(meos_sys::[<always_lt_t $type _ $type>](self.inner(), crate::utils::MeosArg::as_arg(&arg))) };
                if result != -1 {
                    Some(result == 1)
                } else {
                    None
                }
            }
            fn always_le_value(&self, value: &Self::Type) -> Option<bool> {
                let arg = ($transform_function)(value);
                let result = unsafe { meos_call!(meos_sys::[<always_le_t $type _ $type>](self.inner(), crate::utils::MeosArg::as_arg(&arg))) };
                if result != -1 {
                    Some(result == 1)
                } else {
                    None
                }
            }
            fn always_ge_value(&self, value: &Self::Type) -> Option<bool> {
                let arg = ($transform_function)(value);
                let result = unsafe { meos_call!(meos_sys::[<always_ge_t $type _ $type>](self.inner(), crate::utils::MeosArg::as_arg(&arg))) };
                if result != -1 {
                    Some(result == 1)
                } else {
                    None
                }
            }
            fn always_gt_value(&self, value: &Self::Type) -> Option<bool> {
                let arg = ($transform_function)(value);
                let result = unsafe { meos_call!(meos_sys::[<always_gt_t $type _ $type>](self.inner(), crate::utils::MeosArg::as_arg(&arg))) };
                if result != -1 {
                    Some(result == 1)
                } else {
                    None
                }
            }
            fn ever_lt_value(&self, value: &Self::Type) -> Option<bool> {
                let arg = ($transform_function)(value);
                let result = unsafe { meos_call!(meos_sys::[<ever_lt_t $type _ $type>](self.inner(), crate::utils::MeosArg::as_arg(&arg))) };
                if result != -1 {
                    Some(result == 1)
                } else {
                    None
                }
            }
            fn ever_le_value(&self, value: &Self::Type) -> Option<bool> {
                let arg = ($transform_function)(value);
                let result = unsafe { meos_call!(meos_sys::[<ever_le_t $type _ $type>](self.inner(), crate::utils::MeosArg::as_arg(&arg))) };
                if result != -1 {
                    Some(result == 1)
                } else {
                    None
                }
            }
            fn ever_ge_value(&self, value: &Self::Type) -> Option<bool> {
                let arg = ($transform_function)(value);
                let result = unsafe { meos_call!(meos_sys::[<ever_ge_t $type _ $type>](self.inner(), crate::utils::MeosArg::as_arg(&arg))) };
                if result != -1 {
                    Some(result == 1)
                } else {
                    None
                }
            }
            fn ever_gt_value(&self, value: &Self::Type) -> Option<bool> {
                let arg = ($transform_function)(value);
                let result = unsafe { meos_call!(meos_sys::[<ever_gt_t $type _ $type>](self.inner(), crate::utils::MeosArg::as_arg(&arg))) };
                if result != -1 {
                    Some(result == 1)
                } else {
                    None
                }
            }

            fn temporal_gt_value(&self, other: &Self::Type) -> TBool {
                factory::<TBool>(unsafe {
                    meos_call!(meos_sys::[<tgt_t $type _ $type>](self.inner(), crate::utils::MeosArg::as_arg(&($transform_function)(other))))
                })
            }
            fn temporal_ge_value(&self, other: &Self::Type) -> TBool {
                factory::<TBool>(unsafe {
                    meos_call!(meos_sys::[<tge_t $type _ $type>](self.inner(), crate::utils::MeosArg::as_arg(&($transform_function)(other))))
                })
            }
            fn temporal_lt_value(&self, other: &Self::Type) -> TBool {
                factory::<TBool>(unsafe {
                    meos_call!(meos_sys::[<tlt_t $type _ $type>](self.inner(), crate::utils::MeosArg::as_arg(&($transform_function)(other))))
                })
            }
            fn temporal_le_value(&self, other: &Self::Type) -> TBool {
                factory::<TBool>(unsafe {
                    meos_call!(meos_sys::[<tle_t $type _ $type>](self.inner(), crate::utils::MeosArg::as_arg(&($transform_function)(other))))
                })
            }
        }
    };
    ($type:ident) => {
        impl_ordered_temporal_functions!($type, |x: &Self::Type| *x);
    };
}

pub(crate) use impl_ordered_temporal_functions;

pub(crate) use impl_always_and_ever_value_equality_functions;

pub(crate) use impl_simple_traits_for_temporal;
