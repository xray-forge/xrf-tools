use serde::{Deserialize, Serialize};
use xrf_dialog::DialogProjectMode;
use xrf_editor_core::session::SessionId;
use xrf_vfs::XrayRoots;

/// Request to open a dialogs project.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct DialogsOpenRequest {
  pub session_id: SessionId,
  /// Trees to search, with the way each is read.
  pub roots: XrayRoots,
  /// Dialogs layout to read the project with.
  pub mode: DialogProjectMode,
  /// Path prefix of the dialog files, or `None` for all of them.
  pub dialogs_prefix: Option<String>,
  /// Path prefix of the string tables, or `None` for all of them.
  pub translations_prefix: Option<String>,
}
