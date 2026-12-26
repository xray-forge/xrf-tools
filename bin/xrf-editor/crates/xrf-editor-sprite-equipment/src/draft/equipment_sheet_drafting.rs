use serde::Serialize;
use xrf_editor_core::session::SessionId;
use xrf_job::JobOutcome;

use crate::draft::EquipmentSheetDraftMetadata;

/// Result of composing a sheet.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentSheetDrafting {
  /// Handle of the draft, or `None` for a cancelled run, which leaves earlier drafts open.
  pub session_id: Option<SessionId>,
  pub outcome: JobOutcome,
  /// Composed draft, or `None` for a cancelled run.
  pub draft: Option<EquipmentSheetDraftMetadata>,
}
