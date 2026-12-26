use serde::{Deserialize, Serialize};
use xrf_editor_core::session::SessionId;
use xrf_vfs::XrayRoots;

use crate::describe::TextureSource;

/// Request to open a document of a texture, addressed as in a describe.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TexturesOpenDocumentRequest {
  pub session_id: SessionId,
  pub source: TextureSource,
  pub roots: XrayRoots,
}
