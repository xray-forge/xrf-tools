/// Effect of the scene's walls on one sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SourceAcoustics {
  /// Share heard unobstructed, from 0 to 1.
  pub(crate) occlusion: f32,
  /// Share the walls in the way let through in each band, from 0 to 1.
  pub(crate) transmission: [f32; 3],
}

impl SourceAcoustics {
  /// Time constant of the ease toward a new simulation result, in seconds. It spans a few simulation runs, so a sound
  /// moving past an edge fades rather than steps.
  const EASE: f32 = 0.1;

  /// Eases exponentially toward `target` over `seconds`.
  pub(crate) fn approach(&mut self, target: Self, seconds: f32) {
    let share: f32 = 1.0 - (-seconds.max(0.0) / Self::EASE).exp();
    let ease = |from: f32, to: f32| from + (to - from) * share;

    self.occlusion = ease(self.occlusion, target.occlusion);
    self.transmission = std::array::from_fn(|band| ease(self.transmission[band], target.transmission[band]));
  }
}

impl Default for SourceAcoustics {
  /// Creates an unobstructed state.
  fn default() -> Self {
    Self {
      occlusion: 1.0,
      transmission: [1.0; 3],
    }
  }
}
