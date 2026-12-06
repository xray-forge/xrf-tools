//! Holds where a new squad's members stand round its point.

use xrf_math::glam::Vec3;

use crate::start::ring_formation::RingFormation;

#[test]
fn spreads_members_round_the_point_at_its_height_never_closer_than_the_spacing() {
  let ring: RingFormation = RingFormation { count: 8 };
  let offsets: Vec<Vec3> = (0..ring.count).map(|index| ring.get_offset(index)).collect();

  for (index, offset) in offsets.iter().enumerate() {
    assert_eq!(offset.y, 0.0, "kept at the point's height");

    for other in &offsets[index + 1..] {
      assert!(
        offset.distance(*other) >= RingFormation::SPACING - 1e-3,
        "members {offset} and {other} stand too close"
      );
    }
  }
}

#[test]
fn keeps_a_lone_member_at_the_point() {
  assert_eq!(RingFormation { count: 1 }.get_offset(0), Vec3::ZERO);
  assert_eq!(RingFormation { count: 0 }.get_offset(0), Vec3::ZERO);
}
