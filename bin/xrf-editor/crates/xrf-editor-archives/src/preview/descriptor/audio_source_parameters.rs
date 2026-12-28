use serde::Serialize;
use xray_sound::XraySoundParameters;

/// X-Ray source parameters from the first vorbis comment of a sound.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AudioSourceParameters {
  pub min_distance: f32,
  pub max_distance: f32,
  pub base_volume: f32,
  pub game_type: u32,
  pub max_ai_distance: f32,
}

impl From<&XraySoundParameters> for AudioSourceParameters {
  fn from(parameters: &XraySoundParameters) -> Self {
    Self {
      min_distance: parameters.min_distance,
      max_distance: parameters.max_distance,
      base_volume: parameters.base_volume,
      game_type: parameters.game_type.into(),
      max_ai_distance: parameters.max_ai_distance,
    }
  }
}
