use serde::{Deserialize, Serialize};

/// Render thread cost of a frame graph encode group, as means in milliseconds over the report's span.
///
/// The groups are recorded and encoded in parallel, so the longest one sets the frame's encoding time.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderGroupCost {
  pub name: String,
  /// Time to record its passes.
  pub record: f32,
  /// Time wgpu takes to encode them, in the encoder's `finish`.
  pub finish: f32,
}
