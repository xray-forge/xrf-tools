use std::f32::consts::FRAC_PI_8;

use xrf_math::glam::{Quat, Vec3};

use crate::record::object_place::ObjectPlace;

/// Travel directions with the pinned bits of each heading: a platform that computes another one cannot replay a
/// recording.
const FACINGS: [(Vec3, u32); 6] = [
  // Forward along `+z`, keeping the sign of the zero.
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
fn a_pitched_facing_points_up_and_down_the_travel() {
  let up: Vec3 = ObjectPlace::get_pitched_facing(Vec3::new(0.0, 3.0, 3.0));
  let down: Vec3 = ObjectPlace::get_pitched_facing(Vec3::NEG_Y);

  assert_eq!(up.x.to_bits(), 0x3f49_0fdb);
  assert_eq!(down.x.to_bits(), 0xbfc9_0fdb);
  assert_eq!(up.y, ObjectPlace::get_facing(Vec3::Z).y);
  assert_eq!((up.z, down.z), (0.0, 0.0));
}

#[test]
fn faces_level_with_no_pitch_or_roll() {
  let facing: Vec3 = ObjectPlace::get_facing(Vec3::new(0.3, 2.0, -0.7));

  assert_eq!((facing.x, facing.z), (0.0, 0.0));
}

#[test]
fn an_objects_angles_give_back_the_way_it_faces() {
  for travel in [
    Vec3::X,
    Vec3::NEG_Z,
    Vec3::new(1.0, 2.0, -3.0),
    Vec3::new(-2.0, -1.0, 0.5),
  ] {
    let forward: Vec3 = ObjectPlace::get_forward(ObjectPlace::get_pitched_facing(travel));

    assert!(forward.abs_diff_eq(travel.normalize(), 1e-5), "{travel}: {forward}");
  }
}

#[test]
fn a_rotation_turns_an_object_as_its_angles_say() {
  let forward = |direction: Vec3| ObjectPlace::get_rotation(direction) * Vec3::Z;

  for direction in [Vec3::ZERO, Vec3::new(0.4, 1.3, 0.0), Vec3::new(-0.7, -2.6, 0.0)] {
    let expected: Vec3 = ObjectPlace::get_forward(direction);

    assert!(forward(direction).distance(expected) < 1e-5, "{direction}");
  }

  // A roll leans the object about its own facing.
  assert!((ObjectPlace::get_rotation(Vec3::Z * 0.5) * Vec3::Z).distance(Vec3::Z) < 1e-6);
}

#[test]
fn angles_give_back_the_rotation_they_were_taken_from() {
  for x in -4..=4_i8 {
    for y in -4..=4_i8 {
      for z in -4..=4_i8 {
        // Up to straight up and down and past a half turn, where one rotation has several angles.
        let direction: Vec3 = Vec3::new(f32::from(x) * FRAC_PI_8, f32::from(y) * 0.8, f32::from(z) * 0.8);
        let rotation: Quat = ObjectPlace::get_rotation(direction);
        let back: Quat = ObjectPlace::get_rotation(ObjectPlace::get_angles(rotation));

        assert!(
          rotation.dot(back).abs() > 1.0 - 1e-5,
          "{direction}: {rotation} and {back}"
        );
      }
    }
  }
}
