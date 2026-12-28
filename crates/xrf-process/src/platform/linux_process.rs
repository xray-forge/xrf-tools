use std::io;
use std::path::PathBuf;

use crate::process_memory::ProcessMemory;

/// Processes as Linux describes them under `/proc`.
pub(crate) struct PlatformProcess;

impl PlatformProcess {
  /// Suffix of an executable link whose file was replaced or removed since the process started.
  const DELETED_SUFFIX: &'static str = " (deleted)";

  /// Returns an error, because memory has no reader here yet.
  pub(crate) fn read_memory(_id: u32) -> io::Result<Option<ProcessMemory>> {
    // todo: read the process's private memory (`/proc/<id>/status`'s `RssAnon` and `VmSwap`), so the readouts show it
    //  there too.
    Err(io::Error::new(
      io::ErrorKind::Unsupported,
      "a process's memory is read only on Windows and macOS so far",
    ))
  }

  /// Reads the executable's link, without the mark of a replaced file.
  pub(crate) fn find_executable(id: u32) -> io::Result<Option<PathBuf>> {
    match xrf_fs::read_link(format!("/proc/{id}/exe")) {
      Ok(executable) => Ok(Some(
        executable
          .to_str()
          .and_then(|link| link.strip_suffix(Self::DELETED_SUFFIX))
          .map(PathBuf::from)
          .unwrap_or(executable),
      )),
      Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
      Err(error) => Err(error),
    }
  }
}
