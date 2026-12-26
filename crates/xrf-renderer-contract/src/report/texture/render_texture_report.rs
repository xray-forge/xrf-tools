use serde::{Deserialize, Serialize};

use crate::report::texture::render_texture_group::RenderTextureGroup;
use crate::report::texture::render_texture_state::RenderTextureState;

/// State of a texture that a viewport's scene samples.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderTextureReport {
  pub reference: String,
  pub state: RenderTextureState,
  /// Part of the scene that samples the texture.
  pub group: RenderTextureGroup,
}
