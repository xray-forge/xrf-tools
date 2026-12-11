use std::path::Path;

use serde::Serialize;
use xrf_error::XrfResult;
use xrf_output::OutputOptions;

/// A file the game reads packed into one binary, which the tools unpack into a directory of text files and pack back: a
/// particle library or a spawn file. The `pack`, `unpack`, `repack`, `re-unpack` and `verify` commands are written once
/// over it, and each domain implements it on a unit type of its own.
pub trait PackedFileFormat: Send + Sync + 'static {
  /// What one is called in messages and help, such as `particles file`.
  const NOUN: &'static str;

  /// How the packed file is named, such as `particles.xr`.
  const FILE_NAME: &'static str;

  /// The check `verify` reports reading one under, and the rule a file that would not read breaks.
  const READ_CHECK: &'static str;

  /// The file read, held between reading and writing it.
  type File;

  /// What an export says beyond the directory it wrote, which `unpack` and `re-unpack` print and deposit beside the
  /// conversion: nothing for most formats.
  type Unpacked: Serialize;

  /// The packed file at `path`.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read or is not one.
  fn read(path: &Path) -> XrfResult<Self::File>;

  /// The unpacked directory at `path`.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory cannot be read or does not hold one.
  fn import(path: &Path) -> XrfResult<Self::File>;

  /// Writes `file` packed to `path`, staged beside it so a failure leaves whatever was there.
  ///
  /// # Errors
  ///
  /// Returns an error when it cannot be encoded or written.
  fn write(file: &Self::File, path: &Path) -> XrfResult;

  /// Writes `file` unpacked into the directory `path`, answering what the export says beyond the directory.
  ///
  /// # Errors
  ///
  /// Returns an error when a file of the directory cannot be written.
  fn export(file: &Self::File, path: &Path) -> XrfResult<Self::Unpacked>;

  /// Prints what the export wrote, in the command's output: nothing unless the format says more than its directory.
  fn print_unpacked(unpacked: &Self::Unpacked, output: &OutputOptions) {
    let _ = (unpacked, output);
  }
}
