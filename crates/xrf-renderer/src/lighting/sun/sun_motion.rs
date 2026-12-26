use xrf_math::glam::Vec3;

use crate::lighting::sun::sun_aim::SunAim;

/// Way the sun turns across the sky, followed from frame to frame.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SunMotion {
  /// Direction the turn is measured from, zero before the first frame.
  from: Vec3,
  /// Unit step across the light towards where it last turned, zero until it turns.
  heading: Vec3,
}

impl SunMotion {
  /// Radians of turn a heading is measured over, enough for the direction's rounding not to bend it.
  const MEASURED: f32 = 2e-5;
  /// Radians of turn between two measures past which the sun jumped, as by a seek or a change of weather.
  const JUMPED: f32 = 2e-3;

  /// Follows the sun's `direction`, once a frame.
  pub(crate) fn follow(&mut self, direction: Vec3) {
    let step: Vec3 = direction - self.from;
    let turned: f32 = step.length();

    if turned <= Self::MEASURED {
      return;
    }

    self.from = direction;
    self.heading = if turned > Self::JUMPED {
      Vec3::ZERO
    } else {
      step.reject_from(direction).normalize_or_zero()
    };
  }

  /// Returns an aim `lead` radians ahead of the sun at `direction`, or at the sun itself until it turns.
  ///
  /// A sun that stopped keeps its lead: a map led by no more than it holds through is still right for it.
  pub(crate) fn aim(&self, direction: Vec3, lead: f32) -> SunAim {
    if self.heading == Vec3::ZERO {
      return SunAim::at(direction);
    }

    SunAim {
      sun: direction,
      light: (direction + self.heading * lead).normalize_or_zero(),
    }
  }
}
