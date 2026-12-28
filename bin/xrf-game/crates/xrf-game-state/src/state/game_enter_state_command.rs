use serde::{Deserialize, Serialize};

/// Request to put a state machine in a state.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameEnterStateCommand {
  /// Name of the state machine.
  pub state_machine: String,
  /// Raw id of the object it runs for; `None` for a state machine that runs for none.
  pub subject: Option<u64>,
  /// State to enter, or its initial one for `None`.
  pub state: Option<String>,
}
