use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Physical camera effects applied after the resolve: motion blur, depth of field, vignette, chromatic aberration and
/// film grain.
///
/// Every effect is off by default; the other fields shape each one.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderCameraSettings {
  /// Whether moving things blur along their motion while the shutter is open.
  pub is_motion_blurred: bool,
  /// Share of a frame the shutter stays open: 0 is closed, 0.5 is film's 180° shutter, 1 is the whole frame.
  #[setting(min = 0, max = 1)]
  pub shutter: f32,
  /// Longest motion blur, as a share of the frame's height.
  #[setting(min = 0.005, max = 0.2)]
  pub motion_limit: f32,
  /// Whether things nearer or farther than the focus distance blur by depth of field.
  pub is_defocused: bool,
  /// Aperture as an f-number; lower opens the lens wider and keeps less in focus.
  #[setting(min = 1, max = 22)]
  pub f_stop: f32,
  /// Distance from the camera to the focus plane, in metres; a pick in the viewer sets it.
  #[setting(min = 0.1, max = 2000)]
  pub focus_distance: f32,
  /// Sensor height in millimetres, which with the field of view gives the focal length; 24 is full-frame film.
  #[setting(min = 4, max = 56)]
  pub sensor_height: f32,
  /// Whether the lens darkens the corners of the frame.
  pub is_vignetted: bool,
  /// Share of the lens's natural corner falloff that is shown.
  #[setting(min = 0, max = 1)]
  pub vignette_strength: f32,
  /// Whether film grain is added, varying every frame.
  pub is_grained: bool,
  /// Strength of the grain, which also varies with the brightness of the frame.
  #[setting(min = 0, max = 1)]
  pub grain_strength: f32,
  /// Size of a grain, in pixels.
  #[setting(min = 1, max = 4)]
  pub grain_size: f32,
  /// Whether the lens splits red and blue apart towards the edges of the frame.
  pub is_aberrated: bool,
  /// Strength of the colour split at the corners.
  #[setting(min = 0, max = 1)]
  pub aberration_strength: f32,
}

impl Default for RenderCameraSettings {
  /// Returns every effect off, with natural strengths for when one is on.
  ///
  /// These are a 180° shutter with blur up to 4% of the frame's height, a full-frame sensor at f/2.8 focused at 10 m,
  /// half the vignette and colour split, and light, fine grain.
  fn default() -> Self {
    Self {
      is_motion_blurred: false,
      shutter: 0.5,
      motion_limit: 0.04,
      is_defocused: false,
      f_stop: 2.8,
      focus_distance: 10.0,
      sensor_height: 24.0,
      is_vignetted: false,
      vignette_strength: 0.5,
      is_grained: false,
      grain_strength: 0.3,
      grain_size: 1.6,
      is_aberrated: false,
      aberration_strength: 0.5,
    }
  }
}

impl RenderCameraSettings {
  /// Returns whether motion blur or depth of field is on.
  pub fn is_blurred(&self) -> bool {
    self.is_motion_blurred || self.is_defocused
  }

  /// Returns the settings with every effect off.
  ///
  /// A picture stitched from several views, such as map tiles, needs this because per-view effects show at the seams.
  pub fn without_effects(&self) -> Self {
    Self {
      is_motion_blurred: false,
      is_defocused: false,
      is_vignetted: false,
      is_grained: false,
      is_aberrated: false,
      ..*self
    }
  }
}
