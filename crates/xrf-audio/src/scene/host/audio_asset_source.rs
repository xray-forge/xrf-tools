use xrf_error::XrfResult;

/// Source of a scene's sound bytes by reference, read on the audio loader thread.
pub trait AudioAssetSource: Send + Sync + 'static {
  /// Returns the scope of the sounds, equal for two sources reading the same files, so they share decoded sounds.
  fn get_sound_scope(&self) -> &str;

  /// Returns the version of the sound's file, which changes whenever the file changes, appears or disappears and makes
  /// the sound load again. The default `None` suits sources whose files do not change.
  fn get_sound_version(&self, reference: &str) -> Option<u64> {
    let _ = reference;

    None
  }

  /// Reads the sound's file. `reference` is a path under `sounds` without the extension, as X-Ray names a sound,
  /// or the full path of a file. `None` means the file is missing, and the sound is refused.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read.
  fn read_sound(&self, reference: &str) -> XrfResult<Option<Vec<u8>>>;
}
