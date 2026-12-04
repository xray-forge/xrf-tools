//! Holds where a clip stands a bone between its keys, and how its time wraps or holds as it plays.

use crate::animation::animation_clip::AnimationClip;
use crate::animation::bone_key::BoneKey;
use crate::animation::tests::fixtures::{assert_near, clip, stopping_clip};

#[test]
fn samples_between_the_two_keys_around_a_time_off_the_key_rate() {
  let clip: AnimationClip = clip("walk", 4, Some(0));
  let at_key: BoneKey = clip.sample(0, 1.0 / 30.0).expect("expect the bone driven");
  let between: BoneKey = clip.sample(0, 1.25 / 30.0).expect("expect the bone driven");

  assert_near(at_key.translation.x, 3.0);
  assert_near(between.translation.x, 2.25);
}

#[test]
fn samples_nothing_for_a_bone_the_clip_does_not_drive() {
  assert_eq!(clip("walk", 4, Some(0)).sample(1, 0.0), None);
}

#[test]
fn wraps_a_loop_one_frame_before_its_end_so_its_last_key_never_blends_into_its_first() {
  let clip: AnimationClip = clip("walk", 4, Some(0));
  let end: f32 = clip.get_length() - AnimationClip::END_EPSILON;

  assert_near(clip.get_length(), 4.0 / 30.0);
  assert_near(clip.wrap(end + 0.01), 0.01);
  assert_near(clip.wrap(0.05), 0.05);
}

#[test]
fn holds_a_motion_stopping_at_its_end_one_frame_before_it() {
  let clip: AnimationClip = stopping_clip("die", 4);

  assert_near(clip.wrap(10.0), clip.get_length() - AnimationClip::END_EPSILON);
}

#[test]
fn plays_and_blends_at_what_the_engine_dequantises_and_widens() {
  let clip: AnimationClip = clip("walk", 4, Some(0));

  assert_near(clip.get_speed(), 655.0 / 655.35);
  assert_near(clip.get_accrue(), 1.5 * 1310.0 / 655.35);
  // A cycle's falloff at or above its accrue is one step under it.
  assert_near(clip.get_falloff(), 1.5 * 1309.0 / 655.35);
}
