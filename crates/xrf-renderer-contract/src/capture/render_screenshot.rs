use serde::{Deserialize, Serialize};

/// Options of a viewport screenshot, which leaves out overlays and the selection's outline.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderScreenshot {
  /// Whether the helpers of level objects are drawn over the picture, as the window draws them.
  pub is_helped: bool,
}
