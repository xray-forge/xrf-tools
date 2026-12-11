use xrf_error::XrfResult;
use xrf_fs::UnpackedDirectory;

/// A part of a packed file that unpacks into files of its own, next to those of the other parts.
pub trait DirectoryImportExport: Sized {
  /// # Errors
  ///
  /// Returns an error when `directory` misses one of the files, or one does not read.
  fn import(directory: &UnpackedDirectory) -> XrfResult<Self>;

  /// # Errors
  ///
  /// Returns an error when a value has no form in the files.
  fn export(&self, directory: &mut UnpackedDirectory) -> XrfResult;
}
