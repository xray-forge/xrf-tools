use std::path::Path;

use serde::{Deserialize, Serialize};
use xrf_fs::format_path;
use xrf_vfs::XrayFileStamp;

use crate::tauri_result::TauriResult;

/// Size and modification time of a file as it was read, so a save or reload can detect a later change. It is the VFS's
/// `XrayFileStamp` in the form the frontend carries.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileStamp {
  pub size: u64,
  /// Modification time in milliseconds since the Unix epoch, or zero when the platform reports none, as on some network
  /// mounts; only the size is compared then.
  pub modified_ms: u64,
}

impl FileStamp {
  /// Reads the current stamp of a path, or `None` when nothing is there.
  ///
  /// # Errors
  ///
  /// Returns an error when the path exists but cannot be read, so a save never treats it as absent.
  pub fn read(path: &Path) -> TauriResult<Option<Self>> {
    XrayFileStamp::read(path)
      .map(|stamp| stamp.map(Self::from))
      .map_err(|error| format!("Cannot read '{}': {error}", format_path(path)))
  }

  /// Checks that the file at `path` still carries `expected`, or is still absent when that is `None`.
  ///
  /// # Errors
  ///
  /// Returns an error telling to reload when the file changed, or an error when it cannot be read.
  pub fn check_unchanged(path: &Path, expected: Option<Self>) -> TauriResult<()> {
    if Self::read(path)? == expected {
      return Ok(());
    }

    Err(format!("'{}' changed on disk, reload before saving", format_path(path)))
  }

  /// Converts the stamp to the form the VFS compares inside a commit.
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
