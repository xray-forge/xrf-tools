use serde::Serialize;

/// Transition of a state machine as tools show it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameTransitionReading {
  /// Name among those that leave the same state.
  pub name: String,
  /// State it leaves; `None` for every state that is not final but the one it leads to.
  pub from: Option<String>,
  pub to: String,
  /// Trigger it waits for: `after 5 s`, `at each death`. `None` for a change of what its condition reads.
  pub waits: Option<String>,
  /// Condition as written.
  pub condition: Option<String>,
  /// What the player gets as it is taken: `3000 money`.
  pub rewards: Vec<String>,
  /// Actions run as it is taken, as written.
  pub actions: Vec<String>,
  /// Whether the state machine is in a state it leaves.
  pub is_waiting: bool,
  /// Time until it is evaluated by the clock; `None` unless it is waiting for one.
  pub due_in_s: Option<f64>,
  /// Terms of its condition that do not hold now, each with the value it reads; empty unless it is waiting, and for one
  /// that waits for an event, whose fields are not known before it.
  pub failing: Vec<String>,
  /// Why it was not taken at the latest event since the state was entered; `None` unless it waits for one.
  pub failed: Option<String>,
}

impl GameTransitionReading {
  /// Describes the transition in a line: `timeout: scanning -> done, after 5 s, if robbed; robbed reads false`.
  pub(crate) fn describe(&self) -> String {
    let mut text: String = format!(
      "{}: {} -> {}, {}",
      self.name,
      self.from.as_deref().unwrap_or("any state"),
      self.to,
      self.describe_need()
    );
    let missing: Vec<String> = self.list_missing();

    if !missing.is_empty() {
      text.push_str(&format!("; {}", missing.join(", ")));
    }

    text
  }

  /// Describes when it is taken: `after 5 s, if robbed`.
  pub fn describe_need(&self) -> String {
    let condition: Option<String> = self.condition.as_ref().map(|condition| format!("if {condition}"));
    let texts: Vec<String> = self.waits.iter().cloned().chain(condition).collect();

    texts.join(", ")
  }

  /// Returns what it still lacks, each on its own: `due in 3.0 s`, `robbed reads false`. For one that waits for
  /// an event, why the latest did not take it. Empty when nothing tells.
  pub fn list_missing(&self) -> Vec<String> {
    let due: Option<String> = self.due_in_s.map(|time| format!("due in {time:.1} s"));

    due
      .into_iter()
      .chain(self.failing.iter().cloned())
      .chain(self.failed.clone())
      .collect()
  }
}
