use crate::scene::level::level_time::LevelTime;

/// How wet the level has become, built up towards the rain's density as the extended engine's weather accumulates
/// `wetness_factor` and dried slowly after, beside the wet spell's peak the surfaces dry from in turn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct RainWetness {
  /// Its wetness, from nothing to one, the clock it was last moved on at, and the wet spell's peak.
  state: Option<(f32, LevelTime, f32)>,
}

impl RainWetness {
  /// What a real second of rain at full density adds in the game: the extended engine's `density / 10000` a frame, at
  /// sixty frames.
  pub(crate) const ENGINE_BUILD_UP: f32 = 0.006;
  /// The puddled rain's: twice the engine's, so surfaces wet in step with a rain's first minutes, the puddles still
  /// filling at their own pace.
  pub(crate) const ENHANCED_BUILD_UP: f32 = Self::ENGINE_BUILD_UP * 2.0;
  /// What a dry real second takes away in the game: the extended engine's `0.0001 × 0.3` a frame, at sixty frames.
  const DRYING: f32 = 0.0018;
  /// The share of the gap between the peak and the wetness a real second of rain closes, as the rain wets again what
  /// had dried, about a game minute.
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

  /// Its wetness, nothing before it was first moved on.
  pub(crate) fn get(&self) -> f32 {
    self.state.map_or(0.0, |(wetness, _, _)| wetness)
  }

  /// The wet spell's peak, nothing while the level is dry.
  pub(crate) fn get_peak(&self) -> f32 {
    self.state.map_or(0.0, |(_, _, peak)| peak)
  }

  /// The share of the peak the level still holds: one while it rains on, less as it dries, the surfaces holding water
  /// least drying first.
  pub(crate) fn get_left(&self) -> f32 {
    self.state.map_or(
      1.0,
      |(wetness, _, peak)| if peak > 0.0 { (wetness / peak).min(1.0) } else { 1.0 },
    )
  }
}
