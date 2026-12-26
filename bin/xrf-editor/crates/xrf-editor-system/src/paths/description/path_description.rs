use std::io;
use std::path::Path;

use serde::Serialize;

use crate::paths::description::PathKind;

/// Kind of a path on disk, for a form field to show before a command runs.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PathDescription {
  pub kind: PathKind,
  /// Number of entries directly inside a directory; absent for other kinds and for a directory that cannot be listed.
  pub entry_count: Option<u64>,
}

impl PathDescription {
  /// Reads the description of `target`. A missing path is a valid answer.
  ///
  /// # Errors
  ///
  /// Returns an error when the path exists but its metadata cannot be read.
  pub(crate) fn read(target: &Path) -> io::Result<Self> {
    let metadata: xrf_fs::Metadata = match xrf_fs::metadata(target) {
      Ok(metadata) => metadata,
      Err(error) if error.kind() == io::ErrorKind::NotFound => {
        return Ok(Self {
          kind: PathKind::Missing,
          entry_count: None,
        });
      }
      Err(error) => return Err(error),
    };

    if !metadata.is_dir() {
      return Ok(Self {
        kind: PathKind::File,
        entry_count: None,
      });
    }

    Ok(Self {
      kind: PathKind::Directory,
      entry_count: Self::count_entries(target),
    })
  }

  /// Counts the entries of a directory, or returns `None` when it cannot be listed.
  fn count_entries(directory: &Path) -> Option<u64> {
    Some(xrf_fs::read_dir(directory).ok()?.flatten().count() as u64)
  }
}
