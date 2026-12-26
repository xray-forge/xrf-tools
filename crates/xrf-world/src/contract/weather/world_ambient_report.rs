use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::contract::weather::world_ambient_effect_report::WorldAmbientEffectReport;

/// State of the weather's ambient effects near a viewport's camera.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldAmbientReport {
  /// Effect playing now, if any.
  pub effect: Option<WorldAmbientEffectReport>,
  /// Whether the camera is indoors, where no effect starts.
  pub is_indoors: bool,
  /// Real time until the next effect may start.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub wait: Duration,
  /// Effects started since the level opened.
  pub played: u32,
}
