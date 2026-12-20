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

//! With every trait of the crate in scope, as `use meos::*` brings them, each method name resolves
//! to one method: a name two traits of one type define makes the call ambiguous (E0034).

use geos::Geometry;
use meos::*;

#[test]
fn the_box_operations_of_a_temporal_number_resolve_with_every_trait_in_scope() {
    let a: TFloat = "[1@2001-01-01, 2@2001-01-02]".parse().unwrap();
    let b: TFloat = "[5@2001-01-01, 6@2001-01-02]".parse().unwrap();
    // Their bounding boxes don't overlap, since their values don't; their time spans do.
    assert!(!a.overlaps(&b));
    assert!(a.temporally_overlaps(&b));
    assert!(!a.is_adjacent(&b));
    assert!(!a.is_contained_in(&b));
    let expected: TBox = "TBOXFLOAT XT([1, 2],[2001-01-01, 2001-01-02])"
        .parse()
        .unwrap();
    assert_eq!(a.bounding_box(), expected);
}

#[test]
fn the_relationships_of_a_temporal_point_resolve_with_every_trait_in_scope() {
    let p: TGeomPoint = "[Point(0 0)@2001-01-01, Point(2 2)@2001-01-02]"
        .parse()
        .unwrap();
    let q: TGeomPoint = "[Point(0 0)@2001-01-01, Point(2 2)@2001-01-02]"
        .parse()
        .unwrap();
    let origin = Geometry::new_from_wkt("Point(0 0)").unwrap();
    assert!(p.contains(&origin));
    assert!(p.temporal_contains(&q).is_some());
    assert!(p.temporally_contains(&q));
}
