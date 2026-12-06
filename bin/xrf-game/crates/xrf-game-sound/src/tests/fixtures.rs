use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use xrf_game_hooks::HookRegistry;
use xrf_game_loop::{LoopSystem, LoopTime};
use xrf_game_objects::ObjectId;
use xrf_game_world::RandomStreams;
use xrf_math::glam::Vec3;

use crate::{
  MaterialContact, MaterialContactKind, MaterialSoundSet, MaterialSoundTable, MaterialSounds, MaterialSoundsConfig,
  MaterialSoundsContext, SoundCue, SoundHooks,
};

/// Ground with three step sounds and two collide sounds.
pub(crate) const GRAVEL: u16 = 3;

/// Ground with one step sound and no collide sound.
pub(crate) const METAL: u16 = 4;

/// Ground without sounds.
pub(crate) const VOID: u16 = 5;

pub(crate) const SEED: u64 = 0x5eed;

pub(crate) fn table() -> Arc<MaterialSoundTable> {
  let sounds = |names: &[&str]| names.iter().map(|name| String::from(*name)).collect();

  Arc::new(MaterialSoundTable::new(BTreeMap::from([
    (
      GRAVEL,
      MaterialSoundSet {
        steps: sounds(&["gravel_1", "gravel_2", "gravel_3"]),
        collides: sounds(&["gravel_hit_1", "gravel_hit_2"]),
      },
    ),
    (
      METAL,
      MaterialSoundSet {
        steps: sounds(&["metal_1"]),
        collides: Vec::new(),
      },
    ),
  ])))
}

pub(crate) fn sounds() -> MaterialSounds {
  MaterialSounds::new(table(), MaterialSoundsConfig::default())
}

pub(crate) fn actor() -> ObjectId {
  ObjectId::of_index(1)
}

pub(crate) fn contact(kind: MaterialContactKind, material: Option<u16>) -> MaterialContact {
  MaterialContact {
    object: actor(),
    kind,
    material,
    feet: Vec3::new(1.0, 2.0, 3.0),
  }
}

/// Steps `sounds` once at `tick` with `contacts` through the default hooks and returns the cues.
pub(crate) fn step(sounds: &mut MaterialSounds, tick: u64, contacts: &[MaterialContact]) -> Vec<SoundCue> {
  let mut cues: Vec<SoundCue> = Vec::new();

  sounds
    .step(
      &time(tick),
      MaterialSoundsContext {
        random: &mut RandomStreams::new(SEED),
        contacts,
        hooks: &hooks(),
        cues: &mut cues,
      },
    )
    .expect("the sound hooks are registered");

  cues
}

/// Steps `sounds` once at tick 1 with `contacts` through `hooks` and returns the cues.
pub(crate) fn step_with(
  sounds: &mut MaterialSounds,
  contacts: &[MaterialContact],
  hooks: &HookRegistry,
) -> Vec<SoundCue> {
  let mut cues: Vec<SoundCue> = Vec::new();

  sounds
    .step(
      &time(1),
      MaterialSoundsContext {
        random: &mut RandomStreams::new(SEED),
        contacts,
        hooks,
        cues: &mut cues,
      },
    )
    .expect("the sound hooks are registered");

  cues
}

pub(crate) fn hooks() -> HookRegistry {
  SoundHooks::of_defaults().expect("a fresh registry takes the sound hooks")
}

fn time(tick: u64) -> LoopTime {
  LoopTime {
    tick,
    step: Duration::from_millis(10),
  }
}
