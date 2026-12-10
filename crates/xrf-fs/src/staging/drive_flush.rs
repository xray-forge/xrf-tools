use std::fs::File;
use std::io::Result as IoResult;
use std::path::Path;

use crate::host_path::format_path;

/// How many files reach the disk for good without each waiting for it: every one is handed to its drive as it is
/// written, then each drive empties its cache once for all of them.
///
/// Only macOS tells the two apart here, and there the second step costs milliseconds however little it has to write.
/// Elsewhere handing a file over is a whole sync of it, which leaves nothing for the second step to do.
pub(crate) struct DriveFlush;

impl DriveFlush {
  /// Hands what `file` holds to its drive.
  #[cfg(target_os = "macos")]
  pub(crate) fn hand_over(file: &File) -> IoResult<()> {
    Ok(rustix::io::retry_on_intr(|| rustix::fs::fsync(file))?)
  }

  #[cfg(not(target_os = "macos"))]
  pub(crate) fn hand_over(file: &File) -> IoResult<()> {
    file.sync_all()
  }

  /// Makes everything handed over durable on each drive holding one of `paths`.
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

  /// Makes the entries renamed within `directories` durable, as far as the platform lets it.
  ///
  /// Windows has no directory handle to sync and its renames are already ordered, so there is nothing to do there.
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
