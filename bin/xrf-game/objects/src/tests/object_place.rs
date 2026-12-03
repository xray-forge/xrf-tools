use xrf_math::glam::Vec3;

use crate::record::object_place::ObjectPlace;

/// Travel directions and the heading's bits each faces, pinned so a build or platform that computes another heading,
/// which would part a replay from its recording, fails here first.
const FACINGS: [(Vec3, u32); 6] = [
  // Ahead along `+z`, the sign of the zero kept.
  (Vec3::new(0.0, 0.0, 1.0), 0x8000_0000),
  // A quarter, an eighth and a half turn: π/2, -π/4 and -π rounded to the nearest `f32`.
  (Vec3::new(-1.0, 0.0, 0.0), 0x3fc9_0fdb),
  (Vec3::new(1.0, 0.0, 1.0), 0xbf49_0fdb),
  (Vec3::new(0.0, 0.0, -1.0), 0xc049_0fdb),
  (Vec3::new(-3.0, 0.0, 4.0), 0x3f24_bc7d),
  (Vec3::new(0.3, 2.0, -0.7), 0xc02f_261b),
];

#[test]
fn faces_each_travel_with_the_same_heading_bits_on_every_platform() {
  let headings: Vec<(Vec3, u32)> = FACINGS
    .iter()
    .map(|(travel, _)| (*travel, ObjectPlace::get_facing(*travel).y.to_bits()))
    .collect();

  assert_eq!(headings, FACINGS, "{headings:#x?}");
}

#[test]
fn faces_level_with_no_pitch_or_roll() {
  let facing: Vec3 = ObjectPlace::get_facing(Vec3::new(0.3, 2.0, -0.7));

  assert_eq!((facing.x, facing.z), (0.0, 0.0));
}
