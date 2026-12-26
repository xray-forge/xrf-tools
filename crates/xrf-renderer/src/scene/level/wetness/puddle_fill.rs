use crate::scene::level::level_time::LevelTime;

/// Puddle fill, storminess of the rain and soak of the ground, each in `[0, 1]` and zero before any rain.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct PuddleFill {
  /// Fill, storm, soak and the time of the last advance.
  state: Option<(f32, f32, f32, LevelTime)>,
}

impl PuddleFill {
  /// Fill gained in a game second of rain, before the factor `density × (0.5 + density)`.
  const FILLING: f32 = 0.012;
  /// Fill lost in a dry game second.
  const DRAINING: f32 = 0.0006;
  /// Time constant in game seconds of the storm rising with the rain, and its greatest fall in a game second.
  const STORM_LAG: f32 = 60.0;
  const STORM_EASING: f32 = Self::DRAINING;
  /// Soak gained in a game second of rain at density one, and lost in a dry one. A moderate rain soaks through in about
  /// an hour and a half of game time, and drying takes twice that.
  const SOAKING: f32 = 0.0004;
  const SOAK_DRYING: f32 = 0.0001;

  /// Advances to level time `time` under rain of `density` at `pace` times game pace; returns fill, storm and soak.
  pub(crate) fn advance(&mut self, time: LevelTime, density: f32, pace: f32) -> (f32, f32, f32) {
    let density: f32 = density.clamp(0.0, 1.0);
    let storminess: f32 = Self::get_storminess(density);
    let (fill, storm, soak): (f32, f32, f32) = match self.state {
      None => (0.0, 0.0, 0.0),
      Some((fill, storm, soak, clock)) => {
        let elapsed: f32 = time.get_since(clock) * pace.max(0.0);
        let change: f32 = if density > 0.0 {
          density * (0.5 + density) * Self::FILLING
        } else {
          -Self::DRAINING
        };
        let followed: f32 = 1.0 - (-elapsed / Self::STORM_LAG).exp();
        let soaking: f32 = if density > 0.0 {
          density * Self::SOAKING
        } else {
          -Self::SOAK_DRYING
        };

        (
          (fill + change * elapsed).clamp(0.0, 1.0),
          if storminess > storm {
            storm + (storminess - storm) * followed
          } else {
            (storm - Self::STORM_EASING * elapsed).max(storminess)
          },
          (soak + soaking * elapsed).clamp(0.0, 1.0),
        )
      }
    };

    self.state = Some((fill, storm, soak, time));

    (fill, storm, soak)
  }

  /// Returns the fill, storm and soak of the last advance; zeros before the first.
  pub(crate) fn get(&self) -> (f32, f32, f32) {
    self
      .state
      .map_or((0.0, 0.0, 0.0), |(fill, storm, soak, _)| (fill, storm, soak))
  }

  /// Returns the storminess of a rain density: zero up to 0.5, rising smoothly to one at 1.
  fn get_storminess(density: f32) -> f32 {
    let past: f32 = ((density - 0.5) / 0.5).clamp(0.0, 1.0);

    past * past * (3.0 - 2.0 * past)
  }
}
