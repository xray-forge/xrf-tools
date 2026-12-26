use serde::{Deserialize, Serialize};

/// Size of an exported level map, in pixels; the capture's size for an SVG.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct MapExportOutcome {
  pub width: u32,
  pub height: u32,
}
