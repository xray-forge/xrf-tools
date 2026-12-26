use serde::{Deserialize, Serialize};

use crate::contract::sound::world_sound_category::WorldSoundCategory;
use crate::contract::sound::world_sound_kind::WorldSoundKind;

/// Sound a scene plays, and how it is heard.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldSoundVoiceReport {
  /// Emitter id, stable during one play.
  #[cfg_attr(feature = "typescript-bindings", specta(type = f64))]
  pub id: u64,
  /// Sound reference.
  pub sound: String,
  pub kind: WorldSoundKind,
  pub category: WorldSoundCategory,
  /// Helper id of the level object the sound plays for, if any.
  pub object: Option<u32>,
  /// Position in engine space, or relative to the listener for a 2D sound.
  pub position: [f32; 3],
  pub is_2d: bool,
  /// Distance from the listener in metres; `None` for a 2D sound.
  pub distance: Option<f32>,
  /// Linear gain after volume, fade and distance, before walls; `None` until the audio has taken the sound.
  pub gain: Option<f32>,
  /// Share of the sound not blocked by the level's walls, from 0 to 1; `None` until the audio has taken the sound.
  pub occlusion: Option<f32>,
  /// Share the blocking walls let through per band (below 800 Hz, to 8 kHz, above), from 0 to 1.
  pub transmission: Option<[f32; 3]>,
  /// Share of the sound sent to the listener's reverb.
  pub reverb_send: Option<f32>,
  /// Whether the sound plays through the HRTF instead of plain panning.
  pub is_binaural: bool,
  /// Whether the sound holds one of the engine's targets and plays on the device, instead of only being simulated.
  pub is_real: bool,
  /// Whether the sound is still being read.
  pub is_loading: bool,
  /// Times the audio restarted the voice at its clock position after it starved or ended early.
  pub restarts: u32,
}
