use serde::Serialize;

/// The sun's position at one hour of the extended engine's sun table, in degrees, under the table's own names.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SunPosition {
  /// `sun_altitude`, which `setHP` takes as the heading.
  pub altitude: f32,
  /// `sun_longitude`, which `setHP` takes as the pitch.
  pub longitude: f32,
}
