use serde::{Deserialize, Serialize};

/// Screen-space indirect light in use.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderAppliedIndirectLight {
  /// Strength of the bounced light.
  pub intensity: f32,
  /// Whether it shares VBAO's search rather than running its own.
  pub is_shared: bool,
}
