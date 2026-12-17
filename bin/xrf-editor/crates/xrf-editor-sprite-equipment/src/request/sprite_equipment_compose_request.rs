use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};
use xrf_editor_core::session::SessionId;

/// Which open sheet to make anew, and how.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteEquipmentComposeRequest {
  /// The handle the draft is held under.
  pub session_id: SessionId,
  /// The open sheet whose items are shown.
  pub sheet_id: SessionId,
  /// Pixels a grid cell of the new sheet spans.
  pub density: NonZeroU32,
}
