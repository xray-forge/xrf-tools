use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Settings of refractive water.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderRefractiveWaterSettings {
  /// Distance the waves shift the scene under the water.
  #[setting(min = 0, max = 2)]
  pub refraction: f32,
  /// Murkiness; higher clouds the water into its own colour at a smaller depth.
  #[setting(min = 0, max = 10)]
  pub turbidity: f32,
  /// Depth over which the water's edge fades into the ground, in metres.
  #[setting(min = 0, max = 1)]
  pub soft_border: f32,
  /// Strength of the reflection, on top of Fresnel; 0 for none.
  #[setting(min = 0, max = 1)]
  pub reflectivity: f32,
  /// Blur of the reflection.
  #[setting(min = 0, max = 1)]
  pub reflection_blur: f32,
  /// Share of noise that mixes the clear reflection into the blurred one.
  #[setting(min = 0, max = 1)]
  pub blur_noise: f32,
  /// Saturation of the reflection: 0 is grey, 1 is unchanged.
  #[setting(min = 0, max = 1)]
  pub vibrance: f32,
  /// Brightness of the sun's highlight.
  #[setting(min = 0, max = 10)]
  pub specular: f32,
  /// Brightness of the caustics on the bottom.
  #[setting(min = 0, max = 1)]
  pub caustics: f32,
  /// Height of the waves in the parallax; 0 draws the water flat.
  #[setting(min = 0, max = 0.1)]
  pub parallax_height: f32,
  /// Strength of rain ripples; 0 for none.
  #[setting(min = 0, max = 1)]
  pub ripples: f32,
  /// Speed of every scrolling texture; 1 is the designed speed, 0 stops the water.
  #[setting(min = 0, max = 2)]
  pub flow: f32,
  /// Speed the water keeps without wind; 1 is the designed speed, 0 stops it in still air.
  #[setting(min = 0, max = 1)]
  pub calm_flow: f32,
  /// Strength of the measures that hide the textures' repeat; 0 leaves it visible.
  ///
  /// They tile the second layer differently, fade in a broad layer with distance, and bend and mix the colour reads.
  #[setting(min = 0, max = 1)]
  pub variation: f32,
}

impl Default for RenderRefractiveWaterSettings {
  /// Returns the designed look with dimmer caustics, slower calm water, less visible repeats and a reflection at full
  /// saturation.
  fn default() -> Self {
    Self {
      refraction: 0.6,
      turbidity: 3.0,
      soft_border: 0.05,
      reflectivity: 0.8,
      reflection_blur: 0.8,
      blur_noise: 1.0,
      vibrance: 1.0,
      specular: 6.0,
      caustics: 0.05,
      parallax_height: 0.05,
      ripples: 0.5,
      flow: 1.0,
      calm_flow: 0.2,
      variation: 0.75,
    }
  }
}
