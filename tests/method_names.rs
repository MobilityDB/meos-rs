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
    assert!(a.temporally_overlaps(b.clone()));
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
    assert!(p.temporally_contains(q));
}
