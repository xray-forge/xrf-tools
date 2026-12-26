use xrf_math::glam::{Vec2, Vec4};
use xrf_renderer_contract::RenderRefractiveWaterSettings;
use xrf_renderer_core::ShaderStruct;

use crate::feature::weather::water::refractive::refractive_water_frame::RefractiveWaterFrame;

/// Settings of the refractive water, as the shaders' `RefractiveWater`: its strengths, the wind and rain, the scroll of
/// its maps, and the tracing of its reflection.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "RefractiveWater")]
pub(crate) struct RefractiveWaterUniform {
  pub refraction: f32,
  pub turbidity: f32,
  pub soft_border: f32,
  pub reflectivity: f32,
  /// Blur of the reflection, then the noise that mixes the clear reflection in.
  pub reflection_blur: f32,
  pub blur_noise: f32,
  /// One when the reflection is drawn this frame, then one when its history is valid.
  pub reflected: f32,
  pub history: f32,
  /// Wind speed as a share of its strongest, which strengthens the waves.
  pub wind_strength: f32,
  /// Strengths of the sun's highlight and of the caustics.
  pub specular: f32,
  pub caustics: f32,
  /// Height of the waves, strength of the rain's ripples, and density of the rain.
  pub parallax_height: f32,
  pub ripples: f32,
  pub rain: f32,
  /// Strength with which the repeat of the maps is broken up.
  pub variation: f32,
  /// Metres that a reflected ray missed by the screen is traced against the level, the same as for the surfaces'
  /// reflections; zero without tracing.
  pub trace_distance: f32,
  /// Frames a pixel waits between its rays, the history held meanwhile, then the frame count.
  pub trace_interleave: u32,
  pub trace_frame: u32,
  /// Factor on `trace_interleave` for a still, dim reflection; one for no extra wait.
  pub dim_turns: u32,
  /// Steps of the reflection's screen march.
  pub march_steps: u32,
  /// Share of its colour that the reflection keeps.
  pub vibrance: f32,
  /// Side in metres of the tile that the refractive drops' rings repeat over (`RainUniform::get_rings`), zero without
  /// them, then their reach from the eye in metres, and their strength as a share of the designed one.
  ///
  /// The rings replace those of the ripple map.
  pub rings_tile: f32,
  pub rings_reach: f32,
  pub rings_strength: f32,
  /// One when every pixel traces every frame and the screen resolves only plants.
  pub fully_traced: u32,
  /// Metres from the eye within which plants are also left to the traced grass cards
  /// (`WaterFeature::follow_grass_cards`).
  pub plant_reach: f32,
  /// Offset from the eye to the square of the drops, in renderer `x` and `z`. A ring inside it belongs to a drop seen
  /// landing.
  pub rings_aim: Vec2,
  /// Offsets of the map reads, with the fields of `RefractiveWaterScroll`.
  pub heights: Vec4,
  pub wave_runs: Vec4,
  pub flow_scrolls: Vec4,
  pub ripple_clocks: Vec4,
  pub gust_offset: Vec2,
  pub _pad: [f32; 2],
}

impl RefractiveWaterUniform {
  /// Creates the uniform from the settings and one `frame` of the weather, the scroll and the reflection.
  pub(crate) fn new(settings: &RenderRefractiveWaterSettings, frame: RefractiveWaterFrame) -> Self {
    let RefractiveWaterFrame {
      wind,
      rain,
      scroll,
      is_reflected,
      has_history,
      trace,
    } = frame;

    Self {
      refraction: settings.refraction,
      turbidity: settings.turbidity,
      soft_border: settings.soft_border,
      reflectivity: settings.reflectivity,
      reflection_blur: settings.reflection_blur,
      blur_noise: settings.blur_noise,
      reflected: u32::from(is_reflected) as f32,
      history: u32::from(has_history) as f32,
      wind_strength: wind.get_strength(),
      specular: settings.specular,
      caustics: settings.caustics,
      parallax_height: settings.parallax_height,
      ripples: settings.ripples,
      rain,
      variation: settings.variation,
      trace_distance: trace.distance,
      trace_interleave: trace.turns,
      trace_frame: trace.frame,
      dim_turns: trace.dim_turns.max(1),
      march_steps: trace.march_steps,
      fully_traced: u32::from(trace.is_full),
      vibrance: settings.vibrance,
      heights: scroll.heights,
      wave_runs: scroll.wave_runs,
      flow_scrolls: scroll.flow_scrolls,
      ripple_clocks: scroll.ripple_clocks,
      gust_offset: scroll.gust_offset,
      ..Default::default()
    }
  }
}
