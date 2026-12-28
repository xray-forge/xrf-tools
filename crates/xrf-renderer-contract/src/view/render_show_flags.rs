use serde::{Deserialize, Serialize};

/// Parts of a scene a view shows, which also decide the passes its frame graph declares.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderShowFlags {
  /// Whether the weather's sky is drawn, rather than a plain backdrop.
  pub is_sky_visible: bool,
  /// Whether the weather's clouds are drawn over the sky.
  pub is_clouded: bool,
  /// Whether distant surfaces fade into the sky's haze rather than into the sky itself.
  pub is_sky_hazed: bool,
  /// Whether the weather's fog is drawn.
  pub is_fogged: bool,
  /// Whether the sun's lens flares are drawn (`disable_lens_flare 0`); its sprite and gradient are always drawn.
  pub is_lens_flared: bool,
  /// Whether the sun's light shafts are drawn, at the highest quality of `r2_sun_shafts` or the extended engine's
  /// `r2_sunshafts_mode volumetric`.
  pub is_sun_shafted: bool,
  /// Whether the level's wall marks are drawn.
  pub is_wallmarked: bool,
  /// Whether the level's particle systems play and are drawn.
  pub is_particled: bool,
  /// Whether surfaces cut out and blend as their shaders ask; when off they are drawn solid.
  pub is_alpha_visible: bool,
  /// Whether calibration props are drawn ahead of the camera's position when they were first shown.
  ///
  /// They are a sphere with a grey card's albedo, a white sphere, a metal mirror and a colour chart, lit as the level's
  /// surfaces are.
  pub is_calibration_visible: bool,
  /// Whether a viewport without a scene draws a ground grid under a plain sky; when off it shows the window's clear
  /// colour.
  pub is_grid_visible: bool,
}

impl Default for RenderShowFlags {
  fn default() -> Self {
    Self {
      is_sky_visible: true,
      is_clouded: true,
      is_sky_hazed: false,
      is_fogged: true,
      is_lens_flared: true,
      is_sun_shafted: true,
      is_wallmarked: true,
      is_particled: true,
      is_alpha_visible: true,
      is_calibration_visible: false,
      is_grid_visible: false,
    }
  }
}
