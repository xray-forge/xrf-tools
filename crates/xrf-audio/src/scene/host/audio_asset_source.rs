use xrf_error::XrfResult;

/// Source of a scene's sound bytes by reference, read on the audio loader thread.
pub trait AudioAssetSource: Send + Sync + 'static {
  /// What names the sounds it reads, so two sources reading the same files share what was decoded of them.
  fn get_sound_scope(&self) -> &str;

  /// Returns the current version of the sound's file, which changes whenever the file changes, appears or disappears. A
  /// new version makes the sound read again. The default `None` suits sources whose files do not change.
  fn get_sound_version(&self, reference: &str) -> Option<u64> {
    let _ = reference;

    None
  }

  /// The sound's file, `sounds\` relative and without its extension; none where it is missing, which refuses it.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read.
  fn read_sound(&self, reference: &str) -> XrfResult<Option<Vec<u8>>>;
}
