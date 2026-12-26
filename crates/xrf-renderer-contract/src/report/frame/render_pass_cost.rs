use serde::{Deserialize, Serialize};

/// GPU cost of one pass in a viewport's frames.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderPassCost {
  /// Name of the pass in the frame.
  pub name: String,
  /// Mean GPU time a frame in milliseconds over the report's span; a frame without the pass counts as zero.
  pub gpu_time: f32,
}
