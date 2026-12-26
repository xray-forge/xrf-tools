use serde::Serialize;

use crate::encoding::TextureFormatSupport;

/// Support of a format in a named renderer.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureRendererSupport {
  pub renderer: String,
  pub support: TextureFormatSupport,
}
