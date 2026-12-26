use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::tracing::render_reflection_mode::RenderReflectionMode;
use crate::feature::tracing::render_reflection_probe_resolution::RenderReflectionProbeResolution;
use crate::feature::tracing::render_trace_size::RenderTraceSize;

/// Settings of reflections: on glossy surfaces, on refractive water, and the ray tracing that both fall back to.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderReflectionSettings {
  /// Reflections of the surfaces (ground, puddles, wet and glossy ones): the engine's sky cube or a screen-space trace.
  pub mode: RenderReflectionMode,
  /// Multiplier of the surfaces' reflections; 1 follows the material.
  #[setting(min = 0, max = 4)]
  pub intensity: f32,
  /// Longest reflection ray in metres, for the surfaces and the water; past 200 a ray leaves the frame before its end.
  #[setting(min = 5, max = 200)]
  pub distance: f32,
  /// Distance to which rain makes the ground glossy enough to reflect, in metres, fading over the last fifth; the
  /// engine wets 25 metres.
  #[setting(min = 25, max = 1000, integer)]
  pub reach: f32,
  /// Resolution the surfaces' rays are traced at.
  pub trace_size: RenderTraceSize,
  /// Most cells of the depth pyramid a surface's ray crosses; a rough surface's ray crosses half as many.
  #[setting(
    min = RenderReflectionSettings::STEPS_RANGE.0,
    max = RenderReflectionSettings::STEPS_RANGE.1,
    recommended = [32, 128],
    wasted_above = 96
  )]
  pub steps: u32,
  /// Resolution of the reflection probe, read by rays that hit nothing on screen.
  pub probe: RenderReflectionProbeResolution,
  /// Brightness of the sky's highlights in traced reflections; 1 matches the engine's sky picture.
  #[setting(min = 0.5, max = 3)]
  pub sky_gain: f32,
  /// Highest roughness that is traced, fading over the last third into the prefiltered sky that rougher surfaces
  /// reflect.
  #[setting(min = 0.2, max = 1, recommended = [0.4, 0.7])]
  pub trace_roughness: f32,
  /// Whether dry surfaces that reflect only a dielectric's 4% are traced.
  ///
  /// When off they reflect the prefiltered sky until rain wets them, and only metal and glass-like surfaces are traced.
  pub is_dry_traced: bool,
  /// Whether each 2 by 2 block of traced pixels gets rays by what it shows, as in Battlefield V and AMD's SSSR.
  ///
  /// Bright, sharp reflections and puddles trace every pixel, dim or blurred ones two, and ones that are both, or
  /// rough, one. The rest are filled from their neighbours. When off, every pixel traces its own ray.
  pub is_ray_budgeted: bool,
  /// Whether refractive water reflects the screen; when off it reflects the sky cube only.
  pub is_water_reflected: bool,
  /// Steps of the water's march over the screen.
  #[setting(
    min = RenderReflectionSettings::WATER_STEPS_RANGE.0,
    max = RenderReflectionSettings::WATER_STEPS_RANGE.1,
    recommended = [12, 24],
    wasted_above = 24
  )]
  pub water_steps: u32,
  /// Whether rays that miss on screen are traced against the level's static geometry by hardware ray query.
  ///
  /// A hit is lit and replaces the sky. It covers the surfaces and the water while each reflects; a device without ray
  /// queries reflects the sky.
  pub is_traced: bool,
  /// Frames between traced rays of a pixel that misses on screen; the last result is kept in between.
  ///
  /// A higher interval costs less but refreshes reflections later.
  #[setting(min = 1, max = RenderReflectionSettings::TRACE_INTERVAL_MOST)]
  pub trace_interval: u32,
  /// Whether the water traces every pixel every frame while `is_traced` is on, with grass cards within their reach.
  ///
  /// It reflects things the screen cannot show, such as the underside of a pipe, for one ray per water pixel and a
  /// frame-sized request list. When off, the screen is used first and only its misses are traced, every
  /// `trace_interval` frames.
  pub is_water_fully_traced: bool,
}

impl Default for RenderReflectionSettings {
  /// Returns the engine's reflections: surfaces reflect the cube only, and refractive water reflects the screen.
  ///
  /// The surfaces' trace has settings for when it is drawn.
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
  /// Default of `steps`, and its allowed range below.
  pub const STEPS: u32 = 96;
  pub const STEPS_RANGE: (u32, u32) = (16, 128);
  /// Default of `water_steps`, and its allowed range below.
  pub const WATER_STEPS: u32 = 16;
  pub const WATER_STEPS_RANGE: (u32, u32) = (8, 32);
  /// Default of `trace_interval`, and its maximum below.
  pub const TRACE_INTERVAL: u32 = 2;
  pub const TRACE_INTERVAL_MOST: u32 = 8;
  /// Default of `trace_roughness`.
  pub const TRACE_ROUGHNESS: f32 = 0.6;

  /// Returns whether the surfaces' reflections are traced: the mode is on, and the intensity and distance are above
  /// zero.
  pub fn is_drawn(&self) -> bool {
    self.mode == RenderReflectionMode::ScreenSpace && self.intensity > 0.0 && self.distance > 0.0
  }
}
