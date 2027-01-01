use xrf_engine_target::XrayEngine;
use xrf_environment::{WeatherDescriptor, WeatherMix, WeatherPlayedKeyframe};
use xrf_math::EPS_L;
use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{
  EngineSpace, RenderClouds, RenderFog, RenderLighting, RenderRainfall, RenderSky, RenderSkyReflection, RenderTreeWind,
  RenderWind, WeatherTextureKind,
};

/// Conversion of a weather mix into scene lighting.
pub(crate) struct WeatherLighting;

impl WeatherLighting {
  /// Brightness of the sky in the vanilla engine: its colour doubled on the tonemap's scale (`sky2.vs`), times 0.33 of
  /// the blended cubes (`sky2.ps`).
  const SKY_BRIGHTNESS: f32 = 2.0 * 0.33;
  /// Brightness of the sky in the extended engine's `sky2.vs`, before its `sky2.ps` applies the tonemap's curve.
  const EXTENDED_SKY_BRIGHTNESS: f32 = 1.7;

  /// Returns the lighting of a weather mix in renderer space, as the shaders of `engine` draw it.
  ///
  /// The extended engine shows the sky through the tonemap, gives surfaces a gloss in rain alone, tints the specular,
  /// fogs particles (`particle.ps`, `particle_distort.ps`) and blurs its bloom to one side (`bloom_filter.ps`).
  ///
  /// Skies and clouds of both keyframes are given by reference; the sky's irradiance is approximated until its cubes
  /// are loaded.
  pub(crate) fn of(mix: &WeatherMix, [a, b]: &[WeatherPlayedKeyframe; 2], engine: XrayEngine) -> RenderLighting {
    let [a, b]: [&WeatherDescriptor; 2] = [&a.descriptor, &b.descriptor];
    let is_extended: bool = engine == XrayEngine::Extended;

    RenderLighting {
      sun_direction: EngineSpace::mirror(Vec3::from(mix.sun_direction)),
      sun_color: Vec3::from(mix.sun_color),
      directional_lights: Vec::new(),
      studio: 0.0,
      hemisphere_color: Vec3::new(mix.hemi_color[0], mix.hemi_color[1], mix.hemi_color[2]),
      ambient_color: Vec3::from(mix.ambient_color),
      sky_irradiance: RenderLighting::default().sky_irradiance,
      fog: Some(RenderFog {
        color: Vec3::from(mix.fog_color),
        density: mix.fog_density,
        distance: mix.fog_distance,
        far_plane: mix.far_plane,
        is_fading_particles: is_extended,
      }),
      sky: RenderSky {
        textures: [Self::find_named(&a.sky_texture), Self::find_named(&b.sky_texture)],
        environments: [Self::find_environment(a), Self::find_environment(b)],
        blend: mix.weight,
        color: Vec3::from(mix.sky_color),
        brightness: if is_extended {
          Self::EXTENDED_SKY_BRIGHTNESS
        } else {
          Self::SKY_BRIGHTNESS
        },
        is_tonemapped: is_extended,
        rotation: mix.sky_rotation,
        clouds: RenderClouds {
          textures: [Self::find_named(&a.clouds_texture), Self::find_named(&b.clouds_texture)],
          color: Vec4::from(mix.clouds_color),
          rotation: mix.clouds_rotation,
        },
        sun: if mix.weight < 0.5 { a.sun.clone() } else { b.sun.clone() },
      },
      trees: Some(RenderTreeWind {
        amplitude: mix.tree_amplitude,
        speed: mix.tree_speed,
        rotation: mix.tree_rotation,
        wave: Vec3::from(mix.tree_wave),
      }),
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
      time_of_day: mix.time,
    }
  }

  /// Lists the sky textures a keyframe's lighting samples: its cube, irradiance cube and cloud layer, where it names
  /// them.
  pub(crate) fn list_sky_textures(keyframe: &WeatherDescriptor) -> impl Iterator<Item = (String, WeatherTextureKind)> {
    [
      (Self::find_named(&keyframe.sky_texture), WeatherTextureKind::Cube),
      (Self::find_environment(keyframe), WeatherTextureKind::Cube),
      (Self::find_named(&keyframe.clouds_texture), WeatherTextureKind::Flat),
    ]
    .into_iter()
    .filter_map(|(reference, kind)| Some((reference?, kind)))
  }

  fn find_named(reference: &str) -> Option<String> {
    Some(reference.to_owned()).filter(|it| !it.is_empty())
  }

  /// Returns a keyframe's irradiance cube; a keyframe without a sky has only the suffix, which names no texture.
  fn find_environment(keyframe: &WeatherDescriptor) -> Option<String> {
    Self::find_named(&keyframe.sky_texture).and_then(|_| Self::find_named(&keyframe.sky_texture_env))
  }
}
