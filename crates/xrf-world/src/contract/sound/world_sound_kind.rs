use serde::{Deserialize, Serialize};

use crate::contract::sound::world_sound_category::WorldSoundCategory;

/// What plays a sound in a level.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum WorldSoundKind {
  /// One of the level's static sounds, `level.snd_static`.
  Static,
  /// One of the level's music tracks.
  Music,
  /// A sound channel of the weather's ambient, around the camera.
  Channel,
  /// The sound an ambient effect plays where it starts.
  AmbientEffect,
  /// The rain's loop.
  Rain,
  /// A thunderbolt's strike.
  Thunder,
  /// A zone's `idle_sound`, looped while its idle plays.
  Anomaly,
  /// A campfire's idle sound while lit, or its `disabled_sound` while out.
  Campfire,
  /// Host actor footstep, from its material pair with the ground (`StepSounds`).
  Footstep,
  /// A body striking a material, from its material pair's collide sounds, such as a hard landing.
  Impact,
  /// A firearm drawn, fired, reloaded or switched, from its section's `snd_*` sounds.
  Weapon,
  /// An item used, from its section's `use_sound`.
  Item,
}

impl WorldSoundKind {
  /// The volume it is heard at, each with its own.
  pub fn get_category(self) -> WorldSoundCategory {
    match self {
      Self::Music => WorldSoundCategory::Music,
      Self::Static | Self::Channel | Self::AmbientEffect | Self::Rain | Self::Thunder => WorldSoundCategory::Ambience,
      Self::Anomaly | Self::Campfire | Self::Footstep | Self::Impact | Self::Weapon | Self::Item => {
        WorldSoundCategory::World
      }
    }
  }
}
