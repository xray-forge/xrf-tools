use std::sync::Arc;

use xrf_game_contract::SoundCue;
use xrf_game_hooks::HookKind;

use crate::tests::fixtures::{GRAVEL, contact, sounds, step_with};
use crate::{MaterialContact, MaterialContactKind, SoundCueModifier, SoundHooks};

const WALK: MaterialContactKind = MaterialContactKind::Step { power: 0.25 };

#[test]
fn lists_each_hook_as_a_default_modifier() {
  let listed: Vec<(String, HookKind, bool)> = SoundHooks::default()
    .list()
    .into_iter()
    .map(|listing| (listing.name, listing.kind, listing.is_default))
    .collect();

  assert_eq!(
    listed,
    ["sound.footstep", "sound.jump", "sound.landing"].map(|name| (String::from(name), HookKind::Modifier, true))
  );
}

#[test]
fn lets_a_replaced_footstep_silence_steps_and_leave_jumps() {
  let mut hooks: SoundHooks = SoundHooks::default();
  let silence: Arc<SoundCueModifier> = Arc::new(|_: &MaterialContact, _: Vec<SoundCue>| Vec::new());

  hooks.footstep.replace(silence);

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
  let mut hooks: SoundHooks = SoundHooks::default();
  let previous: Arc<SoundCueModifier> = hooks
    .landing
    .replace(Arc::new(|_: &MaterialContact, cues: Vec<SoundCue>| cues));
  let quieter: Arc<SoundCueModifier> = Arc::new(move |contact: &MaterialContact, cues: Vec<SoundCue>| {
    previous(contact, cues)
      .into_iter()
      .map(|cue| SoundCue {
        volume: cue.volume / 2.0,
        ..cue
      })
      .collect()
  });

  hooks.landing.replace(quieter);

  let landing = MaterialContactKind::Landing { speed: 1.0 };
  let cues: Vec<SoundCue> = step_with(&mut sounds(), &[contact(landing, Some(GRAVEL))], &hooks);

  assert_eq!(cues[0].volume, 0.45);
}
