use xrf_math::glam::Vec3;

use crate::lighting::sun::sun_aim::SunAim;
use crate::scene::level::level_time::LevelTime;

/// Way the sun turns across the sky, followed from frame to frame.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SunMotion {
  /// Direction the turn is measured from, zero before the first frame.
  from: Vec3,
  /// Unit step across the light towards where it last turned, zero until it turns.
  heading: Vec3,
  /// Level time at `from`.
  since: LevelTime,
  /// Radians it last turned a second.
  speed: f32,
}

impl SunMotion {
  /// Share of the turn a map holds through that it is drawn ahead of a turning sun: it is then right half way through
  /// its time and errs by no more at either end, so it holds nearly twice as long. Short of the whole, for rounding.
  pub(crate) const LEAD: f32 = 0.9;
  /// Radians of turn a heading is measured over, enough for the direction's rounding not to bend it.
  const MEASURED: f32 = 2e-5;
  /// Radians of turn between two measures past which the sun jumped, as by a seek or a change of weather.
  const JUMPED: f32 = 2e-3;

  /// Follows the sun's `direction` at level time `time`, once a frame.
  pub(crate) fn follow(&mut self, direction: Vec3, time: LevelTime) {
    let step: Vec3 = direction - self.from;
    let turned: f32 = step.length();

    if turned <= Self::MEASURED {
      return;
    }

    let seconds: f32 = time.get_since(self.since);

    self.from = direction;
    self.since = time;
    (self.heading, self.speed) = if turned > Self::JUMPED || seconds <= 0.0 {
      (Vec3::ZERO, 0.0)
    } else {
      (step.reject_from(direction).normalize_or_zero(), turned / seconds)
    };
  }

  /// Returns how many radians a map must hold through on either side of its light to last `seconds` of the sun's turn.
  pub(crate) fn get_held_turn(&self, seconds: f32) -> f32 {
    self.speed * seconds / (1.0 + Self::LEAD)
  }

  /// Returns an aim ahead of the sun at `direction` for a map that holds through `held_turn` radians, or at the sun
  /// itself until it turns.
  ///
  /// A sun that stopped keeps its lead: a map led by no more than it holds through is still right for it.
  pub(crate) fn aim(&self, direction: Vec3, held_turn: f32) -> SunAim {
    if self.heading == Vec3::ZERO {
      return SunAim::at(direction);
    }

    SunAim {
      sun: direction,
      light: (direction + self.heading * Self::LEAD * held_turn).normalize_or_zero(),
      held_turn,
    }
  }
}
