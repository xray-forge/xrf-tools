use serde::{Deserialize, Serialize};

use crate::contract::camera::world_camera_pose::WorldCameraPose;
use crate::contract::weather::world_weather_report::WorldWeatherReport;

/// Event a viewport's world sends to its page.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum WorldViewportEvent {
  /// Camera pose, sent while it moves and once more after it stops.
  Camera { pose: WorldCameraPose },
  /// Whole steps of fly speed requested by the wheel while the secondary button is held, positive for faster. The page
  /// owns the speed setting and applies them.
  FlySpeed { steps: i32 },
  /// Weather state, sent on change a few times per second at most; `None` while nothing plays.
  Weather { report: Option<WorldWeatherReport> },
}
