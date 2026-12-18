use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};
use xrf_collections::HashMap;
use xrf_editor_core::session::SessionId;
use xrf_icon_renderer::IconRenderConfig;
use xrf_sprite::EquipmentSlotEdits;

/// Which open sheet to make anew, and how.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteEquipmentComposeRequest {
  /// The handle the draft is held under.
  pub session_id: SessionId,
  /// The open sheet whose items are shown.
  pub sheet_id: SessionId,
  /// Pixels a grid cell of the new sheet spans.
  pub density: NonZeroU32,
  /// How items not yet saved are drawn, by section, in place of their configs.
  pub unsaved: HashMap<String, IconRenderConfig>,
  /// Where items not yet saved lie, and which each shared slot shows.
  pub edits: EquipmentSlotEdits,
}
