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

pub mod tgeogpoint;
pub mod tgeompoint;
pub mod tgeography;
pub mod tgeometry;
pub mod tgeo;

#[cfg(test)]
#[serial_test::serial]
mod tests {
    use crate::{meos_initialize, meos_initialize_timezone};

    use super::*;

    #[test]
    fn instant_tgeompoint() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let string = "POINT(0 0)@2018-01-01 08:00:00+00";
        let result: tgeompoint::TGeomPoint = string.parse().unwrap();
        assert_eq!(
            format!("{result:?}"),
            format!("Instant({})", string.to_owned())
        );
    }

    #[test]
    fn instant_tgeogpoint() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let string = "POINT(0 0)@2018-01-01 08:00:00+00";
        let result: tgeogpoint::TGeogPoint = string.parse().unwrap();
        assert_eq!(
            format!("{result:?}"),
            format!("Instant({})", string.to_owned())
        );
    }

    #[test]
    fn sequence_tgeompoint() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let string = "[POINT(0 0)@2018-01-01 08:00:00+00]";
        let result: tgeompoint::TGeomPoint = string.parse().unwrap();
        assert_eq!(
            format!("{result:?}"),
            format!("Sequence({})", string.to_owned())
        );
    }

    #[test]
    fn sequence_tgeogpoint() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let string = "[POINT(0 0)@2018-01-01 08:00:00+00]";
        let result: tgeogpoint::TGeogPoint = string.parse().unwrap();
        assert_eq!(
            format!("{result:?}"),
            format!("Sequence({})", string.to_owned())
        );
    }

    #[test]
    fn sequence_set_tgeompoint() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let string = "{[POINT(0 0)@2018-01-01 08:00:00+00]}";
        let result: tgeompoint::TGeomPoint = string.parse().unwrap();
        assert_eq!(
            format!("{result:?}"),
            format!("SequenceSet({})", string.to_owned())
        );
    }

    #[test]
    fn sequence_set_tgeogpoint() {
        meos_initialize();
        meos_initialize_timezone("UTC");
        let string = "{[POINT(0 0)@2018-01-01 08:00:00+00]}";
        let result: tgeogpoint::TGeogPoint = string.parse().unwrap();
        assert_eq!(
            format!("{result:?}"),
            format!("SequenceSet({})", string.to_owned())
        );
    }
}
