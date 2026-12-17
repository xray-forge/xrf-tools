use serde::Serialize;
use xrf_editor_core::session::SessionId;
use xrf_job::JobOutcome;

use crate::draft::EquipmentSheetDraftMetadata;

/// How making a sheet ended.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentSheetDrafting {
  /// The handle the draft is held under; none where the run was stopped, which lets go of no draft held before it.
  pub session_id: Option<SessionId>,
  pub outcome: JobOutcome,
  /// The sheet made; none where the run was stopped.
  pub draft: Option<EquipmentSheetDraftMetadata>,
}
