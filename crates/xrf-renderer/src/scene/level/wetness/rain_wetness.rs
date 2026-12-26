use crate::scene::level::level_time::LevelTime;

/// Wetness of the level, which builds up to the rain's density like the extended engine's `wetness_factor` and dries
/// slowly, with the peak of the current wet spell.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct RainWetness {
  /// Wetness in `[0, 1]`, the time of the last advance, and the wet spell's peak.
  state: Option<(f32, LevelTime, f32)>,
}

impl RainWetness {
  /// Wetness a real second of full rain adds: the extended engine's `density / 10000` a frame, at 60 frames a second.
  pub(crate) const ENGINE_BUILD_UP: f32 = 0.006;
  /// Build-up with puddles on: twice the engine's, so surfaces are wet within a rain's first minutes.
  pub(crate) const ENHANCED_BUILD_UP: f32 = Self::ENGINE_BUILD_UP * 2.0;
  /// Wetness a dry real second removes: the extended engine's `0.0001 × 0.3` a frame, at 60 frames a second.
  const DRYING: f32 = 0.0018;
  /// Rate a second at which rain closes the gap between the peak and the wetness.
  const REWETTING: f32 = 0.05;

  /// Advances to level time `time` under rain of `density` at `pace` times game pace, building up by `build_up` per
  /// second of full rain, and returns the wetness.
  pub(crate) fn advance(&mut self, time: LevelTime, density: f32, pace: f32, build_up: f32) -> f32 {
    let density: f32 = density.clamp(0.0, 1.0);
    let (wetness, peak): (f32, f32) = match self.state {
      None => (0.0, 0.0),
      Some((wetness, clock, peak)) => {
        let elapsed: f32 = time.get_since(clock) * pace.max(0.0);
        let wetness: f32 = if wetness < density {
          (wetness + density * build_up * elapsed).min(density)
        } else {
          (wetness - Self::DRYING * elapsed).max(density)
        };
        let peak: f32 = if density > 0.0 {
          wetness + (peak - wetness).max(0.0) * (-Self::REWETTING * elapsed).exp()
        } else {
          peak.max(wetness)
        };

        (wetness, if wetness > 0.0 { peak } else { 0.0 })
      }
    };

    self.state = Some((wetness, time, peak));

    wetness
  }

  /// Returns the wetness; zero before the first advance.
  pub(crate) fn get(&self) -> f32 {
    self.state.map_or(0.0, |(wetness, _, _)| wetness)
  }

  /// Returns the wet spell's peak; zero while the level is dry.
  pub(crate) fn get_peak(&self) -> f32 {
    self.state.map_or(0.0, |(_, _, peak)| peak)
  }

  /// Returns the share of the peak the level still holds: one while it rains on, falling as it dries.
  pub(crate) fn get_left(&self) -> f32 {
    self.state.map_or(
      1.0,
      |(wetness, _, peak)| if peak > 0.0 { (wetness / peak).min(1.0) } else { 1.0 },
    )
  }
}
