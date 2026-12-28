use xrf_error::XrfResult;

/// Source of a compiled level's files, loose or archived.
pub trait LevelFileSource {
  /// Reads the level's file `name`, such as `level.geom`, or returns `None` when the level has none.
  ///
  /// # Errors
  ///
  /// Returns an error when the file exists and cannot be read.
  fn read(&self, name: &str) -> XrfResult<Option<Vec<u8>>>;

  /// Returns the level's file `name` as findings show it.
  fn describe(&self, name: &str) -> String;
}
