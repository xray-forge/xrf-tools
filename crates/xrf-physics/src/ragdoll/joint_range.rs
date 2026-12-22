/// How far a joint turns about one axis, in radians from where it was built: `min` at most zero, `max` at least zero.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct JointRange {
  pub min: f32,
  pub max: f32,
}

impl JointRange {
  /// Range in radians under which an axis is locked.
  const LEAST: f32 = 0.01;

  /// Most a joint turns either way, just short of half a turn, where an angle's sign would flip.
  const MOST: f32 = 3.1;

  /// Whether the axis turns at all.
  pub(crate) fn is_free(&self) -> bool {
    self.max - self.min > Self::LEAST
  }

  /// The range the engine takes: where it was built is within it, and neither end reaches half a turn.
  pub(crate) fn clamped(self) -> Self {
    Self {
      min: self.min.clamp(-Self::MOST, 0.0),
      max: self.max.clamp(0.0, Self::MOST),
    }
  }
}
