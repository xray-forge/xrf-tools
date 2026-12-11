use xrf_error::XrfResult;
use xrf_fs::UnpackedDirectory;

/// A packed file as the directory of files rawdata holds it as.
pub(crate) trait DirectoryForm: Sync {
  /// Whether `name` is one of the files the directory can hold.
  fn holds(&self, name: &str) -> bool;

  /// Unpacks a file's `bytes` into `directory`.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not of the form's format, or hold what its files cannot say.
  fn unpack(&self, bytes: Vec<u8>, directory: &mut UnpackedDirectory) -> XrfResult;

  /// Packs the files of `directory` into the file's bytes.
  ///
  /// # Errors
  ///
  /// Returns an error naming what does not read or is missing, or what the packed file cannot hold.
  fn pack(&self, directory: &UnpackedDirectory) -> XrfResult<Vec<u8>>;
}
