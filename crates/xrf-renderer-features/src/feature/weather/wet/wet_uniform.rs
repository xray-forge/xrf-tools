use xrf_math::glam::{Vec2, Vec4};
use xrf_renderer_contract::{RenderWetSurfaces, RenderWind};
use xrf_renderer_core::ShaderStruct;

use crate::feature::effects::rain::rain_uniform::RainUniform;
use crate::pass::view::noise_turn::NoiseTurn;

/// Settings of the wet surfaces, as the shaders' `Wet` (`shaders/common/wet.wgsl`): the rain, the clock, what water
/// does to a surface, the rain shadow map, and the state of the puddles.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Wet")]
pub struct WetUniform {
  /// `RainDensity.x`, the density of the falling rain, which drives the splashes and ripples; zero once it stops.
  pub density: f32,
  /// Clock of the splashes and ripples in seconds, within `RainUniform::CLOCK_PERIOD`.
  pub time: f32,
  /// Gloss that a fully wet white surface gains.
  pub gloss_gain: f32,
  /// One with the puddled rain's wetting.
  pub is_puddled: f32,
  /// Centre of the rain shadow map in `x` and `z`, its half width, and the height it is seen from.
  ///
  /// `cover_state` holds its side in texels, its depth in metres, the metres that wetness creeps under a cover, and
  /// this frame's offset of the creep's noise in pixels.
  pub cover: Vec4,
  pub cover_state: Vec4,
  /// Centre of the level surface map in `x` and `z`, its half width, and the height it is seen from.
  ///
  /// `surface_shape` holds its side in texels, its depth in metres and the side of a puddle site cell in metres.
  pub surface: Vec4,
  pub surface_shape: Vec4,
  /// Wetness of the level, the share of flat terrain that puddles may cover, an unused zero, and the strength of the
  /// rain's ripples.
  pub puddles: Vec4,
  /// Metres that puddles are drawn to, their fill, the storminess of the recent rain, and how far a long rain has
  /// soaked the level.
  pub puddle_state: Vec4,
  /// One when the reflections are drawn, so the gloss is wet as far as the rain reaches and not only over the engine's
  /// metres, then that reach in metres, then the depth in metres where the splashes end; the rest is unused.
  pub reach: Vec4,
  /// Drift of the gusts in metres along renderer `x` and `z`, within `GUST_REPEAT`, then the scroll of the calm waves
  /// within one repeat of their map (`WetDrift::get`).
  pub drift: Vec4,
  /// Centre of the level's water map in `x` and `z`, its half width, and the height it is seen from, by which ground
  /// under water is found.
  pub water: Vec4,
  /// One when puddles fill the relief of the parallax occlusion; the rest is unused.
  pub relief: Vec4,
  /// Peak wetness of the wet spell, which the surfaces in the rain reach, and the share of it left as the level dries;
  /// the rest is unused.
  pub drying: Vec4,
  /// Side in metres of the tile that the refractive drops' rings repeat over (`RainUniform::get_rings`), their reach
  /// from the eye in metres, and their strength as a share of the designed one; the rest is unused.
  ///
  /// The rings replace those of the ripple maps. The side is zero for the engine's streaks and without rain.
  pub rings: Vec4,
  /// Offset from the eye to the square of the drops, in renderer `x` and `z`; the rest is unused. A ring inside it
  /// belongs to a drop seen landing.
  pub rings_aim: Vec4,
  /// Runs a second through the splashes' volume, repeats a second of the flow's map down a wall, how far the flow bends
  /// a normal, and the lift of both normals (`get_patterns`).
  pub patterns: Vec4,
  /// Least share of its colour that a wet surface keeps, then the share the level's wetness gives back; the rest is
  /// unused.
  pub darkening: Vec4,
}

impl WetUniform {
  /// Share of the wind's speed that gusts drift at, then their least and most speed in metres a second.
  const GUST_SPEED: (f32, f32, f32) = (0.5, 1.0, 12.0);
  /// Metres after which the gusts' drift repeats: a whole number of the noise's 70 m tiles and, at half the drift, of
  /// its 29 m tiles (`GUST_TILES` in `shaders/frame/wet_patch.wgsl`).
  pub(crate) const GUST_REPEAT: f64 = 2030.0;

  /// Metres that wetness creeps under a cover from its wet edges, once a long rain has soaked the level.
  pub(crate) const CREEP_MOST: f32 = 1.5;

  /// Steps in which the flow's rate falls from an upright wall to level ground (`FLOW_SLIDE_STEPS` in
  /// `shaders/frame/wet_patch.wgsl`).
  pub(crate) const FLOW_SLIDE_STEPS: f64 = 10.0;

  /// Returns the rates, the bend and the lift of the water's patterns on `surfaces` (`patterns`).
  pub(crate) fn get_patterns(surfaces: &RenderWetSurfaces) -> Vec4 {
    Vec4::new(
      Self::get_repeating_rate(surfaces.splash_rate, 1.0),
      Self::get_repeating_rate(surfaces.flow_rate, Self::FLOW_SLIDE_STEPS),
      surfaces.flow_strength,
      surfaces.normal_lift,
    )
  }

  /// Returns the rate nearest to `rate` whose every `steps`th part repeats a whole number of times in the clock's
  /// period, so that the clock's wrap moves no pattern.
  fn get_repeating_rate(rate: f32, steps: f64) -> f32 {
    let repeats: f64 = f64::from(rate) * RainUniform::CLOCK_PERIOD / steps;

    (repeats.round() * steps / RainUniform::CLOCK_PERIOD) as f32
  }

  /// Returns the velocity of the gusts downwind, in renderer `x` and `z`.
  pub(crate) fn get_gust(wind: RenderWind) -> Vec2 {
    let (share, least, most): (f32, f32, f32) = Self::GUST_SPEED;
    let speed: f32 = (wind.speed * share).clamp(least, most);

    wind.get_downwind() * Vec2::new(speed, -speed)
  }

  /// Returns the offset in pixels of the cover's noise for the noise's `frame`.
  pub(crate) fn get_cover_noise(frame: u32) -> f32 {
    NoiseTurn::get_gradient(frame, NoiseTurn::FRAMES)
  }
}
