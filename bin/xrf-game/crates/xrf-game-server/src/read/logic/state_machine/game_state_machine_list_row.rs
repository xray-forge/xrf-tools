use serde::Serialize;

use crate::read::logic::state_machine::game_state_machine_subject::GameStateMachineSubject;

/// State machine of the world, as a list shows it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameStateMachineListRow {
  pub name: String,
  /// Entity it runs for; `None` for a state machine that runs for none, and for a row about all it runs for.
  pub subject: Option<GameStateMachineSubject>,
  /// Number of entities it runs for; `None` for a state machine that runs for none.
  pub subjects: Option<usize>,
  /// State it is in; `None` before it starts.
  pub state: Option<String>,
  /// Whether that state is final.
  pub is_finished: bool,
  /// Time in that state, of real play.
  pub in_state_s: Option<f64>,
}

impl GameStateMachineListRow {
  /// Describes which state machine it is: `quest`, or `door of 7 zat_door` for one that runs for a subject.
  pub fn describe_name(&self) -> String {
    match &self.subject {
      Some(subject) => format!("{} of {}", self.name, subject.describe()),
      None => self.name.clone(),
    }
  }

  /// Describes which it is and where it stands: `quest: in scanning for 12.5 s`.
  pub fn describe_title(&self) -> String {
    format!("{}: {}", self.describe_name(), self.describe())
  }

  /// Describes where it stands, to follow its name: `in scanning for 12.5 s`, `finished in done`, `not started` or
  /// `runs for 3 subjects`.
  pub fn describe(&self) -> String {
    match (&self.state, self.in_state_s) {
      (Some(state), _) if self.is_finished => format!("finished in {state}"),
      (Some(state), Some(time)) => format!("in {state} for {time:.1} s"),
      (Some(state), None) => format!("in {state}"),
      (None, _) => match self.subjects.filter(|_| self.subject.is_none()) {
        Some(1) => String::from("runs for 1 subject"),
        Some(count) => format!("runs for {count} subjects"),
        None => String::from("not started"),
      },
    }
  }
}
