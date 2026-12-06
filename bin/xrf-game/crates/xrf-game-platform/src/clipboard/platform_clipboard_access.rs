/// Clipboard text backend: SDL in the game, a double in tests. Called only on the main thread, as SDL requires.
pub trait PlatformClipboardAccess {
  /// Reads the clipboard text; empty when it holds none.
  ///
  /// # Errors
  ///
  /// Returns why the clipboard cannot be read.
  fn read(&self) -> Result<String, String>;

  /// Writes `text`, which holds no NUL, to the clipboard.
  ///
  /// # Errors
  ///
  /// Returns why the clipboard cannot be written.
  fn write(&self, text: &str) -> Result<(), String>;
}
