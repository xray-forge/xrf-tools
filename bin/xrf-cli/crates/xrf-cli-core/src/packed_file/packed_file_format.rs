use std::path::Path;

use serde::Serialize;
use xrf_error::XrfResult;
use xrf_output::OutputOptions;

use crate::command::CommandExample;

/// Packed game file that the tools unpack into a directory of text files and pack back, such as a particle library or a
/// spawn file.
///
/// The `pack`, `unpack`, `repack`, `re-unpack` and `verify` commands are written over it, and each domain implements it
/// on a unit type.
pub trait PackedFileFormat: Send + Sync + 'static {
  /// Name of the format in messages and help, such as `particles file`.
  const NOUN: &'static str;

  /// File name of the packed file, such as `particles.xr`.
  const FILE_NAME: &'static str;

  /// Id of the `verify` check, and of the rule an unreadable file breaks.
  const READ_CHECK: &'static str;

  /// Examples of `pack`; none by default.
  const PACK_EXAMPLES: &'static [CommandExample] = &[];

  /// Examples of `unpack`; none by default.
  const UNPACK_EXAMPLES: &'static [CommandExample] = &[];

  /// Parsed file, held between reading and writing.
  type File;

  /// Extra data of an export, which `unpack` and `re-unpack` print and report; `()` for most formats.
  type Unpacked: Serialize;

  /// Reads the packed file at `path`.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read or is not of this format.
  fn read(path: &Path) -> XrfResult<Self::File>;

  /// Reads the unpacked directory at `path`.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory cannot be read or is not an unpacked file of this format.
  fn import(path: &Path) -> XrfResult<Self::File>;

  /// Writes `file` packed to `path`; it is staged beside `path`, so a failure keeps the existing file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be encoded or written.
  fn write(file: &Self::File, path: &Path) -> XrfResult;

  /// Writes `file` unpacked into the directory `path` and returns the export's extra data.
  ///
  /// # Errors
  ///
  /// Returns an error when a file of the directory cannot be written.
  fn export(file: &Self::File, path: &Path) -> XrfResult<Self::Unpacked>;

  /// Prints the export's extra data; prints nothing by default.
  fn print_unpacked(unpacked: &Self::Unpacked, output: &OutputOptions) {
    let _ = (unpacked, output);
  }
}
