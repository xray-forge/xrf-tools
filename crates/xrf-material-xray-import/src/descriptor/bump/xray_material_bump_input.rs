use serde::Serialize;
use xrf_vfs::XrayResolution;

/// One texture of a bump pair, with its resolution.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct XrayMaterialBumpInput {
  /// Engine path the renderer asks for.
  pub reference: String,
  pub resolution: XrayResolution,
}

impl XrayMaterialBumpInput {
  /// Returns whether the texture found is the one the declaration names.
  pub fn is_declared_file(&self) -> bool {
    matches!(self.resolution, XrayResolution::Resolved { .. })
  }
}
