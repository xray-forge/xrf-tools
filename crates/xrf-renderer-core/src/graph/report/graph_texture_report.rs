use serde::Serialize;

use crate::graph::graph_owner::GraphOwner;

/// Declared texture in a graph's report, imported or transient.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphTextureReport {
  pub label: String,
  /// Graph owner at the time of the declaration.
  pub owner: GraphOwner,
  /// Tags added by `FrameGraph::tag_texture`.
  pub tags: Vec<&'static str>,
}
