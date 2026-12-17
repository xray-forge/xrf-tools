use xrf_editor_core::session::Sessions;

use crate::draft::EquipmentSheetDraft;

/// The drafts held, each by the tool that made it.
pub type EquipmentSheetDrafts = Sessions<EquipmentSheetDraft>;
