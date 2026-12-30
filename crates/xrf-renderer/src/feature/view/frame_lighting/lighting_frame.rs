use xrf_math::glam::Vec4;

use crate::feature::image::exposure::adaptation::exposure_decisions::ExposureDecisions;
use crate::lighting::unit::daylight::Daylight;
use crate::lighting::unit::light_units::LightUnits;

/// Per-frame values a viewport adds to its lighting before the uniform is written: exposure, display, sky state and
/// clocks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LightingFrame {
  /// Exposure decisions of the view for this frame.
  pub exposure: ExposureDecisions,
  /// Display parameters of the present pass (`DisplayMode::get_display`).
  pub display: Vec4,
  /// Luminance of one engine light unit in cd/m², for the weather and for the local lights.
  pub light_units: LightUnits,
  /// Real-world sun at the physical levels; `None` at the other levels and under the engine's light.
  pub daylight: Option<Daylight>,
  /// Blend from the first keyframe's sky to the second's, moved to the uploaded one while the other still uploads.
  pub sky_blend: f32,
  /// Whether both irradiance cubes are uploaded; until then a fallback colour lights the hemisphere.
  pub is_irradiance_up: bool,
  /// Drift of the cloud layers over their textures (`SkyFeature::get_cloud_drift`).
  pub cloud_drift: Vec4,
  /// Sun sprite colour times its fade, then half its side as a share of its distance; zero when none is drawn.
  pub sun_sprite: Vec4,
}
