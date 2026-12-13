use xrf_engine_target::XrayEngine;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{CameraView, RenderLightsSettings};

use crate::feature::scene::drawable::casters::light_casters::LightCasters;
use crate::scene::level::level_time::LevelTime;

/// What a view's frame hands its scene's local lights: the camera and settings, the engine whose rules give out their
/// shafts, what has their shadow faces drawn again, and how its lights are lit.
#[derive(Clone, Copy)]
pub(crate) struct LightsFrame {
  pub camera: CameraView,
  pub settings: RenderLightsSettings,
  pub engine: XrayEngine,
  /// The progressive meshes' `start` and `end` screen areas, which a shadowed light fades between.
  pub lod: (f32, f32),
  /// The wind amplitude the trees lean by; a face over swaying trees is drawn again.
  pub sway_amplitude: f32,
  /// What the drawable kinds beside the static scene cast into the faces of the lights near the eye (the grass's cards).
  pub casters: Option<LightCasters>,
  /// Whether the view lights in linear light, the lights' authored colours decoded (`RenderColorSpace::Linear`).
  pub is_linear: bool,
  /// Whether the lights' specular weight follows their light (`RenderViewOptions::is_specular_linear`).
  pub is_specular_linear: bool,
  /// The weather's ambient in the engine's units, which each light is anchored over at the anchored levels
  /// (`anchored_light`); none elsewhere.
  pub anchor: Option<Vec3>,
  /// Whether the lamps fall off by the windowed inverse square (`RenderViewOptions::is_falloff_inverse_square`), whose
  /// intensity follows the square of a light's range.
  pub is_falloff_inverse_square: bool,
  /// The scale a local light in the engine's units is written at: its unit (`LightUnits::local`) by the lights' gain
  /// (`LightUnits::light_gain`) at the pre-exposure.
  pub light_scale: f32,
  /// The level's clock for the lights' animations, shaft noise and face draw times.
  pub time: LevelTime,
  /// Whether the view's camera cut away this frame, which draws the faces it sees at once.
  pub is_cut: bool,
}

impl LightsFrame {
  /// Whether it casts the lights' shadows, its faces asked for.
  pub(crate) fn is_shadowing(&self) -> bool {
    self.settings.is_enabled && self.settings.is_shadowed
  }
}
