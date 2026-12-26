use xrf_engine_target::XrayEngine;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{CameraView, RenderLightsSettings};

use crate::feature::scene::drawable::casters::light_casters::LightCasters;
use crate::scene::level::level_time::LevelTime;

/// Inputs of a view's frame for its scene's local lights: camera, settings, engine rules and lighting model.
#[derive(Clone, Copy)]
pub(crate) struct LightsFrame {
  pub camera: CameraView,
  pub settings: RenderLightsSettings,
  pub engine: XrayEngine,
  /// Progressive meshes' `start` and `end` screen areas, between which a shadowed light fades.
  pub lod: (f32, f32),
  /// Wind amplitude the trees lean by; a face over swaying trees is drawn again.
  pub sway_amplitude: f32,
  /// Casters beside the static scene, such as the grass's cards, for the faces of lights near the eye.
  pub casters: Option<LightCasters>,
  /// Whether the view lights in linear light, with the authored colours decoded (`RenderColorSpace::Linear`).
  pub is_linear: bool,
  /// Whether the lights' specular weight follows their light (`RenderViewOptions::is_specular_linear`).
  pub is_specular_linear: bool,
  /// Weather's ambient in the engine's units, which each light is anchored over at the anchored levels
  /// (`anchored_light`); `None` elsewhere.
  pub anchor: Option<Vec3>,
  /// Whether the lamps fall off by the windowed inverse square (`RenderViewOptions::is_falloff_inverse_square`), where
  /// intensity follows the square of the range.
  pub is_falloff_inverse_square: bool,
  /// Scale of a local light in the engine's units: `LightUnits::local` times `LightUnits::light_gain` at the
  /// pre-exposure.
  pub light_scale: f32,
  /// Level clock for the lights' animations, shaft noise and face draw times.
  pub time: LevelTime,
  /// Whether the view's camera cut away this frame, so the faces it sees are drawn at once.
  pub is_cut: bool,
}

impl LightsFrame {
  /// Returns whether the view casts the lights' shadows.
  pub(crate) fn is_shadowing(&self) -> bool {
    self.settings.is_enabled && self.settings.is_shadowed
  }
}
