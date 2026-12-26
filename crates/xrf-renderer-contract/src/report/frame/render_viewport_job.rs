use serde::{Deserialize, Serialize};

/// Long job of a viewport: a recording, a sequence, or a map or object capture; one runs at a time across all
/// viewports.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RenderViewportJob {
  Recording,
  Sequence,
  Capture,
}
