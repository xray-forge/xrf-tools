use serde::Serialize;

use crate::descriptor::XrayDetailUsage;

/// Detail texture a descriptor names, and its use by the engine.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct XrayMaterialDetail {
  /// Engine path of the detail texture, without extension, as stored in the chunk.
  pub name: String,
  pub scale: f32,
  /// Use of the detail, or `None` when neither detail flag is set and the engine ignores the name
  /// (`TextureDescrManager.cpp`).
  pub usage: Option<XrayDetailUsage>,
}
