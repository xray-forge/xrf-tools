use serde::{Deserialize, Serialize};

/// Load state of a texture that a viewport's scene samples.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RenderTextureState {
  Loading,
  /// Not read until something needs it, such as a terrain's heights while parallax is off.
  NotResident,
  #[serde(rename_all = "camelCase")]
  Loaded {
    width: u32,
    height: u32,
    levels: u32,
    /// Pixel layout of the file, as the textures explorer names it.
    layout: String,
    /// Whether it was expanded to 8 bits a channel instead of uploaded as stored.
    is_expanded: bool,
  },
  /// The reference resolved to no file.
  Missing,
  /// The file could not be read or uploaded.
  Failed {
    reason: String,
  },
}
