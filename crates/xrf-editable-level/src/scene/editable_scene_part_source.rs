use xrf_error::XrfResult;

/// Store of a scene's part files, such as the host directory or a mounted search.
pub trait EditableScenePartSource {
  /// Lists the file names in the scene's part directory, in any order; none where it does not exist.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory exists and cannot be listed.
  fn list_files(&self) -> XrfResult<Vec<String>>;

  /// Reads the file `name` of the part directory.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read.
  fn read_file(&self, name: &str) -> XrfResult<Vec<u8>>;
}
