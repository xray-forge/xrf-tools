use serde::{Deserialize, Serialize};

/// Movement action of a key or button, independent of its binding.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum MovementAction {
  Forward,
  Back,
  Left,
  Right,
  Up,
  Down,
  /// Call of Pripyat's `accel`: walks instead of running on foot, and speeds up flight.
  Accel,
  /// Call of Pripyat's `sprint_toggle`: each press toggles sprinting, as with `g_sprint_toggle on`.
  Sprint,
  /// Call of Pripyat's `llookout`: leans left while held.
  LeanLeft,
  /// Call of Pripyat's `rlookout`: leans right while held.
  LeanRight,
}

impl MovementAction {
  pub const ALL: [Self; 10] = [
    Self::Forward,
    Self::Back,
    Self::Left,
    Self::Right,
    Self::Up,
    Self::Down,
    Self::Accel,
    Self::Sprint,
    Self::LeanLeft,
    Self::LeanRight,
  ];

  /// Returns the action's index in [`Self::ALL`].
  pub(crate) fn get_index(self) -> usize {
    self as usize
  }
}
