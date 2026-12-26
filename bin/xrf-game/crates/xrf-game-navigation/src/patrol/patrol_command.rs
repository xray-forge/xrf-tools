use serde::{Deserialize, Serialize};

use crate::patrol::patrol_route_type::PatrolRouteType;

/// External patrol change, taken by the loop at a tick, recorded and replayed (`set_patrol_path` in X-Ray).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum PatrolCommand {
  /// Starts object `object`, by its raw id, following `patrol` from its nearest point, replacing any follow it had.
  ///
  /// A squad's first member follows it, and the others go in formation behind.
  Follow {
    object: u64,
    patrol: String,
    route_type: PatrolRouteType,
  },
  /// Ends the follow or formation slot of object `object` where it stands. For a squad, ends its first member's follow
  /// and every slot behind it.
  Stop { object: u64 },
}
