use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Colour of the fog at the anchored light level; the other levels and gamma lighting use the weather's.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderFogColour {
  /// Fog colour of the weather, as in the game.
  Weather,
  /// Equal mix of the weather's fog colour and the sky's colour along the view.
  #[default]
  Blend,
  /// Colour of the sky along the view, so the land fades into the sky without a seam.
  Sky,
}

impl RenderFogColour {
  /// Returns the sky's share in the fog's colour.
  pub fn get_sky_share(self) -> f32 {
    match self {
      Self::Weather => 0.0,
      Self::Blend => 0.5,
      Self::Sky => 1.0,
    }
  }
}
