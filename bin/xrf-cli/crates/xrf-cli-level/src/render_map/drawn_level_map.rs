use std::time::Duration;

use serde::Serialize;
use xrf_world::WorldLevelFindings;

/// What only a drawn map has: the time from opening its level, and the parts of the level it lacks.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DrawnLevelMap {
  #[serde(with = "xrf_units::duration_ms")]
  pub duration: Duration,
  pub findings: WorldLevelFindings,
}
