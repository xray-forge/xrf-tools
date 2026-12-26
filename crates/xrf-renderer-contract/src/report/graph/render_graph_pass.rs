use serde::{Deserialize, Serialize};

use crate::report::graph::render_graph_pass_kind::RenderGraphPassKind;

/// Pass that a viewport's frame ran, as the frame graph placed it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderGraphPass {
  pub name: String,
  pub kind: RenderGraphPassKind,
  /// Encode group the pass is recorded in.
  pub group: String,
  /// Render pass it draws in, which neighbouring raster passes may share, or `None` for a pass of another kind.
  pub render_pass: Option<u32>,
}
