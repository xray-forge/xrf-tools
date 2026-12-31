/// Work the engine puts into the contacts of falling bodies each step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FallSolver {
  /// Smaller steps that each step is split into.
  pub(crate) collision_steps: u32,
  pub(crate) velocity_steps: u32,
  pub(crate) position_steps: u32,
  /// Metres that bodies may stay sunk into what they touch.
  pub(crate) penetration_slop: f32,
  /// Metres within which bodies that do not touch yet already slow each other.
  pub(crate) contact_distance: f32,
}

impl FallSolver {
  /// Engine's own settings, for bodies as thick as limbs.
  pub(crate) const THICK: Self = Self {
    collision_steps: 1,
    velocity_steps: 10,
    position_steps: 2,
    penetration_slop: 0.02,
    contact_distance: 0.02,
  };

  /// Settings for thin bodies. A gun is under four centimetres thick, so by [`Self::THICK`] one lies half inside
  /// another, and a pile of them presses some through the floor.
  pub(crate) const THIN: Self = Self {
    collision_steps: 2,
    velocity_steps: 20,
    position_steps: 4,
    penetration_slop: 0.005,
    contact_distance: 0.01,
  };
}
