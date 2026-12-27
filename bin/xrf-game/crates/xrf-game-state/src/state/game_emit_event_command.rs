use serde::{Deserialize, Serialize};
use xrf_game_script::ScriptEventKind;

/// Request to emit an event for rules and state machines alone, as if it had happened.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameEmitEventCommand {
  pub event: ScriptEventKind,
  /// Raw id of the object that is its subject.
  pub subject: u64,
  /// Raw id of the object that it concerns beside the subject: a killer, an attacker, an item or a volume.
  pub other: Option<u64>,
}
