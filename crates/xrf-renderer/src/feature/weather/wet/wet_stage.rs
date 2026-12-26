/// Stages of the wet surfaces, in drawing order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum WetStage {
  /// Writes the patches where the surfaces are wet.
  Patch,
  /// Writes the wet look back into the G-buffer.
  Apply,
}
