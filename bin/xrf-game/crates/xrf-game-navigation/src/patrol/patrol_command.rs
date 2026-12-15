use serde::{Deserialize, Serialize};

use crate::patrol::patrol_route_type::PatrolRouteType;

/// External patrol change, taken by the loop at a tick, recorded and replayed. xray16: `set_patrol_path`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum PatrolCommand {
  /// Starts object `object`, by its raw id, following `patrol` from its nearest point, replacing any follow it had; a
  /// squad's first member follows it, the others in formation behind.
  Follow {
    object: u64,
    patrol: String,
    route_type: PatrolRouteType,
  },
  /// Ends object `object`'s follow or formation slot where it stands; a squad's, its every member's.
  Stop { object: u64 },
}
