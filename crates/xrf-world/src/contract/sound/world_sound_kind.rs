use serde::{Deserialize, Serialize};

use crate::contract::sound::world_sound_category::WorldSoundCategory;

/// Source of a sound in a level.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum WorldSoundKind {
  /// Static sound of the level, `level.snd_static`.
  Static,
  /// Music track of the level.
  Music,
  /// Sound channel of the weather's ambient, around the camera.
  Channel,
  /// Sound an ambient effect plays at its start.
  AmbientEffect,
  /// Rain loop.
  Rain,
  /// Thunderbolt strike.
  Thunder,
  /// Zone's `idle_sound`, looped while its idle plays.
  Anomaly,
  /// Campfire's idle sound while lit, or its `disabled_sound` while out.
  Campfire,
  /// Host actor footstep, from its material pair with the ground (`StepSounds`).
  Footstep,
  /// Body striking a material, such as a hard landing, from the collide sounds of its material pair.
  Impact,
  /// Firearm drawn, fired, reloaded or switched, from its section's `snd_*` sounds.
  Weapon,
  /// Item used, from its section's `use_sound`.
  Item,
  /// Explosion of a grenade, a rocket or a gas tank, from its section's `snd_explode`.
  Explosion,
  /// Projectile in flight, such as a rocket, from its section's `snd_fly_sound`.
  Projectile,
}

impl WorldSoundKind {
  /// Returns the volume category of the kind.
  pub fn get_category(self) -> WorldSoundCategory {
    match self {
      Self::Music => WorldSoundCategory::Music,
      Self::Static | Self::Channel | Self::AmbientEffect | Self::Rain | Self::Thunder => WorldSoundCategory::Ambience,
      Self::Anomaly
      | Self::Campfire
      | Self::Footstep
      | Self::Impact
      | Self::Weapon
      | Self::Item
      | Self::Explosion
      | Self::Projectile => WorldSoundCategory::World,
    }
  }
}
