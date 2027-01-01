use xrf_math::EPS_L;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderLight, RenderLightShafts, RenderLightVolumetrics, RenderLightsSettings};
use xrf_renderer_scene::LightBasis;

/// Shafts of a shadowed light, as the density of the air it scatters in.
pub(crate) struct LightShafts;

impl LightShafts {
  /// Returns the light a metre of a light's shafts adds where all of it reaches, seen from `eye` and at the strength of
  /// the `settings`, or `None` when shafts are off, the light has none, or they have faded.
  pub(crate) fn find_density(
    light: &RenderLight,
    basis: &LightBasis,
    eye: Vec3,
    settings: &RenderLightsSettings,
  ) -> Option<f32> {
    let RenderLightVolumetrics {
      is_enabled,
      intensity,
      fade_start,
      fade_rate,
    } = light.volumetrics;

    if !settings.is_volumetric
      || settings.shaft_strength <= 0.0
      || !(is_enabled || settings.shafts == RenderLightShafts::Shadowed)
    {
      return None;
    }

    let fade: f32 = 1.0 - ((eye.distance(basis.position) - fade_start) * fade_rate).clamp(0.0, 1.0);

    if fade <= 0.0 {
      return None;
    }

    let width: f32 = 2.0 * basis.get_spatial_sphere(light).w;

    Some(intensity * fade * settings.shaft_strength / width.max(EPS_L))
  }
}
