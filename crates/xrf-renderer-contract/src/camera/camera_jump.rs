/// How a camera left the place it stood on its last frame, as whoever moved it declared it: a jump, never a move.
///
/// Ordered by how much it drops, so the strongest of several is their `max`.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum CameraJump {
  /// A short jump: nothing smooths or streaks across it, and what was drawn before stays good to build on.
  Snap,
  /// A jump elsewhere, or to another view: nothing drawn before leads anywhere true, so every history starts over.
  Cut,
}
