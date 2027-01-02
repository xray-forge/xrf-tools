use serde::{Deserialize, Serialize};

use crate::report::applied::render_applied_fog::RenderAppliedFog;

/// Current light of the weather, with its keyframes blended, as the passes bind it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderAppliedLighting {
  /// Direction sunlight travels, in renderer space.
  pub sun_direction: [f32; 3],
  /// Colour of the sun, times its light scale.
  pub sun_color: [f32; 3],
  /// Ambient light as combine binds it: doubled, held above a minimum, times its light scale.
  pub ambient: [f32; 3],
  /// Light of the sky, times its light scale.
  pub sky_light: [f32; 3],
  /// Distance fog, or `None`.
  pub fog: Option<RenderAppliedFog>,
  /// Density of the rain, 0 in dry weather.
  pub rain_density: f32,
  /// Amplitude of the trees' sway, 0 when they stand still.
  pub tree_sway: f32,
  /// Brightness of the water.
  pub water_intensity: f32,
}
