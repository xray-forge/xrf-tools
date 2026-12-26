/// Published value that presentation interpolates between ticks.
pub trait LoopBlend {
  /// Returns the value at `alpha`, from this one at `0` to `next` at `1`.
  #[must_use]
  fn blend(&self, next: &Self, alpha: f32) -> Self;
}
