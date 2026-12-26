use serde::Serialize;

/// Shape of a light's reach.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LightKind {
  /// In every direction, up to its range.
  Point,
  /// Within a cone along its direction, through its projector.
  Spot,
}
