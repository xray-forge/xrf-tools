use std::sync::Arc;

use xrf_game_hooks::{HookKind, HookRegistry};

use crate::tests::fixtures::{GRAVEL, contact, hooks, sounds, step_with};
use crate::{MaterialContact, MaterialContactKind, SoundCue, SoundCueModifier, SoundHooks};

const WALK: MaterialContactKind = MaterialContactKind::Step { power: 0.25 };

#[test]
fn registers_each_point_as_a_default_modifier() {
  let hooks: HookRegistry = hooks();

  for name in ["sound.footstep", "sound.jump", "sound.landing"] {
    assert_eq!(hooks.get_kind(name), Some(HookKind::Modifier), "{name}");
  }

  assert!(hooks.list().iter().all(|listing| listing.is_default));
}

#[test]
fn refuses_to_register_twice() {
  let mut hooks: HookRegistry = hooks();

  assert!(SoundHooks::register(&mut hooks).is_err());
}

#[test]
fn lets_a_replaced_footstep_silence_steps_and_leave_jumps() {
  let mut hooks: HookRegistry = hooks();
  let silence: Arc<SoundCueModifier> = Arc::new(|_: &MaterialContact, _: Vec<SoundCue>| Vec::new());

  hooks
    .replace(SoundHooks::FOOTSTEP.name, silence)
    .expect("the footstep point is registered");

  let contacts = [
    contact(WALK, Some(GRAVEL)),
    contact(MaterialContactKind::Jump, Some(GRAVEL)),
  ];
  let cues: Vec<SoundCue> = step_with(&mut sounds(), &contacts, &hooks);

  assert_eq!(cues.len(), 1);
  assert_eq!(cues[0].volume, 0.9);
}

#[test]
fn lets_a_wrapping_landing_rescale_the_default_cues() {
  let mut hooks: HookRegistry = hooks();
  let previous: Arc<SoundCueModifier> = hooks
    .get(&SoundHooks::LANDING)
    .expect("the landing point is registered");
  let quieter: Arc<SoundCueModifier> = Arc::new(move |contact: &MaterialContact, cues: Vec<SoundCue>| {
    previous(contact, cues)
      .into_iter()
      .map(|cue| SoundCue {
        volume: cue.volume / 2.0,
        ..cue
      })
      .collect()
  });

  hooks
    .replace(SoundHooks::LANDING.name, quieter)
    .expect("the landing point is registered");

  let landing = MaterialContactKind::Landing { speed: 1.0 };
  let cues: Vec<SoundCue> = step_with(&mut sounds(), &[contact(landing, Some(GRAVEL))], &hooks);

  assert_eq!(cues[0].volume, 0.45);
}
