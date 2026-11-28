/// What reads and writes the system's clipboard as text, SDL's in the game and a double in tests. It is called on the
/// main thread only, as SDL requires.
pub trait PlatformClipboardAccess {
  /// The clipboard's text, empty where it holds none.
  ///
  /// # Errors
  ///
  /// Returns why the clipboard cannot be read.
  fn read(&self) -> Result<String, String>;

  /// Puts `text` on the clipboard; it holds no NUL, which SDL's text cannot carry.
  ///
  /// # Errors
  ///
  /// Returns why the clipboard cannot be written.
  fn write(&self, text: &str) -> Result<(), String>;
}
