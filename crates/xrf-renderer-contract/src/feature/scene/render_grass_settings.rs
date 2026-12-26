use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::scene::render_foliage_settings::RenderFoliageSettings;
use crate::feature::scene::render_grass_bending_settings::RenderGrassBendingSettings;

/// Largest planting radius in metres, whatever the settings ask; past it the buffers outgrow any device.
pub(crate) const RENDER_MAX_GRASS_RADIUS: f32 = 512.0;

/// Settings of the grass (`CDetailManager`), planted on the GPU around the camera as the engine plants it.
///
/// The engine's defaults are a radius of 49 metres and a density of 0.6 (`r__detail_radius`, `r__detail_density`).
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderGrassSettings {
  pub is_enabled: bool,
  /// Spacing of the grass (`r__detail_density`): 0.2 is the densest, 0.99 the sparsest.
  ///
  /// The console allows 0.1. Below 0.2 the buffers of the widest radius exceed what the GPU process can hold, and the
  /// renderer crashes.
  #[setting(min = 0.2, max = 0.99)]
  pub density: f32,
  /// Radius around the camera grass is planted in, in whole metres (`r__detail_radius`).
  #[setting(min = 49, max = 450, integer, wasted_above = 300)]
  pub radius: f32,
  /// Scale of every planted tuft (`r__detail_height`).
  #[setting(min = 0.5, max = 2)]
  pub height: f32,
  /// Wind motion of trees and grass, and the sunlight on their leaves.
  pub foliage: RenderFoliageSettings,
  /// Steepest slope grass is planted on, in degrees, thinning out over the last fifth; 90 plants on any ground, as the
  /// engine does.
  #[setting(min = 10, max = 90)]
  pub slope_limit: f32,
  /// Whether a tuft stands along the ground's normal rather than straight up.
  pub is_aligned: bool,
  /// Bending of the grass by the camera and by things that move through it.
  pub bending: RenderGrassBendingSettings,
  /// Whether the grass casts shadows, which neither engine does.
  ///
  /// Contact shadows work within `shadow_radius`. Card shadows (`GrassCards`) are traced for the sun and the lamps
  /// under ray reconstruction or traced occlusion. Otherwise they are drawn for the sun only, into its
  /// `shadow_cascades` nearest cascades, as Screen Space Shaders' `ssfx_grass_shadows` does.
  pub is_shadowed: bool,
  /// Distance from the camera to which grass casts shadows, in metres, fading over the last fifth.
  ///
  /// Card shadows also end where their cascades do.
  #[setting(min = 5, max = 150)]
  pub shadow_radius: f32,
  /// Share of the light a blade blocks in every grass shadow; 1 shades like a wall, less lets light through.
  #[setting(min = 0, max = 1)]
  pub shadow_strength: f32,
  /// Number of the sun's nearest cascades the grass cards are drawn into; 0 leaves the contact shadows only.
  ///
  /// The fourth cascade starts past the greatest `shadow_radius`, so 3 is enough.
  #[setting(min = 0, max = 4, recommended = [0, 3], wasted_above = 3)]
  pub shadow_cascades: u32,
}

impl Default for RenderGrassSettings {
  /// Returns the engine's grass, which casts no shadow.
  fn default() -> Self {
    Self {
      is_enabled: true,
      density: 0.6,
      radius: 49.0,
      height: 1.0,
      foliage: RenderFoliageSettings::default(),
      slope_limit: 90.0,
      is_aligned: false,
      bending: RenderGrassBendingSettings::default(),
      is_shadowed: false,
      shadow_radius: 50.0,
      shadow_strength: 0.7,
      shadow_cascades: 0,
    }
  }
}

impl RenderGrassSettings {
  /// Returns whether the grass casts shadows of any strength.
  pub fn is_casting(&self) -> bool {
    self.is_shadowed && self.get_shadow_strength() > 0.0
  }

  /// Returns the share of the light a blade blocks, from 0 to 1; NaN gives 1.
  pub fn get_shadow_strength(&self) -> f32 {
    if self.shadow_strength.is_nan() {
      1.0
    } else {
      self.shadow_strength.clamp(0.0, 1.0)
    }
  }

  /// Returns the planting radius in metres, from 0 to `RENDER_MAX_GRASS_RADIUS`; NaN gives 0.
  pub fn get_radius(&self) -> f32 {
    if self.radius.is_nan() {
      0.0
    } else {
      self.radius.clamp(0.0, RENDER_MAX_GRASS_RADIUS)
    }
  }
}
