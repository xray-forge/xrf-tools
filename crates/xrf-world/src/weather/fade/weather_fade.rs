use xrf_math::EPS_L;
use xrf_renderer_contract::{
  RenderClouds, RenderFog, RenderLighting, RenderRainfall, RenderSky, RenderSkyCubes, RenderSkyKind, RenderWind,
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
      sky_light_color: from.sky_light_color.lerp(to.sky_light_color, t),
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
      tree_sway: match (from.tree_sway, to.tree_sway) {
        (Some(a), Some(b)) => Some(a.lerp(b, t)),
        (_, sway) => sway,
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
      daylight: to.daylight,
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
    let (RenderSkyKind::Cubes(a), RenderSkyKind::Cubes(b)) = (&from.kind, &to.kind);
    // One blend weight drives every slot in the shader, so either all slots are walked or none.
    let is_walked: bool =
      a.textures != b.textures || a.irradiance != b.irradiance || from.clouds.textures != to.clouds.textures;
    let walked = |old: &[Option<String>; 2], new: &[Option<String>; 2]| {
      let leaving: Slots<'_> = Slots {
        pair: old,
        blend: from.blend,
      };
      let coming: Slots<'_> = Slots {
        pair: new,
        blend: to.blend,
      };

      if is_walked {
        Self::walk(leaving, coming, t)
      } else {
        Self::move_blend(leaving, coming, t)
      }
    };
    let (textures, blend) = walked(&a.textures, &b.textures);
    let (irradiance, _) = walked(&a.irradiance, &b.irradiance);
    // Clouds are walked with the skies, whose blend weight they share in the shader.
    let (clouds, _) = walked(&from.clouds.textures, &to.clouds.textures);

    RenderSky {
      kind: RenderSkyKind::Cubes(RenderSkyCubes {
        textures,
        irradiance,
        color: a.color.lerp(b.color, t),
        brightness: a.brightness + (b.brightness - a.brightness) * t,
        is_tonemapped: b.is_tonemapped,
        rotation: a.rotation + (b.rotation - a.rotation) * t,
      }),
      blend,
      clouds: RenderClouds {
        textures: clouds,
        color: from.clouds.color.lerp(to.clouds.color, t),
        rotation: from.clouds.rotation + (to.clouds.rotation - from.clouds.rotation) * t,
        drift: to.clouds.drift,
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
