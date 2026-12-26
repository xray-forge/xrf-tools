use xrf_engine_target::XrayEngine;
use xrf_math::EPS_L;
use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_contract::{RenderLightShafts, RenderLightsSettings};
use xrf_visual::{LightDescription, LightKind, LightVolumetric};

use crate::feature::lighting::lights::records::light_record::LightRecord;
use crate::feature::lighting::lights::records::volumetric_light_record::VolumetricLightRecord;
use crate::lighting::lamp::light_basis::LightBasis;
use crate::scene::texture::texture_cache::TextureCache;

/// `VOLUMETRIC_SLICES`: slices in the engine's buffer, of which a light's shafts draw some.
const VOLUME_SLICES: u32 = 100;

/// `fDensity`: share of its light one slice of the shafts adds, as `volumetric_lights.wgsl` declares it too.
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

/// Shafts of a shadowed light this frame, by the rules of the view's engine.
#[derive(Clone, Copy)]
pub(crate) struct LightShafts {
  is_spot: bool,
  /// Slices drawn; a point's are multiplied by √2 for its faces.
  slices: u32,
  /// Share of the buffer the volume's depth is stretched over.
  quality: f32,
  /// Scale of the colour.
  intensity: f32,
  /// Scale that pulls the sphere towards the light and shrinks it; one leaves it whole.
  distance: f32,
  /// World-space sphere the slices fill.
  sphere: Vec4,
}

impl LightShafts {
  /// Returns the shafts a shadowed light draws this frame, seen from `eye`, by the rules of the view's engine
  /// (`r3_rendertarget_accum_spot.cpp`, `accum_volumetric`) and at the strength of the `settings`.
  ///
  /// Returns `None` when shafts are off, the light has none, or the extended engine's have faded.
  pub(crate) fn find(
    light: &LightDescription,
    basis: &LightBasis,
    eye: Vec3,
    engine: XrayEngine,
    settings: &RenderLightsSettings,
  ) -> Option<Self> {
    if !settings.is_volumetric || settings.shaft_strength <= 0.0 {
      return None;
    }

    let volumetric: LightVolumetric = Self::find_volumetric(light, engine, settings.shafts)?;
    let is_spot: bool = matches!(light.kind, LightKind::Spot);
    // In the order of the fields: slices, quality, intensity and distance.
    let (slices, quality, intensity, distance): (u32, f32, f32, f32) = match engine {
      XrayEngine::Vanilla => {
        let asked: u32 = ((VOLUME_SLICES as f32 * volumetric.quality) as u32).max(VOLUME_FEWEST_SLICES);
        let quality: f32 = asked as f32 / VOLUME_SLICES as f32;

        (
          VOLUME_SLICES,
          quality,
          volumetric.intensity / quality,
          volumetric.distance,
        )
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

        (
          slices as u32,
          slices / EXTENDED_MOST_SLICES,
          fade * part / EXTENDED_QUALITY,
          1.0,
        )
      }
    };

    Some(Self {
      is_spot,
      slices: if is_spot {
        slices
      } else {
        (slices as f32 * std::f32::consts::SQRT_2).round() as u32
      },
      quality,
      intensity: intensity * settings.shaft_strength,
      distance,
      sphere: if is_spot {
        basis.get_spatial_sphere(light)
      } else {
        basis.position.extend(light.range)
      },
    })
  }

  /// Returns the record of the shafts for light `index` in the space of `view`, with their slices.
  ///
  /// Returns `None` when neither the light nor the scene has a projector texture for them.
  pub(crate) fn find_volume(
    &self,
    basis: &LightBasis,
    record: &LightRecord,
    index: u32,
    view: Mat4,
    engine: XrayEngine,
    projector: u32,
  ) -> Option<(VolumetricLightRecord, u32)> {
    let Self {
      is_spot,
      slices,
      quality,
      intensity,
      distance,
      sphere,
    } = *self;
    // The slices fill the box about the light's sphere, pulled towards the light by `distance`.
    let centre: Vec3 = view.transform_point3(basis.position + (sphere.truncate() - basis.position) * distance);
    let radius: f32 = sphere.w * distance;
    let near: f32 = centre.z + radius;
    let shadow: Vec4 = record.shadow;
    let slot: f32 = match engine {
      XrayEngine::Vanilla if is_spot && record.up.w >= 0.0 => record.up.w,
      _ if projector != TextureCache::MISSING_SLOT => projector as f32,
      _ => LightRecord::NO_PROJECTOR,
    };

    if slot < 0.0 {
      return None;
    }

    Some((
      VolumetricLightRecord {
        near: Vec4::new(centre.x - radius, centre.y - radius, near, slices as f32),
        far: Vec4::new(
          centre.x + radius,
          centre.y + radius,
          near - 2.0 * radius / quality,
          index as f32,
        ),
        color: (record.color.truncate() * distance * intensity).extend(record.position.w / (distance * distance)),
        frustum: Vec4::new(
          shadow.x + (shadow.y - shadow.x) * distance,
          slot,
          if is_spot { 1.0 } else { 0.0 },
          0.0,
        ),
      },
      slices,
    ))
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

  /// Returns the light a metre of the shafts adds where all of the light reaches.
  ///
  /// It is the slices within the sphere over its depth, spaced as `vs_volumetric_light` spaces them, each adding
  /// `VOLUME_DENSITY` at the colour's scale. The distance shrinks the sphere and scales the colour alike, so it cancels
  /// out.
  pub(crate) fn get_density(&self) -> f32 {
    (VOLUME_SLICES - 1) as f32 * self.quality * VOLUME_DENSITY * self.intensity / (2.0 * self.sphere.w).max(EPS_L)
  }
}
