use serde::{Deserialize, Serialize};

/// Distance fog in use.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderAppliedFog {
  pub color: [f32; 3],
  /// Distance at which the fog is total, or the far plane when that is nearer, in metres.
  pub distance: f32,
  /// Density of the fog; a higher value starts it nearer to the camera, as a share of its distance.
  pub density: f32,
}
