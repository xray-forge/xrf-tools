use serde::{Deserialize, Serialize};

/// Grass as planted.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderAppliedGrass {
  /// Planting radius around the camera in metres, in whole slots.
  pub radius: f32,
  /// Spacing of the grass, held to the settings' bounds; lower is denser.
  pub density: f32,
  pub height: f32,
  /// Most tufts that the buffers hold.
  pub tufts: u32,
  /// Tufts that the radius and density ask for; more than `tufts` when a GPU buffer cannot hold them all.
  pub wanted: u32,
}
