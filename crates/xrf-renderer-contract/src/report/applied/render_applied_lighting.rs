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
  /// Hemisphere light as combine binds it.
  pub hemisphere: [f32; 3],
  /// Distance fog, or `None`.
  pub fog: Option<RenderAppliedFog>,
  /// `rain_density`, 0 in dry weather.
  pub rain_density: f32,
  /// `trees_amplitude`, 0 when trees stand still.
  pub tree_sway: f32,
  /// `water_intensity`.
  pub water_intensity: f32,
}
