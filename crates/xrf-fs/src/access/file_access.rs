use std::fs;
use std::fs::File;
use std::io::Error as IoError;
use std::path::Path;

use xrf_error::{XrfError, XrfResult};

use crate::host_path::format_path;

/// Opens the file at `path` for reading. `failure` starts the error and says which kind of file was not read, such as
/// "OGF file was not read"; the path and the system's reason follow it.
///
/// A directory opens on Unix and fails at its first read; Windows refuses to open one.
///
/// # Errors
///
/// Returns [`XrfError::Io`] with the kind the open failed with, so a missing file (`NotFound`) stays apart from one that
/// cannot be opened.
pub fn open_file<P: AsRef<Path> + ?Sized>(path: &P, failure: &str) -> XrfResult<File> {
  File::open(path).map_err(|error| name_failure(path.as_ref(), failure, &error))
}

/// Reads the whole file at `path`, with `failure` as [`open_file`] takes it.
///
/// # Errors
///
/// Returns [`XrfError::Io`] with the kind the open or the read failed with.
pub fn read_file<P: AsRef<Path> + ?Sized>(path: &P, failure: &str) -> XrfResult<Vec<u8>> {
  fs::read(path).map_err(|error| name_failure(path.as_ref(), failure, &error))
}

fn name_failure(path: &Path, failure: &str, error: &IoError) -> XrfError {
  XrfError::io(
    format!("{failure}: {}, error: {error}", format_path(path)),
    error.kind(),
  )
}
