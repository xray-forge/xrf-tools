use serde::Serialize;

use crate::data::visual::geometry::visual_geometry::VisualGeometry;
use crate::data::visual::geometry::visual_skip_cause::VisualSkipCause;

/// Packed geometry of a submesh, or the reason it has none.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum VisualSubmeshContent {
  Packed { geometry: VisualGeometry },
  Skipped { cause: VisualSkipCause, reason: String },
}

impl From<VisualGeometry> for VisualSubmeshContent {
  fn from(geometry: VisualGeometry) -> Self {
    Self::Packed { geometry }
  }
}
