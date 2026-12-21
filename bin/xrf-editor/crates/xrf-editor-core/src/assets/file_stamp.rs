use std::path::Path;

use serde::{Deserialize, Serialize};
use xrf_fs::format_path;
use xrf_vfs::XrayFileStamp;

use crate::tauri_result::TauriResult;

/// What was read at a path, so a later write cannot overwrite a change it never saw and a reload can tell the file
/// moved: the VFS's [`XrayFileStamp`] as the frontend carries it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileStamp {
  pub size: u64,
  /// Milliseconds since the Unix epoch, as the platform reports the file's modification time; zero where it reports
  /// none, which leaves the size as the whole guard. The case is a network mount, and a file that changed size is the
  /// change worth catching either way.
  pub modified_ms: u64,
}

impl FileStamp {
  /// The stamp a path currently carries, or `None` when nothing is there.
  ///
  /// # Errors
  ///
  /// Returns an error when the path exists and cannot be read, which is not the same as it being absent: a file behind
  /// a permission wall is a write that must refuse rather than one that may create.
  pub fn read(path: &Path) -> TauriResult<Option<Self>> {
    XrayFileStamp::read(path)
      .map(|stamp| stamp.map(Self::from))
      .map_err(|error| format!("Cannot read '{}': {error}", format_path(path)))
  }

  /// Refuse a path whose file is no longer the one `expected` describes.
  ///
  /// # Errors
  ///
  /// Returns an error naming the file and naming reloading, because reloading is the only correct move.
  pub fn check_unchanged(path: &Path, expected: Option<Self>) -> TauriResult<()> {
    if Self::read(path)? == expected {
      return Ok(());
    }

    Err(format!("'{}' changed on disk, reload before saving", format_path(path)))
  }

  /// The stamp as the VFS compares one inside a commit.
  pub fn to_vfs(self) -> XrayFileStamp {
    XrayFileStamp::from_parts(self.size, self.modified_ms)
  }
}

impl From<XrayFileStamp> for FileStamp {
  fn from(stamp: XrayFileStamp) -> Self {
    Self {
      size: stamp.get_size(),
      modified_ms: stamp.get_modified_ms(),
    }
  }
}
