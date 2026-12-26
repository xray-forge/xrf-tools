use serde::{Deserialize, Serialize};

/// Command to a described camera.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum WorldCameraCommand {
  /// Returns the camera to its start.
  Reset,
  /// Multiplies the distance to the target by `step`; above one moves away.
  Dolly { step: f32 },
}
