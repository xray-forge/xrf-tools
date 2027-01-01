use xrf_math::EPS_L;
use xrf_renderer_contract::{
  RenderClouds, RenderFog, RenderLighting, RenderRainfall, RenderSky, RenderTreeWind, RenderWind,
};

/// Blend between two lightings.
pub(crate) struct WeatherFade;

impl WeatherFade {
  /// Returns the lighting at `progress` of a fade, with every value blended.
  ///
  /// The skies move from one pair to the other in thirds, so neither sky slot switches to a new cube while it is
  /// visible.
  pub(crate) fn blend(from: &RenderLighting, to: &RenderLighting, progress: f32) -> RenderLighting {
    let t: f32 = progress.clamp(0.0, 1.0);

    if t >= 1.0 {
      return to.clone();
    }

    let lerp = |a: f32, b: f32| a + (b - a) * t;

    RenderLighting {
      sun_direction: from.sun_direction.lerp(to.sun_direction, t).normalize_or_zero(),
      sun_color: from.sun_color.lerp(to.sun_color, t),
      directional_lights: to.directional_lights.clone(),
      studio: lerp(from.studio, to.studio),
      hemisphere_color: from.hemisphere_color.lerp(to.hemisphere_color, t),
      ambient_color: from.ambient_color.lerp(to.ambient_color, t),
      sky_irradiance: from.sky_irradiance.lerp(to.sky_irradiance, t),
      fog: match (from.fog, to.fog) {
        (Some(a), Some(b)) => Some(RenderFog {
          color: a.color.lerp(b.color, t),
          density: lerp(a.density, b.density),
          distance: lerp(a.distance, b.distance),
          far_plane: lerp(a.far_plane, b.far_plane),
          is_fading_particles: b.is_fading_particles,
        }),
        (_, fog) => fog,
      },
      sky: Self::fade_sky(&from.sky, &to.sky, t),
      trees: match (from.trees, to.trees) {
        (Some(a), Some(b)) => Some(RenderTreeWind {
          amplitude: lerp(a.amplitude, b.amplitude),
          speed: lerp(a.speed, b.speed),
          rotation: lerp(a.rotation, b.rotation),
          wave: a.wave.lerp(b.wave, t),
        }),
        (_, trees) => trees,
      },
      water_intensity: lerp(from.water_intensity, to.water_intensity),
      sun_shafts: lerp(from.sun_shafts, to.sun_shafts),
      rain: Self::fade_rain(from.rain, to.rain, t),
      wind: RenderWind {
        direction: lerp(from.wind.direction, to.wind.direction),
        speed: lerp(from.wind.speed, to.wind.speed),
      },
      sky_reflection: to.sky_reflection,
      is_specular_tinted: to.is_specular_tinted,
      is_bloom_one_sided: to.is_bloom_one_sided,
      lightning_strike: to.lightning_strike.clone(),
      // Both lightings have the same time of day: a fade changes the weather, and jumps of the clock are cuts.
      time_of_day: to.time_of_day,
    }
  }

  /// Blends rain, taking missing rain as zero density; below `EPS_L` there is no rain.
  fn fade_rain(from: Option<RenderRainfall>, to: Option<RenderRainfall>, t: f32) -> Option<RenderRainfall> {
    let either: RenderRainfall = to.or(from)?;
    let lerp = |a: f32, b: f32| a + (b - a) * t;
    let density: f32 = lerp(from.map_or(0.0, |it| it.density), to.map_or(0.0, |it| it.density));
    let (from, to) = (from.unwrap_or(either), to.unwrap_or(either));

    (density >= EPS_L).then(|| RenderRainfall {
      color: from.color.lerp(to.color, t),
      density,
    })
  }

  fn fade_sky(from: &RenderSky, to: &RenderSky, t: f32) -> RenderSky {
    // One blend weight drives every slot in the shader, so either all slots are walked or none.
    let is_walked: bool = from.textures != to.textures
      || from.environments != to.environments
      || from.clouds.textures != to.clouds.textures;
    let walked = |a: &[Option<String>; 2], b: &[Option<String>; 2]| {
      let leaving: Slots<'_> = Slots {
        pair: a,
        blend: from.blend,
      };
      let coming: Slots<'_> = Slots {
        pair: b,
        blend: to.blend,
      };

      if is_walked {
        Self::walk(leaving, coming, t)
      } else {
        Self::move_blend(leaving, coming, t)
      }
    };
    let (textures, blend) = walked(&from.textures, &to.textures);
    let (environments, _) = walked(&from.environments, &to.environments);
    // Clouds are walked with the skies, whose blend weight they share in the shader.
    let (clouds, _) = walked(&from.clouds.textures, &to.clouds.textures);

    RenderSky {
      textures,
      environments,
      blend,
      color: from.color.lerp(to.color, t),
      brightness: from.brightness + (to.brightness - from.brightness) * t,
      is_tonemapped: to.is_tonemapped,
      rotation: from.rotation + (to.rotation - from.rotation) * t,
      clouds: RenderClouds {
        textures: clouds,
        color: from.clouds.color.lerp(to.clouds.color, t),
        rotation: from.clouds.rotation + (to.clouds.rotation - from.clouds.rotation) * t,
      },
      sun: to.sun.clone(),
    }
  }

  /// Moves only the blend weight of two slots whose pairs stay the same.
  fn move_blend(from: Slots<'_>, to: Slots<'_>, t: f32) -> ([Option<String>; 2], f32) {
    (to.pair.clone(), from.blend + (to.blend - from.blend) * t)
  }

  /// Walks two slots from one pair to another.
  ///
  /// The first third moves the old pair to its heavier half, the second blends that half to the new pair's heavier one,
  /// and the last moves the new pair to its own blend.
  fn walk(from: Slots<'_>, to: Slots<'_>, t: f32) -> ([Option<String>; 2], f32) {
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let phase: f32 = t * 3.0;
    let from_heavier: usize = usize::from(from.blend >= 0.5);
    let to_heavier: usize = usize::from(to.blend >= 0.5);

    if phase < 1.0 {
      (from.pair.clone(), mix(from.blend, from_heavier as f32, phase))
    } else if phase < 2.0 {
      (
        [from.pair[from_heavier].clone(), to.pair[to_heavier].clone()],
        phase - 1.0,
      )
    } else {
      (to.pair.clone(), mix(to_heavier as f32, to.blend, phase - 2.0))
    }
  }
}

/// Contents of the two sky slots, and the weight of the blend from the first to the second.
struct Slots<'a> {
  pair: &'a [Option<String>; 2],
  blend: f32,
}
