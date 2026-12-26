use xrf_math::glam::{Vec2, Vec4};
use xrf_renderer_core::ShaderStruct;

use crate::pass::view::noise_turn::NoiseTurn;

/// Settings of the wet surfaces, as the shaders' `Wet` (`shaders/common/wet.wgsl`): the rain, the clock, the engine,
/// the rain shadow map, and the state of the puddles.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Wet")]
pub(crate) struct WetUniform {
  /// `RainDensity.x`, the density of the falling rain, which drives the splashes and ripples; zero once it stops.
  pub density: f32,
  /// Clock of the splashes and ripples in seconds, within `RainUniform::CLOCK_PERIOD`.
  pub time: f32,
  /// One on the extended engine.
  pub is_extended: f32,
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
  /// Wetness of the level, the share of flat terrain that puddles may cover, the most a puddle reflects, and the
  /// strength of the rain's ripples.
  pub puddles: Vec4,
  /// Metres that puddles are drawn to, their fill, the storminess of the recent rain, and how far a long rain has
  /// soaked the level.
  pub puddle_state: Vec4,
  /// One when the reflections are drawn, so the gloss is wet as far as the rain reaches and not only over the engine's
  /// metres, then that reach in metres; the rest is unused.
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
}

impl WetUniform {
  /// Share of the wind's speed that gusts drift at, then their least and most speed in metres a second.
  const GUST_SPEED: (f32, f32, f32) = (0.5, 1.0, 12.0);
  /// Metres after which the gusts' drift repeats: a whole number of the noise's 70 m tiles and, at half the drift, of
  /// its 29 m tiles (`GUST_TILES` in `shaders/frame/wet_patch.wgsl`).
  pub(crate) const GUST_REPEAT: f64 = 2030.0;

  /// Metres that wetness creeps under a cover from its wet edges, once a long rain has soaked the level.
  pub(crate) const CREEP_MOST: f32 = 1.5;

  /// Returns the velocity of the gusts for a wind: downwind, as the rain leans, in renderer space.
  pub(crate) fn get_gust(direction: f32, speed: f32) -> Vec2 {
    let (share, least, most): (f32, f32, f32) = Self::GUST_SPEED;
    let speed: f32 = (speed * share).clamp(least, most);

    Vec2::new(-direction.sin() * speed, -direction.cos() * speed)
  }

  /// Returns the offset in pixels of the cover's noise for the noise's `frame`.
  pub(crate) fn get_cover_noise(frame: u32) -> f32 {
    NoiseTurn::get_gradient(frame, NoiseTurn::FRAMES)
  }
}
