use xrf_error::XrfResult;
use xrf_fs::UnpackedDirectory;

/// Part of a packed file that unpacks into its own files, next to those of the other parts.
pub trait DirectoryImportExport: Sized {
  /// Reads the part from its files in `directory`.
  ///
  /// # Errors
  ///
  /// Returns an error when `directory` lacks one of the files, or one does not read.
  fn import(directory: &UnpackedDirectory) -> XrfResult<Self>;

  /// Adds the part's files to `directory`.
  ///
  /// # Errors
  ///
  /// Returns an error when a value has no form in the files.
  fn export(&self, directory: &mut UnpackedDirectory) -> XrfResult;
}
