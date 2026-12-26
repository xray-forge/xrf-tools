use serde::Serialize;

use crate::graph::graph_owner::GraphOwner;
use crate::graph::report::graph_pass_kind::GraphPassKind;

/// Surviving pass in a graph's report.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphPassReport {
  pub name: String,
  pub kind: GraphPassKind,
  pub group: String,
  /// View of a frame drawing several, or the frame itself.
  pub owner: GraphOwner,
  /// Index of its render pass, which neighbouring raster passes may share.
  pub render_pass: Option<usize>,
  /// Textures it reads and writes, attachments included, as indices into the report's `textures`.
  pub reads: Vec<usize>,
  pub writes: Vec<usize>,
  /// Tags added by the pass's builder.
  pub tags: Vec<&'static str>,
}
