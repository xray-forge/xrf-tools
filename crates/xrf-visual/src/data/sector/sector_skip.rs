use serde::Serialize;

use crate::data::visual::geometry::visual_skip_cause::VisualSkipCause;

/// Drawable of a sector that produced no geometry, with the reason.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SectorSkip {
  /// Index of the drawable in the level's visuals.
  pub drawable: u32,
  pub cause: VisualSkipCause,
  pub reason: String,
}
