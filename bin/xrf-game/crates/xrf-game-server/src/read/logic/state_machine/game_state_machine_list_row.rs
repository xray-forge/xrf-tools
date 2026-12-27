use serde::Serialize;

/// State machine of the world, as a list shows it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameStateMachineListRow {
  pub name: String,
  /// State it is in; `None` before it starts.
  pub state: Option<String>,
  /// Whether that state is final.
  pub is_finished: bool,
  /// Time in that state, of real play.
  pub in_state_s: Option<f64>,
}

impl GameStateMachineListRow {
  /// Describes where it stands, to follow its name: `in scanning for 12.5 s`, `finished in done` or `not started`.
  pub fn describe(&self) -> String {
    match (&self.state, self.in_state_s) {
      (Some(state), _) if self.is_finished => format!("finished in {state}"),
      (Some(state), Some(time)) => format!("in {state} for {time:.1} s"),
      (Some(state), None) => format!("in {state}"),
      (None, _) => String::from("not started"),
    }
  }
}
