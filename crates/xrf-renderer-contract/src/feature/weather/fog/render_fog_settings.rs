use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::weather::fog::render_fog_mode::RenderFogMode;

/// Settings of the fog beyond the weather's own keys, most of them for the height fog.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderFogSettings {
  /// Type of fog, either the weather's distance fog or one that is also thicker near the ground and tinted towards the
  /// sun.
  pub mode: RenderFogMode,
  /// Distance above and below the world's zero height over which the height fog grows from none to full, in metres.
  #[setting(min = 1, max = 20)]
  pub height: f32,
  /// Extra thickness of the distance fog where the height fog is full; 1 doubles it.
  #[setting(min = 0, max = 5)]
  pub density: f32,
  /// Strength of the sun's colour in the height fog when looking towards the sun.
  #[setting(min = 0, max = 1)]
  pub sun_color: f32,
  /// Strength at which bright parts of the frame blur into the height fog; 0 for none.
  #[setting(min = 0, max = 1)]
  pub scattering: f32,
  /// Fog share at which fogged surfaces start to fade into the sky, reaching it at full fog; height fog only.
  ///
  /// At 0 they fade by the square of the fog, as in X-Ray, which shows the sky through the middle distance.
  #[setting(min = 0, max = 0.95)]
  pub sky_fade: f32,
  /// Share of the fog's colour taken from the sky along the view, at the anchored light level only.
  ///
  /// At 0 the fog keeps the weather's colour, as in X-Ray; at 1 it takes the sky's alone.
  #[setting(min = 0, max = 1)]
  pub sky_color: f32,
}

impl Default for RenderFogSettings {
  /// Returns the engine's distance fog, with settings for the height fog.
  ///
  /// Scattering is off, as it draws halos around things that stand in fog. The sky gives most of the colour, so land
  /// fades into it, and the weather the rest, so far shapes still show against it.
  fn default() -> Self {
    Self {
      mode: RenderFogMode::Distance,
      height: 8.0,
      density: 0.4,
      sun_color: 0.1,
      scattering: 0.0,
      sky_fade: 0.75,
      sky_color: 0.75,
    }
  }
}

impl RenderFogSettings {
  pub fn is_height_fog(&self) -> bool {
    self.mode == RenderFogMode::Height
  }

  /// Returns whether bright parts of the frame blur into the fog, which needs height fog.
  pub fn is_scattered(&self) -> bool {
    self.is_height_fog() && self.scattering > 0.0
  }
}
