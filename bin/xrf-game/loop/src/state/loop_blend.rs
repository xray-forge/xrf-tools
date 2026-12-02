/// Published value presentation interpolates between ticks.
pub trait LoopBlend {
  /// Returns the value at `alpha` from this one (`0`) to `next` (`1`).
  #[must_use]
  fn blend(&self, next: &Self, alpha: f32) -> Self;
}
