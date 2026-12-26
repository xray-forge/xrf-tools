use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};
use xrf_collections::HashMap;
use xrf_editor_core::session::SessionId;
use xrf_icon_renderer::IconRenderConfig;
use xrf_sprite::EquipmentSlotEdits;

/// Request to compose an open sheet anew from its items.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteEquipmentComposeRequest {
  /// Handle for the new draft.
  pub session_id: SessionId,
  /// Open sheet whose items are drawn.
  pub sheet_id: SessionId,
  /// Pixels per grid cell of the new sheet.
  pub density: NonZeroU32,
  /// Unsaved render settings by section, used instead of the configs.
  pub unsaved: HashMap<String, IconRenderConfig>,
  /// Unsaved item places, picks of shared slots and sheet size.
  pub edits: EquipmentSlotEdits,
}
