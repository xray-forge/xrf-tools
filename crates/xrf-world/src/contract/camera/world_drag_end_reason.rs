use serde::{Deserialize, Serialize};

/// Reason a drag over a viewport ended.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum WorldDragEndReason {
  /// The button was released.
  Released,
  /// The drag was interrupted by Escape, another window or a lost pointer; an edit drag reverts.
  Cancelled,
}
