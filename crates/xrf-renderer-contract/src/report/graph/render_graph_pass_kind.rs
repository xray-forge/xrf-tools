use serde::{Deserialize, Serialize};
use xrf_renderer_core::GraphPassKind;

/// Kind of a frame graph pass; `Encoder` records copies and readbacks, and `Bridge` is an encoder pass the graph cannot
/// check.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RenderGraphPassKind {
  Raster,
  Compute,
  Encoder,
  Bridge,
}

impl From<GraphPassKind> for RenderGraphPassKind {
  fn from(kind: GraphPassKind) -> Self {
    match kind {
      GraphPassKind::Raster => Self::Raster,
      GraphPassKind::Compute => Self::Compute,
      GraphPassKind::Encoder => Self::Encoder,
      GraphPassKind::Bridge => Self::Bridge,
    }
  }
}
