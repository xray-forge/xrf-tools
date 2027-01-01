use xrf_engine_target::XrayEngine;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderLight, RenderLightSpot, RenderLightVolumetrics};
use xrf_visual::{LightDescription, LightKind, LightSource};

/// Imports a light of a level or of an object, with what the engine decides by its owner: the size of its bulb and its
/// shafts.
///
/// The light is imported as it is at rest. Its colour animation, its range's jitter and its switching are played by the
/// world, frame by frame.
pub struct XrayLightImport;

impl XrayLightImport {
  /// Radius of a lamp's bulb, in metres.
  const LAMP_RADIUS: f32 = 0.05;
  /// Radius of a campfire's bed of embers, in metres.
  const CAMPFIRE_RADIUS: f32 = 0.25;
  /// Radius of a zone's idle light, the glow of its anomaly, in metres.
  const ZONE_RADIUS: f32 = 0.5;
  /// Radius of an artefact's trail light, in metres.
  const ARTEFACT_RADIUS: f32 = 0.15;
  /// Radius of a shot's flash, the flame at the muzzle, in metres.
  const SHOT_RADIUS: f32 = 0.1;
  /// Radius of an explosion's light, its fireball, in metres.
  const EXPLOSION_RADIUS: f32 = 0.5;
  /// Radius of a projectile's light, the flame of its engine, in metres.
  const PROJECTILE_RADIUS: f32 = 0.1;

  /// Share of its light that a light's shafts add across its sphere at an intensity of one: `VOLUMETRIC_SLICES` less
  /// one, each adding `fDensity` (`r3_rendertarget_accum_spot.cpp`, `accum_volumetric`).
  ///
  /// The shafts' quality sets the number of slices, and the vanilla engine divides their light by it, so it cancels
  /// out. So does their distance, which shrinks the sphere and scales the light alike.
  const SHAFT_LIGHT: f32 = 99.0 / 40.0;

  /// Intensity of a light without shaft values of its own (`light::light`).
  const DEFAULT_INTENSITY: f32 = 1.0;

  /// Intensity of every shaft in the extended engine, which forces them on by `ps_ssfx_volumetric`: 72 of 120 slices,
  /// each a third as bright.
  const EXTENDED_INTENSITY: f32 = 72.0 / 120.0 / 3.0;
  /// Scale of a point light's shafts in the extended engine (`IntensityMod`).
  const EXTENDED_POINT_INTENSITY: f32 = 0.2;
  /// Metres from the eye where the extended engine's shafts start to fade.
  const EXTENDED_FADE_START: f32 = 20.0;
  /// Share the extended engine's shafts lose a metre past `EXTENDED_FADE_START`.
  const EXTENDED_FADE_RATE: f32 = 0.01;

  /// Imports `light` as `engine` draws it.
  pub fn import(light: &LightDescription, engine: XrayEngine) -> RenderLight {
    RenderLight {
      position: Vec3::from(light.position),
      color: Vec3::from(light.color),
      range: light.range,
      max_range: light.range + light.range_jitter,
      source_radius: Self::get_source_radius(&light.source),
      spot: (light.kind == LightKind::Spot).then(|| RenderLightSpot {
        direction: Vec3::from(light.direction),
        right: Vec3::from(light.right),
        outer_angle: light.cone / 2.0,
        projector: light.projector.clone(),
      }),
      shadow_near_plane: light.near,
      is_shadowed: light.is_shadowed,
      is_baked: light.source == LightSource::Level,
      volumetrics: Self::get_volumetrics(light, engine),
    }
  }

  fn get_source_radius(source: &LightSource) -> f32 {
    match source {
      LightSource::Lamp | LightSource::Level => Self::LAMP_RADIUS,
      LightSource::Zone { .. } => Self::ZONE_RADIUS,
      LightSource::Campfire { .. } => Self::CAMPFIRE_RADIUS,
      LightSource::Artefact { .. } => Self::ARTEFACT_RADIUS,
      LightSource::Shot => Self::SHOT_RADIUS,
      LightSource::Explosion => Self::EXPLOSION_RADIUS,
      LightSource::Projectile => Self::PROJECTILE_RADIUS,
    }
  }

  /// Returns the shafts of a light: its own where it asks for them, which in the extended engine every light that
  /// describes them does, else the engine's default ones, not enabled.
  fn get_volumetrics(light: &LightDescription, engine: XrayEngine) -> RenderLightVolumetrics {
    match engine {
      XrayEngine::Vanilla => {
        let asked: Option<f32> = light
          .volumetric
          .as_ref()
          .filter(|volumetric| volumetric.is_asked)
          .map(|volumetric| volumetric.intensity);

        RenderLightVolumetrics {
          is_enabled: asked.is_some(),
          intensity: Self::SHAFT_LIGHT * asked.unwrap_or(Self::DEFAULT_INTENSITY),
          fade_start: 0.0,
          fade_rate: 0.0,
        }
      }
      XrayEngine::Extended => RenderLightVolumetrics {
        is_enabled: light.volumetric.is_some(),
        intensity: Self::SHAFT_LIGHT
          * Self::EXTENDED_INTENSITY
          * match light.kind {
            LightKind::Spot => 1.0,
            LightKind::Point => Self::EXTENDED_POINT_INTENSITY,
          },
        fade_start: Self::EXTENDED_FADE_START,
        fade_rate: Self::EXTENDED_FADE_RATE,
      },
    }
  }
}
