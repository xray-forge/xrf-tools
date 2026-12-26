use xrf_math::glam::{Vec2, Vec4};

use crate::feature::weather::wet::wet_uniform::WetUniform;
use crate::scene::level::level_time::LevelTime;
use crate::scene::level::view_time::ViewTime;

/// Drift of the gusts across the puddles, and scroll of their calm waves.
///
/// Both are summed in `f64` at each frame's gust and rain, so a change of these changes the speed and never the
/// position. They also advance without rain.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct WetDrift {
  /// Drift of the gusts in metres along renderer `x` and `z`.
  gusts: [f64; 2],
  /// Scroll of the calm waves, in repeats of their map.
  waves: f64,
}

impl WetDrift {
  /// Scroll of the calm waves a second, the most that rain adds to it, and the factor on the rain's density, whose
  /// product is clamped to one.
  const WAVE_PACE: (f64, f64, f64) = (0.01, 0.008, 1.5);

  /// Advances by the view's time step, with the wind drift `gust` (`WetUniform::get_gust`) and rain of `density`.
  pub(crate) fn advance(&mut self, time: ViewTime, gust: Vec2, density: f32) {
    let step: f64 = time.get_advance();
    let (pace, rain_pace, rain_share): (f64, f64, f64) = Self::WAVE_PACE;

    self.gusts[0] += step * f64::from(gust.x);
    self.gusts[1] += step * f64::from(gust.y);
    self.waves += step * (pace + (f64::from(density) * rain_share).clamp(0.0, 1.0) * rain_pace);
  }

  /// Returns the drift for `WetUniform::drift`: the gusts within `WetUniform::GUST_REPEAT`, the waves within one.
  pub(crate) fn get(&self) -> Vec4 {
    Vec4::new(
      LevelTime::wrap(self.gusts[0], WetUniform::GUST_REPEAT),
      LevelTime::wrap(self.gusts[1], WetUniform::GUST_REPEAT),
      LevelTime::wrap(self.waves, 1.0),
      0.0,
    )
  }
}
