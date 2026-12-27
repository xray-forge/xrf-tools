use serde::{Deserialize, Serialize};
use xrf_collections::BTreeMap;

/// Request to emit an event for rules and state machines alone, as if it had happened.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameEmitEventCommand {
  /// Name of one of the game's own events or of one that a definition declares.
  pub event: String,
  /// Raw ids of the objects it concerns, by the event's role for each.
  pub roles: BTreeMap<String, u64>,
}
