use xrf_error::XrfResult;

/// Source of the distance at which creatures hear a sound. Any thread may call it.
pub trait SoundRangeSource: Send + Sync {
  /// Returns the distance in metres beyond which no creature hears the sound that the definition `name` is of.
  ///
  /// # Errors
  ///
  /// Returns an error when there is no such definition, or none of its recordings.
  fn read_definition_range(&self, name: &str) -> XrfResult<f32>;

  /// Returns the distance in metres beyond which no creature hears the recording at `path`, relative to `sounds\` and
  /// without extension.
  ///
  /// # Errors
  ///
  /// Returns an error when the recording cannot be found or read.
  fn read_path_range(&self, path: &str) -> XrfResult<f32>;
}
