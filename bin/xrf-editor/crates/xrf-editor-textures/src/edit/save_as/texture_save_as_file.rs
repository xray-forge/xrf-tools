use serde::Serialize;

use crate::edit::TextureSaveAsRole;

/// File of a copy, and the original's file it is made from.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureSaveAsFile {
  pub role: TextureSaveAsRole,
  /// Logical path of the original's file; `None` for a descriptor the original lacks, which is created.
  pub from: Option<String>,
  /// Logical path of the copy's file.
  pub to: String,
  /// Whether a file with this name already exists. It is replaced only when the save is forced.
  pub is_replacing: bool,
}
