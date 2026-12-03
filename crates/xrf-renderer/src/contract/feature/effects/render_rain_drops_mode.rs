use serde::{Deserialize, Serialize};
use xrf_renderer_derive::RenderSettingSchema;

/// How the falling rain is drawn.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, RenderSettingSchema, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RenderRainDropsMode {
  /// The engine's streaks: its rain texture tinted by the weather's rain colour.
  #[default]
  Streaks,
  /// Thin drops falling slower where the camera looks, each bending a blurred copy of the scene behind it and lit by a
  /// glint of the light about it and the sky's brightness, and splashes bending what they land on.
  RefractiveDrops,
}
