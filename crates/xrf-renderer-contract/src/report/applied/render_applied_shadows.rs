use serde::{Deserialize, Serialize};

/// Shadow of the sun in use.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderAppliedShadows {
  /// Width of each drawn cascade in metres, nearest first.
  pub cascades: Vec<f32>,
  /// Width and height of each cascade's map in texels, held to what the device allows.
  pub resolution: u32,
  /// Reach of the filter, in texels each way.
  pub filter: u32,
}
