/// Kind of a declared camera jump, ordered by how much history it drops, so the strongest of several is their `max`.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum CameraJump {
  /// Short jump: no motion is smoothed or streaked across it, and earlier frames stay usable.
  Snap,
  /// Jump to another place or view: every history starts over.
  Cut,
}
