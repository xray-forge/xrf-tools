use xrf_renderer_contract::{RenderWaterMode, RenderWaterSettings};
use xrf_renderer_core::ShaderStruct;

use crate::frame::level_time::LevelTime;

/// Settings that every water shader reads as `Water`: the clock, the settings that the kinds of water share, and the
/// weather's `water_intensity`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Water")]
pub(crate) struct WaterUniform {
  /// Clock of the water in seconds, within `PERIOD`.
  pub time: f32,
  /// Height and speed of the engine's wave, `W_POSITION_SHIFT_HEIGHT` and `W_POSITION_SHIFT_SPEED`. The height is zero
  /// for every other water (`get_wave_height`).
  pub wave_height: f32,
  pub wave_speed: f32,
  /// Factors on the scroll of the normal layers and on the sky's reflection.
  pub ripple: f32,
  pub reflection: f32,
  /// The weather's `water_intensity`.
  pub intensity: f32,
  /// One when soft water reads the depth behind it, `r2_soft_water`.
  pub soft: f32,
  /// One when the water writes its distortion.
  pub distorted: f32,
  /// `time` of the last frame, from which the wave's motion is measured.
  pub previous_time: f32,
}

impl WaterUniform {
  /// Seconds after which the water's clock repeats: a hundred times the 20π turn of the normal layers, and a whole
  /// number of the wave's 2π. The march noise and jitter that it also drives show no repeat.
  pub(crate) const PERIOD: f64 = 2000.0 * std::f64::consts::PI;

  /// Creates the uniform from the settings at `time`, with the wave still until `following` gives it a last frame.
  pub(crate) fn new(settings: &RenderWaterSettings, intensity: f32, time: LevelTime) -> Self {
    let time: f32 = time.get_phase(Self::PERIOD);

    Self {
      time,
      previous_time: time,
      wave_height: Self::get_wave_height(settings),
      wave_speed: settings.wave_speed,
      ripple: settings.ripple,
      reflection: settings.reflection,
      intensity,
      soft: u32::from(settings.is_soft) as f32,
      distorted: u32::from(settings.is_distorted) as f32,
    }
  }

  /// Returns the height of the wave: the setting for the engine's water, zero for every other water.
  ///
  /// The refractive water has its waves in its maps and parallax. Lifting its geometry moves the hit of a grazing view
  /// by tens of times the height, and made a still view's reflection shimmer 3 to 18 times as much with every
  /// antialiasing.
  fn get_wave_height(settings: &RenderWaterSettings) -> f32 {
    match settings.mode {
      RenderWaterMode::SkyReflection => settings.wave_height,
      RenderWaterMode::Refractive | RenderWaterMode::FlatColor => 0.0,
    }
  }

  /// Returns the same water with its wave's motion measured from a frame drawn at `previous`.
  pub(crate) fn following(self, previous: LevelTime) -> Self {
    Self {
      previous_time: previous.get_phase(Self::PERIOD),
      ..self
    }
  }
}
