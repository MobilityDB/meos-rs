//! The readable names of `meos::readable` answer as the comparisons they spell out, and resolve
//! with every trait of the crate in scope, as
//! #the_relationships_of_a_temporal_point_resolve_with_every_trait_in_scope of method_names.rs
//! reads the crate's names.

use geos::Geometry;
use meos::readable::*;
use meos::*;

/// As #the_values_of_a_temporal_number_are_read_once of src/temporal/number/mod.rs reads ever_lt_value.
#[test]
fn the_readable_comparisons_of_a_temporal_number_answer_as_the_short_ones() {
    let tint: TInt = "{1@2001-01-01, 3@2001-01-02, 1@2001-01-03}"
        .parse()
        .unwrap();
    assert_eq!(tint.ever_less_than_value(&2), tint.ever_lt_value(&2));
    assert_eq!(tint.ever_less_than_value(&2), Some(true));
    assert_eq!(tint.always_greater_than_value(&0), Some(true));
    assert_eq!(tint.always_less_equal_value(&2), Some(false));
    assert_eq!(tint.ever_equal_value(&3), tint.ever_eq_value(&3));
    assert_eq!(
        tint.temporal_greater_than_value(&2),
        tint.temporal_gt_value(&2)
    );
    let other: TInt = "{2@2001-01-01, 2@2001-01-02, 2@2001-01-03}"
        .parse()
        .unwrap();
    assert_eq!(tint.ever_greater_than(&other), tint.ever_gt(&other));
    assert_eq!(tint.temporal_not_equal(&other), tint.temporal_ne(&other));
}

/// As #the_relationships_of_a_temporal_point_resolve_with_every_trait_in_scope builds its point.
#[test]
fn the_readable_comparisons_of_a_temporal_point_with_a_geometry_answer_as_the_short_ones() {
    let p: TGeomPoint = "[Point(0 0)@2001-01-01, Point(2 2)@2001-01-02]"
        .parse()
        .unwrap();
    let origin = Geometry::new_from_wkt("Point(0 0)").unwrap();
    assert_eq!(p.ever_equal_geometry(&origin), p.ever_eq_geometry(&origin));
    assert!(p.ever_equal_geometry(&origin));
    assert!(!p.always_equal_geometry(&origin));
    assert_eq!(
        p.always_not_equal_geometry(&origin),
        p.always_ne_geometry(&origin)
    );
}
