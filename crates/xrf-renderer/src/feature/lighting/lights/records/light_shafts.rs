use xrf_engine_target::XrayEngine;
use xrf_math::EPS_L;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderLightShafts, RenderLightsSettings};
use xrf_visual::{LightDescription, LightKind, LightVolumetric};

use crate::lighting::lamp::light_basis::LightBasis;

/// `VOLUMETRIC_SLICES`: slices in the engine's buffer, of which a light's shafts draw some.
const VOLUME_SLICES: u32 = 100;

/// `fDensity`: share of its light one slice of the engine's shafts adds.
const VOLUME_DENSITY: f32 = 1.0 / 40.0;

/// The engine's default shaft quality, intensity and distance for a light whose owner sets none (`light::light`).
const VOLUME_DEFAULTS: LightVolumetric = LightVolumetric {
  is_asked: false,
  quality: 1.0,
  intensity: 1.0,
  distance: 1.0,
};

/// Fewest slices of a light's shafts in the vanilla engine (`_max(10, iNumSlices)`).
const VOLUME_FEWEST_SLICES: u32 = 10;

/// Default `ps_ssfx_volumetric` of the extended engine, which forces every light's shafts on.
///
/// In order: intensity, quality, slices per unit of quality (`24 * fQuality`), and the most slices (`24 * 5`), which
/// the depth is stretched by.
const EXTENDED_INTENSITY: f32 = 1.0;
const EXTENDED_QUALITY: f32 = 3.0;
const EXTENDED_SLICES_PER_QUALITY: f32 = 24.0;
const EXTENDED_MOST_SLICES: f32 = 120.0;

/// Metres from the eye where the extended engine's shafts start to fade, and the share of intensity lost per metre past
/// it.
const EXTENDED_FADE_START: f32 = 20.0;
const EXTENDED_FADE_RATE: f32 = 0.01;

/// Scale of an omni part's shafts in the extended engine (`IntensityMod`).
const EXTENDED_PART_INTENSITY: f32 = 0.2;

/// Shafts of a shadowed light, by the rules of the view's engine (`r3_rendertarget_accum_spot.cpp`,
/// `accum_volumetric`), as the density of the air it scatters in.
pub(crate) struct LightShafts;

impl LightShafts {
  /// Returns the light a metre of a light's shafts adds where all of it reaches, seen from `eye` and at the strength of
  /// the `settings`, or `None` when shafts are off, the light has none, or the extended engine's have faded.
  ///
  /// The engine draws slices through the light's sphere, each adding `VOLUME_DENSITY` of the light at the shafts'
  /// intensity. Its shaft distance shrinks the sphere and scales the light alike, so it cancels out.
  pub(crate) fn find_density(
    light: &LightDescription,
    basis: &LightBasis,
    eye: Vec3,
    engine: XrayEngine,
    settings: &RenderLightsSettings,
  ) -> Option<f32> {
    if !settings.is_volumetric || settings.shaft_strength <= 0.0 {
      return None;
    }

    let volumetric: LightVolumetric = Self::find_volumetric(light, engine, settings.shafts)?;
    let is_spot: bool = matches!(light.kind, LightKind::Spot);
    // Share of the buffer the slices are stretched over, and the scale of their light.
    let (quality, intensity): (f32, f32) = match engine {
      XrayEngine::Vanilla => {
        let asked: u32 = ((VOLUME_SLICES as f32 * volumetric.quality) as u32).max(VOLUME_FEWEST_SLICES);
        let quality: f32 = asked as f32 / VOLUME_SLICES as f32;

        (quality, volumetric.intensity / quality)
      }
      XrayEngine::Extended => {
        let fade: f32 = EXTENDED_INTENSITY
          - ((eye.distance(basis.position) - EXTENDED_FADE_START) * EXTENDED_FADE_RATE).clamp(0.0, 1.0)
            * EXTENDED_INTENSITY;

        if fade <= 0.0 {
          return None;
        }

        let part: f32 = if is_spot { 1.0 } else { EXTENDED_PART_INTENSITY };
        let slices: f32 = (EXTENDED_SLICES_PER_QUALITY * EXTENDED_QUALITY).floor();

        (slices / EXTENDED_MOST_SLICES, fade * part / EXTENDED_QUALITY)
      }
    };
    let radius: f32 = if is_spot {
      basis.get_spatial_sphere(light).w
    } else {
      light.range
    };

    Some(
      (VOLUME_SLICES - 1) as f32 * quality * VOLUME_DENSITY * (intensity * settings.shaft_strength)
        / (2.0 * radius).max(EPS_L),
    )
  }

  /// Returns the shaft values a light draws by, or `None` when it draws none.
  ///
  /// Vanilla uses the lights that ask for shafts, and the extended engine every light that describes them. With
  /// `RenderLightShafts::Shadowed`, any other shadowed light takes the engine's defaults.
  fn find_volumetric(
    light: &LightDescription,
    engine: XrayEngine,
    shafts: RenderLightShafts,
  ) -> Option<LightVolumetric> {
    match &light.volumetric {
      Some(volumetric) if volumetric.is_asked || engine == XrayEngine::Extended => Some(volumetric.clone()),
      _ if shafts == RenderLightShafts::Shadowed => Some(VOLUME_DEFAULTS),
      _ => None,
    }
  }
}
