use serde::Deserialize;
use xrf_collections::HashMap;
use xrf_editor_core::session::SessionId;
use xrf_icon_renderer::IconRenderConfig;
use xrf_sprite::EquipmentSlotEdits;

/// Request to redraw items of a draft and change its layout.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteEquipmentRedrawRequest {
  /// Handle for the new draft.
  pub session_id: SessionId,
  /// Draft to start from, which stays unchanged.
  pub draft_id: SessionId,
  /// Sections of the items to render again.
  pub sections: Vec<String>,
  /// Unsaved render settings by section, used instead of the configs.
  pub unsaved: HashMap<String, IconRenderConfig>,
  /// Unsaved item places, picks of shared slots and sheet size.
  ///
  /// A slot whose items or pick change is composed again; a slot with only a new place is moved.
  pub edits: EquipmentSlotEdits,
}
