use std::path::Path;

use serde::{Deserialize, Serialize};
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::FileStamp;
use xrf_fs::format_path;

/// File to write, with the stamp the editor read.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureSaveTarget {
  /// Absolute path of the file to replace or create.
  pub path: String,
  /// Stamp the editor read, or `None` for a new file.
  pub expected: Option<FileStamp>,
}

impl TextureSaveTarget {
  /// Stamps the file at `path` as it is now.
  ///
  /// # Errors
  ///
  /// Returns an error when the path is not Unicode, or the file exists and its metadata cannot be read.
  pub(crate) fn of_path(path: &Path) -> TauriResult<Self> {
    Ok(Self {
      path: path
        .to_str()
        .ok_or_else(|| format!("'{}' has no Unicode path to save to", format_path(path)))?
        .to_owned(),
      expected: FileStamp::read(path)?,
    })
  }
}
