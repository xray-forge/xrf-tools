use std::sync::Arc;

use xrf_math::glam::Vec3;

use crate::contract::sound::world_sound_kind::WorldSoundKind;
use crate::host::object::world_effect_key::WorldEffectKey;
use crate::host::object::world_host_anchor::WorldHostAnchor;
use crate::host::sound::world_sound_settings::WorldSoundSettings;

/// Looped sound that lasts while its host lists it, such as a rocket's in flight. It moves with its anchor.
///
/// The world reads it on its workers when it is first listed, and it starts once read.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldHostSustainedSound {
  pub key: WorldEffectKey,
  pub anchor: WorldHostAnchor,
  /// Path under `sounds` without the extension, or the full path of a file.
  pub reference: Arc<str>,
  pub kind: WorldSoundKind,
  /// Velocity in metres a second and renderer space, which shifts the pitch.
  pub velocity: Vec3,
  /// Settings that replace those of the recording, `None` to play by its own.
  pub settings: Option<WorldSoundSettings>,
}
