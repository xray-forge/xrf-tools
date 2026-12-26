/// Swing of the grass (`CDetailManager::swing_desc`): the amplitudes of the two waves, the seconds of a turn of each
/// wind, and the speed of the waves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GrassSwing {
  pub amp1: f32,
  pub amp2: f32,
  pub rot1: f32,
  pub rot2: f32,
  pub speed: f32,
}

impl GrassSwing {
  /// Normal swing from `[details]` in `system.ltx`.
  pub(crate) const NORMAL: Self = Self {
    amp1: 0.1,
    amp2: 0.05,
    rot1: 30.0,
    rot2: 1.0,
    speed: 2.0,
  };

  /// Fast swing from the same section.
  pub(crate) const FAST: Self = Self {
    amp1: 0.35,
    amp2: 0.2,
    rot1: 5.0,
    rot2: 0.5,
    speed: 0.5,
  };

  /// `swing_current.lerp`: returns the swing between this one and `other`, by the share `by`.
  pub(crate) fn mix(&self, other: &Self, by: f32) -> Self {
    let lerp = |from: f32, to: f32| from + (to - from) * by;

    Self {
      amp1: lerp(self.amp1, other.amp1),
      amp2: lerp(self.amp2, other.amp2),
      rot1: lerp(self.rot1, other.rot1),
      rot2: lerp(self.rot2, other.rot2),
      speed: lerp(self.speed, other.speed),
    }
  }
}
