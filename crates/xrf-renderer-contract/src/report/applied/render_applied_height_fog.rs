use serde::{Deserialize, Serialize};

/// Height fog in use.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderAppliedHeightFog {
  /// Distance above and below the world's zero height over which the fog grows from none to full, in metres.
  pub height: f32,
  /// Extra thickness of the distance fog where the height fog is full; 1 doubles it.
  pub density: f32,
  /// Strength of the sun's colour when looking towards the sun.
  pub sun_color: f32,
  /// Strength at which bright parts of the frame blur into the fog, 0 while nothing is scattered.
  pub scattering: f32,
  /// Share of the height fog drawn at the camera's position: 0 indoors, 1 outdoors.
  pub indoor_share: f32,
}
