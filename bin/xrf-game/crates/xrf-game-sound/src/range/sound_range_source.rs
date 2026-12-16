use xrf_error::XrfResult;

/// Where it is read how far a sound carries to creatures, by the sound's reference: the game's file system in a game, a
/// fixed set in tests. Asked from any thread.
pub trait SoundRangeSource: Send + Sync {
  /// Metres past which no creature hears sound `reference`, relative to `sounds\`, no extension (`max_ai_distance`).
  ///
  /// # Errors
  ///
  /// Returns an error for a sound that cannot be found or read.
  fn read_range(&self, reference: &str) -> XrfResult<f32>;
}
