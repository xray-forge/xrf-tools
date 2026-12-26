use xrf_error::XrfResult;

/// Source of the distance at which creatures hear a sound, by its reference. Any thread may call it.
pub trait SoundRangeSource: Send + Sync {
  /// Returns the distance in metres beyond which no creature hears sound `reference` (`max_ai_distance`), a path
  /// relative to `sounds\` without extension.
  ///
  /// # Errors
  ///
  /// Returns an error when the sound cannot be found or read.
  fn read_range(&self, reference: &str) -> XrfResult<f32>;
}
