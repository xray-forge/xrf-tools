use xrf_engine_target::XrayEngine;
use xrf_math::EPS_L;
use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_visual::{LightDescription, LightKind, LightVolumetric};

use crate::contract::feature::lighting::lights::render_lights_settings::RenderLightsSettings;
use crate::contract::feature::weather::render_light_shafts::RenderLightShafts;
use crate::feature::lighting::lights::records::light_record::LightRecord;
use crate::feature::lighting::lights::records::volumetric_light_record::VolumetricLightRecord;
use crate::lighting::lamp::light_basis::LightBasis;
use crate::scene::texture::texture_cache::TextureCache;

/// `VOLUMETRIC_SLICES`: the slices the engines' buffer holds, of which a light's shafts draw some.
const VOLUME_SLICES: u32 = 100;

/// `fDensity`: what one slice of a light's shafts adds of its light, as `volumetric_lights.wgsl` holds it too.
const VOLUME_DENSITY: f32 = 1.0 / 40.0;

/// The engine's own shaft quality, intensity and distance for a light whose owner sets none (`light::light`).
const VOLUME_DEFAULTS: LightVolumetric = LightVolumetric {
  is_asked: false,
  quality: 1.0,
  intensity: 1.0,
  distance: 1.0,
};

/// OpenXRay's fewest slices a light's shafts draw (`_max(10, iNumSlices)`).
const VOLUME_FEWEST_SLICES: u32 = 10;

/// Monolith's `ps_ssfx_volumetric` as it ships, which forces every light's shafts on: their intensity and quality, its
/// slices a quality (`24 * fQuality`), and the most a quality draws (`24 * 5`), which its depth is stretched by.
const MONOLITH_INTENSITY: f32 = 1.0;
const MONOLITH_QUALITY: f32 = 3.0;
const MONOLITH_SLICES_PER_QUALITY: f32 = 24.0;
const MONOLITH_MOST_SLICES: f32 = 120.0;

/// Metres from the eye Monolith's shafts start fading at, and the share of their intensity a metre past it takes.
const MONOLITH_FADE_START: f32 = 20.0;
const MONOLITH_FADE_RATE: f32 = 0.01;

/// What Monolith scales an omni part's shafts by (`IntensityMod`).
const MONOLITH_PART_INTENSITY: f32 = 0.2;

/// A shadowed light's shafts as the view's engine gives them out this frame.
#[derive(Clone, Copy)]
pub(crate) struct LightShafts {
  is_spot: bool,
  /// The slices drawn, a point's widened by √2 for its faces.
  slices: u32,
  /// The share of the buffer the volume's depth is stretched over.
  quality: f32,
  /// The colour's scale.
  intensity: f32,
  /// How far towards the light its sphere is pulled.
  distance: f32,
  /// The sphere the slices fill, in the world.
  sphere: Vec4,
}

impl LightShafts {
  /// The shafts a shadowed light draws this frame, seen from `eye`, as the view's engine gives them out
  /// (`r3_rendertarget_accum_spot.cpp`, `accum_volumetric`) to the lights the `settings` pick, at their strength: none
  /// where the settings turn shafts off or it is given none, or where Monolith's have faded.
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
    // The slices drawn, the share of the buffer the volume's depth is stretched over, the colour's scale and the
    // distance.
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
        let fade: f32 = MONOLITH_INTENSITY
          - ((eye.distance(basis.position) - MONOLITH_FADE_START) * MONOLITH_FADE_RATE).clamp(0.0, 1.0)
            * MONOLITH_INTENSITY;

        if fade <= 0.0 {
          return None;
        }

        let part: f32 = if is_spot { 1.0 } else { MONOLITH_PART_INTENSITY };
        let slices: f32 = (MONOLITH_SLICES_PER_QUALITY * MONOLITH_QUALITY).floor();

        (
          slices as u32,
          slices / MONOLITH_MOST_SLICES,
          fade * part / MONOLITH_QUALITY,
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

  /// The shafts as volume `index` draws them, and its slices, in the `view`'s space.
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
    // The light's sphere pulled towards it by its distance, in view space: the box the slices fill.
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

  /// The shaft values a light draws by, where it draws any: as the view's engine reads its description, the ones that
  /// ask under vanilla and every described one under the extended engine, whose Monolith forces them on; or, where the
  /// view asks for every shadowed light's (`RenderLightShafts::Shadowed`), the engine's defaults for any that does not
  /// ask.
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

  /// What a metre of the shafts adds of the light where all of it reaches: the slices standing within the sphere over
  /// its depth, spaced by the buffer's steps over the depth the quality stretches (`vs_volumetric_light`), each adding
  /// `VOLUME_DENSITY` at the colour's scale; the distance shrinks the sphere and scales the colour alike, so it falls
  /// out.
  pub(crate) fn get_density(&self) -> f32 {
    (VOLUME_SLICES - 1) as f32 * self.quality * VOLUME_DENSITY * self.intensity / (2.0 * self.sphere.w).max(EPS_L)
  }
}
