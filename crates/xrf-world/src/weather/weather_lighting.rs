use std::f32::consts::TAU;

use xrf_engine_target::XrayEngine;
use xrf_environment::{WeatherDescriptor, WeatherMix, WeatherPlayedKeyframe};
use xrf_math::EPS_L;
use xrf_math::glam::{Vec2, Vec3, Vec4};
use xrf_renderer_contract::{
  RenderClouds, RenderFog, RenderFoliageSway, RenderLighting, RenderRainfall, RenderSky, RenderSkyCubes, RenderSkyKind,
  RenderSkyReflection, RenderWind, WeatherTextureKind,
};
use xrf_visual::EngineSpace;

use crate::weather::weather_daylight::WeatherDaylight;

/// Conversion of a weather mix into scene lighting.
pub(crate) struct WeatherLighting;

impl WeatherLighting {
  /// Brightness of the sky in the vanilla engine: its colour doubled on the tonemap's scale (`sky2.vs`), times 0.33 of
  /// the blended cubes (`sky2.ps`).
  const SKY_BRIGHTNESS: f32 = 2.0 * 0.33;
  /// Brightness of the sky in the extended engine's `sky2.vs`, before its `sky2.ps` applies the tonemap's curve.
  const EXTENDED_SKY_BRIGHTNESS: f32 = 1.7;
  /// Least ambient light that `phase_combine` allows.
  const LEAST_AMBIENT: f32 = 0.001;
  /// Drift of the two cloud layers, in repeats of their texture a second.
  ///
  /// The directions are `setHP(PI_DIV_4, 0)` and `setHP(PI_DIV_4 + PI_DIV_8, 0)` as `CEnvironment::RenderClouds` packs
  /// them into bytes, times `CLOUD_SPEED0` and `CLOUD_SPEED1` (`shared/cloudconfig.h`), on `timers.z`, which runs at a
  /// tenth of real time.
  const CLOUD_DRIFT: [Vec2; 2] = [
    Vec2::new(-0.709_803_9 * 0.1 * 0.1, 0.701_960_8 * 0.1 * 0.1),
    Vec2::new(-0.929_411_8 * 0.05 * 0.1, 0.380_392_2 * 0.05 * 0.1),
  ];
  /// Sky of `default_clear` at noon, and its irradiance.
  const NOON_SKY: &str = "sky\\sky_7_cube";
  const NOON_SKY_IRRADIANCE: &str = "sky\\sky_7_cube#small";

  /// Returns the lighting while no weather plays: noon of `default_clear` without its fog, with the sway of a weather
  /// that sets none (`CEnvDescriptor::load`).
  pub(crate) fn of_noon() -> RenderLighting {
    RenderLighting {
      sky: Self::get_noon_sky(),
      tree_sway: Some(Self::get_tree_sway(0.005, 1.0, 10.0, [0.1, 0.01, 0.11])),
      ..RenderLighting::default()
    }
  }

  /// Returns the sky of `default_clear` at noon, which an asset shown without a level reflects too.
  pub(crate) fn get_noon_sky() -> RenderSky {
    let both = |reference: &str| [Some(reference.to_owned()), Some(reference.to_owned())];

    RenderSky {
      kind: RenderSkyKind::Cubes(RenderSkyCubes {
        textures: both(Self::NOON_SKY),
        irradiance: both(Self::NOON_SKY_IRRADIANCE),
        ..RenderSkyCubes::default()
      }),
      ..RenderSky::default()
    }
  }

  /// Returns the lighting of a weather mix in renderer space, as the shaders of `engine` draw it.
  ///
  /// The extended engine shows the sky through the tonemap, gives surfaces a gloss in rain alone, tints the specular,
  /// fogs particles (`particle.ps`, `particle_distort.ps`) and blurs its bloom to one side (`bloom_filter.ps`).
  ///
  /// The engine doubles the ambient and the hemisphere where it lights surfaces with them, and the hemisphere once more
  /// where the irradiance cubes weigh it, so the colours are given at that strength.
  ///
  /// Skies and clouds of both keyframes are given by reference; the sky's irradiance is approximated until its cubes
  /// are loaded.
  pub(crate) fn of(mix: &WeatherMix, [a, b]: &[WeatherPlayedKeyframe; 2], engine: XrayEngine) -> RenderLighting {
    let [a, b]: [&WeatherDescriptor; 2] = [&a.descriptor, &b.descriptor];
    let is_extended: bool = engine == XrayEngine::Extended;
    let nearest: &WeatherDescriptor = if mix.weight < 0.5 { a } else { b };

    RenderLighting {
      sun_direction: EngineSpace::mirror(Vec3::from(mix.sun_direction)),
      sun_color: Vec3::from(mix.sun_color),
      directional_lights: Vec::new(),
      studio: 0.0,
      sky_light_color: Vec3::new(mix.hemi_color[0], mix.hemi_color[1], mix.hemi_color[2]) * 4.0,
      ambient_color: (Vec3::from(mix.ambient_color) * 2.0).max(Vec3::splat(Self::LEAST_AMBIENT)),
      sky_irradiance: RenderLighting::default().sky_irradiance,
      fog: Some(RenderFog {
        color: Vec3::from(mix.fog_color),
        density: mix.fog_density,
        distance: mix.fog_distance,
        far_plane: mix.far_plane,
        is_fading_particles: is_extended,
      }),
      sky: RenderSky {
        kind: RenderSkyKind::Cubes(RenderSkyCubes {
          textures: [Self::find_named(&a.sky_texture), Self::find_named(&b.sky_texture)],
          irradiance: [Self::find_irradiance(a), Self::find_irradiance(b)],
          color: Vec3::from(mix.sky_color),
          brightness: if is_extended {
            Self::EXTENDED_SKY_BRIGHTNESS
          } else {
            Self::SKY_BRIGHTNESS
          },
          is_tonemapped: is_extended,
          rotation: mix.sky_rotation,
        }),
        blend: mix.weight,
        clouds: RenderClouds {
          textures: [Self::find_named(&a.clouds_texture), Self::find_named(&b.clouds_texture)],
          color: Vec4::from(mix.clouds_color),
          rotation: mix.clouds_rotation,
          drift: Self::CLOUD_DRIFT,
        },
        sun: nearest.sun.clone(),
      },
      tree_sway: Some(Self::get_tree_sway(
        mix.tree_amplitude,
        mix.tree_speed,
        mix.tree_rotation,
        mix.tree_wave,
      )),
      water_intensity: mix.water_intensity,
      sun_shafts: mix.sun_shafts_intensity,
      // Below `EPS_L` there is no rain.
      rain: (mix.rain_density >= EPS_L).then(|| RenderRainfall {
        color: Vec3::from(mix.rain_color),
        density: mix.rain_density,
      }),
      wind: RenderWind {
        direction: mix.wind_direction,
        speed: mix.wind_speed,
      },
      sky_reflection: if is_extended {
        RenderSkyReflection::RainGloss
      } else {
        RenderSkyReflection::SurfaceGloss
      },
      is_specular_tinted: is_extended,
      is_bloom_one_sided: is_extended,
      lightning_strike: None,
      daylight: WeatherDaylight::of(mix.time, nearest.sun.as_deref()),
    }
  }

  /// Lists the sky textures a keyframe's lighting samples: its cube, irradiance cube and cloud layer, where it names
  /// them.
  pub(crate) fn list_sky_textures(keyframe: &WeatherDescriptor) -> impl Iterator<Item = (String, WeatherTextureKind)> {
    [
      (Self::find_named(&keyframe.sky_texture), WeatherTextureKind::Cube),
      (Self::find_irradiance(keyframe), WeatherTextureKind::Cube),
      (Self::find_named(&keyframe.clouds_texture), WeatherTextureKind::Flat),
    ]
    .into_iter()
    .filter_map(|(reference, kind)| Some((reference?, kind)))
  }

  /// Returns the trees' sway from `trees_amplitude`, `trees_speed` in radians a second, `trees_rotation` in seconds a
  /// turn and `trees_wave` in radians a metre along the engine's axes.
  fn get_tree_sway(amplitude: f32, speed: f32, rotation: f32, wave: [f32; 3]) -> RenderFoliageSway {
    RenderFoliageSway {
      amplitude,
      turn_period: rotation,
      wave_vector: EngineSpace::mirror(Vec3::from(wave)) / TAU,
      wave_frequency: speed / TAU,
    }
  }

  fn find_named(reference: &str) -> Option<String> {
    Some(reference.to_owned()).filter(|it| !it.is_empty())
  }

  /// Returns a keyframe's irradiance cube; a keyframe without a sky has only the suffix, which names no texture.
  fn find_irradiance(keyframe: &WeatherDescriptor) -> Option<String> {
    Self::find_named(&keyframe.sky_texture).and_then(|_| Self::find_named(&keyframe.sky_texture_env))
  }
}
