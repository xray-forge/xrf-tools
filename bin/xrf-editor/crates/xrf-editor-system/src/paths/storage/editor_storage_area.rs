use serde::Serialize;

use crate::paths::storage::editor_storage_kind::EditorStorageKind;

/// Size and last use of the application's files of one kind.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EditorStorageArea {
  pub kind: EditorStorageKind,
  pub bytes: u64,
  pub files: u64,
  /// Newest modification time of the files, in milliseconds since the Unix epoch, or null without files. Reading a
  /// cache also updates it.
  pub last_used: Option<u64>,
}
