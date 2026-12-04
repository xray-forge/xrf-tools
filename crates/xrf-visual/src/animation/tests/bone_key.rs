//! Holds how keys interpolate and mix: slerped by the shorter arc, translations lerped, heaviest first.

use xrf_math::Quaternion;

use crate::animation::bone_key::BoneKey;
use crate::animation::tests::fixtures::{assert_near, key, quarter_turn};

#[test]
fn interpolates_a_rotation_along_its_arc_and_a_translation_along_its_line() {
  let halfway: BoneKey = key(Quaternion::IDENTITY, 0.0).interpolate(&key(quarter_turn(), 3.0), 0.5);
  let eighth: f32 = std::f32::consts::PI / 8.0;

  assert_near(halfway.rotation.y, eighth.sin());
  assert_near(halfway.rotation.w, eighth.cos());
  assert_near(halfway.translation.x, 1.5);
}

#[test]
fn interpolates_by_the_shorter_arc_when_the_rotations_lie_on_opposite_hemispheres() {
  let turn: Quaternion = quarter_turn();
  let flipped: Quaternion = Quaternion {
    x: -turn.x,
    y: -turn.y,
    z: -turn.z,
    w: -turn.w,
  };
  let halfway: BoneKey = key(Quaternion::IDENTITY, 0.0).interpolate(&key(flipped, 0.0), 0.5);

  assert_near(halfway.rotation.w, (std::f32::consts::PI / 8.0).cos());
}

#[test]
fn mixes_two_equal_weights_halfway_and_a_lone_key_whole_whatever_its_weight() {
  let mut pair: Vec<(BoneKey, f32)> = vec![(key(Quaternion::IDENTITY, 0.0), 0.5), (key(quarter_turn(), 4.0), 0.5)];
  let mut lone: Vec<(BoneKey, f32)> = vec![(key(quarter_turn(), 4.0), 0.000_000_1)];

  assert_near(BoneKey::mix(&mut pair).expect("expect a mixed key").translation.x, 2.0);
  assert_eq!(BoneKey::mix(&mut lone), Some(key(quarter_turn(), 4.0)));
  assert_eq!(BoneKey::mix(&mut []), None);
}

#[test]
fn mixes_three_keys_each_taking_its_share_of_the_weight_so_far() {
  let mut keys: Vec<(BoneKey, f32)> = vec![
    (key(Quaternion::IDENTITY, 3.0), 0.25),
    (key(Quaternion::IDENTITY, 0.0), 0.5),
    (key(Quaternion::IDENTITY, 6.0), 0.25),
  ];

  // 0 at half, then 3 a third of the way for its quarter of three quarters, then 6 a quarter of the way: 1, then 2.25.
  assert_near(
    BoneKey::mix(&mut keys).expect("expect a mixed key").translation.x,
    1.0 + (6.0 - 1.0) * 0.25,
  );
}
