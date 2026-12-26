use serde::{Deserialize, Serialize};
use xrf_renderer_core::GraphCompileOptions;
use xrf_setting_schema::SettingSchema;

/// Optimizations of the frame graph, all on by default.
///
/// Turning one or all of them off helps to find which one causes a difference in a capture.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderGraphSettings {
  /// Whether passes whose results nothing reads are dropped.
  pub is_culling: bool,
  /// Whether transients whose lifetimes do not overlap share one texture or buffer.
  pub is_pooling: bool,
  /// Whether consecutive raster passes into the same attachments become one render pass.
  pub is_merging: bool,
  /// Whether encode groups are recorded in parallel, each into its own encoder; when off, the whole frame uses one.
  pub is_grouping: bool,
}

impl Default for RenderGraphSettings {
  fn default() -> Self {
    Self {
      is_culling: true,
      is_pooling: true,
      is_merging: true,
      is_grouping: true,
    }
  }
}

impl RenderGraphSettings {
  /// Returns the matching compile options of the graph.
  pub fn to_options(self) -> GraphCompileOptions {
    GraphCompileOptions {
      is_culling: self.is_culling,
      is_pooling: self.is_pooling,
      is_merging: self.is_merging,
      is_grouping: self.is_grouping,
    }
  }
}
