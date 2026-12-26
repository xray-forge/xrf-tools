use serde::Serialize;
use xrf_vfs::XrayResolution;

/// Motion reference of a visual with its resolution.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisualMotionDependency {
  pub reference: String,
  pub resolution: XrayResolution,
}
