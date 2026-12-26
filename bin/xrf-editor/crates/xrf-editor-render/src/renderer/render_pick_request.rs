use serde::{Deserialize, Serialize};

/// Point of a viewport to pick at.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderPickRequest {
  /// Distance from the viewport's left edge, in CSS pixels.
  pub x: f32,
  /// Distance from the viewport's top edge, in CSS pixels.
  pub y: f32,
  /// Whether the pick passes through glass.
  pub is_through: bool,
}
