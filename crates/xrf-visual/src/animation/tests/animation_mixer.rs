//! Holds how a mixer plays cycles on partitions: a new one blends in as the one it replaces falls off, the same one
//! only changes its rate unless restarted, and other partitions play on.

use crate::animation::animation_blend::AnimationBlend;
use crate::animation::animation_blend_state::AnimationBlendState;
use crate::animation::animation_clip::AnimationClip;
use crate::animation::animation_mixer::AnimationMixer;
use crate::animation::tests::fixtures::{assert_near, clip};

fn list_blends(mixer: &AnimationMixer) -> Vec<(String, Option<u16>, AnimationBlendState)> {
  mixer
    .list_blends()
    .iter()
    .map(|blend: &AnimationBlend| (String::from(blend.clip.get_name()), blend.partition, blend.state))
    .collect()
}

#[test]
fn fades_the_cycle_a_new_one_replaces_by_the_new_ones_falloff_and_drops_it_at_nothing() {
  let (idle, walk) = (clip("idle", 4, Some(0)), clip("walk", 4, Some(0)));
  let mut mixer: AnimationMixer = AnimationMixer::default();

  mixer.play(&idle, 1.0);
  mixer.advance(1.0);
  mixer.play(&walk, 1.0);

  assert_eq!(
    list_blends(&mixer),
    [
      (String::from("idle"), Some(0), AnimationBlendState::Falloff),
      (String::from("walk"), Some(0), AnimationBlendState::Accrue),
    ]
  );
  assert_near(mixer.list_blends()[0].falloff, walk.get_falloff());

  mixer.advance(1.0);

  assert_eq!(
    list_blends(&mixer),
    [(String::from("walk"), Some(0), AnimationBlendState::Accrue)]
  );
  assert_near(mixer.list_blends()[0].amount, 1.0);
}

#[test]
fn changes_only_the_rate_of_a_cycle_played_again_while_it_plays() {
  let walk: AnimationClip = clip("walk", 4, Some(0));
  let mut mixer: AnimationMixer = AnimationMixer::default();

  mixer.play(&walk, 1.0);
  mixer.advance(0.05);
  mixer.play(&walk, 0.5);

  assert_eq!(mixer.list_blends().len(), 1);
  assert_near(mixer.list_blends()[0].speed, 0.5 * walk.get_speed());
  assert_near(mixer.list_blends()[0].time, 0.05);
}

#[test]
fn restarts_a_cycle_from_its_start_over_itself_while_it_plays() {
  let fire: AnimationClip = clip("fire", 4, Some(0));
  let mut mixer: AnimationMixer = AnimationMixer::default();

  mixer.play(&fire, 1.0);
  mixer.advance(0.05);
  mixer.restart(&fire, 1.0);

  assert_eq!(
    list_blends(&mixer),
    [
      (String::from("fire"), Some(0), AnimationBlendState::Falloff),
      (String::from("fire"), Some(0), AnimationBlendState::Accrue),
    ]
  );
  assert_near(mixer.list_blends()[1].time, 0.0);
}

#[test]
fn plays_on_a_partition_without_fading_another() {
  let (torso, legs) = (clip("torso_idle", 4, Some(1)), clip("legs_walk", 4, Some(0)));
  let mut mixer: AnimationMixer = AnimationMixer::default();

  mixer.play(&torso, 1.0);
  mixer.play(&legs, 1.0);

  assert_eq!(
    list_blends(&mixer),
    [
      (String::from("torso_idle"), Some(1), AnimationBlendState::Accrue),
      (String::from("legs_walk"), Some(0), AnimationBlendState::Accrue),
    ]
  );
}

#[test]
fn holds_its_cycles_still_at_a_rate_of_nothing() {
  let walk: AnimationClip = clip("walk", 4, Some(0));
  let mut mixer: AnimationMixer = AnimationMixer::default();

  mixer.play(&walk, 0.0);
  mixer.advance(0.5);

  assert_near(mixer.list_blends()[0].time, 0.0);
}
