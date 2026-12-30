//! Tests of sampling a clip between its keys and of wrapping or holding its time.

use xrf_math::Vector3d;
use xrf_skeleton::{Clip, ClipTrack};

use crate::animation::animation_clip::AnimationClip;
use crate::animation::bone_key::BoneKey;
use crate::animation::tests::fixtures::{assert_near, clip, clip_of, definition, stopping_clip, track};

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
  let end: f32 = 3.0 / 30.0;

  assert_near(clip.get_length(), 4.0 / 30.0);
  assert_near(clip.wrap(end + 0.01), 0.01);
  assert_near(clip.wrap(0.05), 0.05);
}

#[test]
fn holds_a_motion_stopping_at_its_end_one_frame_before_it() {
  let clip: AnimationClip = stopping_clip("die", 4);

  assert_near(clip.wrap(10.0), 3.0 / 30.0);
}

#[test]
fn samples_a_clip_at_its_own_frame_rate_and_scales_a_bone_that_has_scales() {
  let mut track: ClipTrack = track(2);

  track.scales = vec![Vector3d::ONE, Vector3d::new(3.0, 1.0, 1.0)];

  let clip: AnimationClip = clip_of(
    Clip {
      frame_rate: 10.0,
      ..definition("grow", 2)
    },
    track,
  );
  let halfway: BoneKey = clip.sample(0, 0.05).expect("expect the bone driven");

  assert_near(clip.get_length(), 0.2);
  assert_near(halfway.translation.x, 1.5);
  assert_near(halfway.scale.x, 2.0);
  assert_near(halfway.scale.y, 1.0);
}
