use serde::{Deserialize, Serialize};

use crate::contract::sound::world_sound_kind::WorldSoundKind;

/// Sound a scene could not play, with the reason: a missing file, a failed decode, or no free voice.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldSoundFinding {
  /// Sound reference.
  pub sound: String,
  /// Source of the sound; `None` when the audio refused it by its reference alone.
  pub kind: Option<WorldSoundKind>,
  pub reason: String,
}
