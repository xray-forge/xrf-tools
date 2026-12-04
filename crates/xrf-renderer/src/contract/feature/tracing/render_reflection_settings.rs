use serde::{Deserialize, Serialize};
use xrf_renderer_derive::RenderSettingSchema;

use crate::contract::feature::tracing::render_reflection_mode::RenderReflectionMode;
use crate::contract::feature::tracing::render_reflection_probe_resolution::RenderReflectionProbeResolution;
use crate::contract::feature::tracing::render_trace_size::RenderTraceSize;

/// What the frame reflects, in three parts: the surfaces' screen-space reflections (the ground, puddles, wet and glossy
/// surfaces), the refractive water's own reflection of the screen (rivers and lakes), and the ray trace both take what
/// the screen misses from.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, RenderSettingSchema, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderReflectionSettings {
  // The renderer's own bounds: a surface's specular share of what it reflects is its material's by the intensity,
  // one as a dielectric reflects, so four shows a wet road's trees four times as strong; past two hundred metres a ray
  // leaves the frame long before its steps reach; the rain wets the ground for them out to the reach, a kilometre at
  // most.
  /// The surfaces' reflections: the engine's sky cube alone, or traced over the screen.
  pub mode: RenderReflectionMode,
  /// What scales the specular's share of what a surface reflects, one as its material reflects.
  #[setting(min = 0, max = 4)]
  pub intensity: f32,
  /// Metres a reflection ray goes at most, the surfaces' and the water's traces alike.
  #[setting(min = 5, max = 200)]
  pub distance: f32,
  /// Metres out to which the rain wets the ground's gloss for the rays to trace, fading over the last fifth; the
  /// engine alone wets it over 25 m.
  #[setting(min = 25, max = 1000, integer)]
  pub reach: f32,
  /// The size the surfaces' rays are traced at.
  pub trace_size: RenderTraceSize,
  /// Cells of the depth pyramid a surface's ray crosses at most, half of them for a rough one.
  #[setting(min = 16, max = 128, recommended = [32, 128], wasted_above = 96)]
  pub steps: u32,
  /// How fine the reflection probe a ray meeting nothing on the screen reads is.
  pub probe: RenderReflectionProbeResolution,
  /// How far the sky's highlights are scaled at its white as light for the traced reflections, one as the engine's sky
  /// picture shows them.
  #[setting(min = 0.5, max = 3)]
  pub sky_gain: f32,
  /// Whether the rays meet the grass: walked over the depth as the grass left it, rather than as it stood before the
  /// grass drew, so blades and tufts stand in the reflections as solid as they draw, and stop rays behind them.
  pub is_grass_reflected: bool,
  /// The roughness past which a surface is not traced and reflects the prefiltered sky alone, the traced reflection
  /// fading into it over the last third: 0.6 by default, 0.4 as Unreal's Lumen traces.
  #[setting(min = 0.2, max = 1, recommended = [0.4, 0.7])]
  pub trace_roughness: f32,
  /// Whether a dry level's surfaces are traced where they show little of what they reflect, a dielectric's 4%; off,
  /// they reflect the prefiltered sky alone until the rain wets them, and only metal and glass-like surfaces trace.
  pub is_dry_traced: bool,
  /// Whether each quad of traced pixels takes rays by what it shows, as Battlefield V's and AMD's SSSR's budgets do:
  /// every pixel where a bright, sharp reflection or a puddle stands, two where it is dim or blurred, one where both or
  /// rough, the rest filled from their neighbours; off, every traced pixel walks its own ray.
  pub is_ray_budgeted: bool,
  /// Whether the refractive water reflects the screen; off, it reflects the sky cube alone and keeps the rest of its
  /// look.
  pub is_water_reflected: bool,
  /// Steps the water's reflection marches over the screen.
  #[setting(min = 8, max = 32, recommended = [12, 24], wasted_above = 24)]
  pub water_steps: u32,
  /// Whether a ray the screen does not answer is traced against the level's static geometry by hardware ray query,
  /// its hit lit, in place of the sky: the surfaces' while they are drawn, the water's while it reflects; a device
  /// without ray queries reflects the sky.
  pub is_traced: bool,
  /// Frames a pixel the screen does not answer waits between its traced rays, the last answer held between. Every
  /// interval trades how soon a reflection refreshes against the rays traced a frame, none advised over another.
  #[setting(min = 1, max = 8)]
  pub trace_interval: u32,
  /// Whether, while traced, the water traces every pixel every frame, hitting grass cards within their reach, with the
  /// screen answering only plants beyond them.
  ///
  /// This reflects what the screen cannot show (a cable's lit side, a pipe's underside, reed blades) at a ray per water
  /// pixel per frame plus a frame-sized request list. Off, the screen answers first and the trace takes its misses on
  /// its turns.
  pub is_water_fully_traced: bool,
}

impl Default for RenderReflectionSettings {
  /// The engine's own: the surfaces reflect the cube alone and the water the screen. For when the surfaces are traced,
  /// rays of 150 metres at half size over 96 cells at full strength over ground wet to 300 metres, budgeted, the sky's
  /// highlights a quarter brighter as their light; the water marches 16 steps; a missed pixel is traced every other
  /// frame, and the water, once traced, traces fully.
  fn default() -> Self {
    Self {
      mode: RenderReflectionMode::CubeMap,
      intensity: 1.0,
      distance: 150.0,
      reach: 300.0,
      trace_size: RenderTraceSize::Half,
      steps: Self::STEPS,
      probe: RenderReflectionProbeResolution::R512,
      sky_gain: 1.25,
      is_grass_reflected: false,
      trace_roughness: Self::TRACE_ROUGHNESS,
      is_dry_traced: false,
      is_ray_budgeted: true,
      is_water_reflected: true,
      water_steps: Self::WATER_STEPS,
      is_traced: false,
      trace_interval: Self::TRACE_INTERVAL,
      is_water_fully_traced: true,
    }
  }
}

impl RenderReflectionSettings {
  /// The surfaces' walk, by default, and the most and least it may be.
  pub const STEPS: u32 = 96;
  pub const STEPS_RANGE: (u32, u32) = (16, 128);
  /// The water's march, by default, and the most and least it may be.
  pub const WATER_STEPS: u32 = 16;
  pub const WATER_STEPS_RANGE: (u32, u32) = (8, 32);
  /// Frames between a missed pixel's traced rays, by default, and the most it may be.
  pub const TRACE_INTERVAL: u32 = 2;
  pub const TRACE_INTERVAL_MOST: u32 = 8;
  /// The roughness past which a surface is not traced, by default.
  pub const TRACE_ROUGHNESS: f32 = 0.6;

  /// Whether the surfaces' reflections are traced at all: in screen space, and their intensity and distance above none.
  pub fn is_drawn(&self) -> bool {
    self.mode == RenderReflectionMode::ScreenSpace && self.intensity > 0.0 && self.distance > 0.0
  }

  /// The surfaces' walk, held to its range.
  pub fn get_steps(&self) -> u32 {
    self.steps.clamp(Self::STEPS_RANGE.0, Self::STEPS_RANGE.1)
  }

  /// The water's march, held to its range.
  pub fn get_water_steps(&self) -> u32 {
    self
      .water_steps
      .clamp(Self::WATER_STEPS_RANGE.0, Self::WATER_STEPS_RANGE.1)
  }

  /// Frames between a missed pixel's traced rays, held to one to `TRACE_INTERVAL_MOST`.
  pub fn get_trace_interval(&self) -> u32 {
    self.trace_interval.clamp(1, Self::TRACE_INTERVAL_MOST)
  }
}
