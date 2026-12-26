use std::fs::File;
use std::io::Result as IoResult;
use std::path::Path;

use crate::host_path::format_path;

/// Makes many files durable with one wait: each file is handed to its drive as it is written, then each drive empties
/// its cache once.
///
/// Only macOS separates the two steps, and there the second costs milliseconds however little it writes. Elsewhere
/// handing a file over syncs it fully and the flush does nothing.
pub(crate) struct DriveFlush;

impl DriveFlush {
  /// Hands the content of `file` to its drive.
  #[cfg(target_os = "macos")]
  pub(crate) fn hand_over(file: &File) -> IoResult<()> {
    Ok(rustix::io::retry_on_intr(|| rustix::fs::fsync(file))?)
  }

  #[cfg(not(target_os = "macos"))]
  pub(crate) fn hand_over(file: &File) -> IoResult<()> {
    file.sync_all()
  }

  /// Makes everything handed over durable on each drive that holds one of `paths`.
  #[cfg(target_os = "macos")]
  pub(crate) fn flush<'a>(paths: impl IntoIterator<Item = &'a Path>) -> IoResult<()> {
    use std::os::macos::fs::MetadataExt;

    use xrf_collections::HashSet;

    let mut drives: HashSet<u64> = HashSet::new();

    for path in paths {
      let file: File = File::open(path)?;

      if drives.insert(file.metadata()?.st_dev()) {
        file.sync_all()?;
      }
    }

    Ok(())
  }

  #[cfg(not(target_os = "macos"))]
  pub(crate) fn flush<'a>(_paths: impl IntoIterator<Item = &'a Path>) -> IoResult<()> {
    Ok(())
  }

  /// Makes renames inside `directories` durable, best effort: a failure is only logged.
  ///
  /// Does nothing on Windows, which has no directory handle to sync and already orders its renames.
  pub(crate) fn sync_directories(directories: &[&Path]) {
    if cfg!(windows) {
      return;
    }

    let result: IoResult<()> = directories
      .iter()
      .try_for_each(|directory| Self::hand_over(&File::open(directory)?))
      .and_then(|()| Self::flush(directories.iter().copied()));

    if let Err(error) = result {
      log::debug!(
        "Could not sync the {} directories files were replaced in, '{}' among them: {error}",
        directories.len(),
        directories
          .first()
          .map(|first| format_path(first).to_string())
          .unwrap_or_default()
      );
    }
  }
}
