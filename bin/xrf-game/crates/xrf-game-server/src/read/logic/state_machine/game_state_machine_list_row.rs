use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_script::QuestStates;

use crate::read::logic::state_machine::game_state_machine_subject::GameStateMachineSubject;

/// State machine of the world, as a list shows it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameStateMachineListRow {
  /// Name, with its number for a quest started with parameters: `bring_item#12`.
  pub name: String,
  /// Whether it is a quest.
  pub is_quest: bool,
  /// Object it runs for; `None` for a state machine that runs for none, and for a row about all it runs for.
  pub subject: Option<GameStateMachineSubject>,
  /// Number of objects it runs for; `None` for a state machine that runs for none.
  pub subjects: Option<usize>,
  /// State it is in; `None` before it starts.
  pub state: Option<String>,
  /// Whether that state is final.
  pub is_finished: bool,
  /// Time in that state, of real play.
  pub in_state_s: Option<f64>,
  /// Objectives of the state it is in; `None` without any.
  pub objectives: Option<usize>,
  /// Those of `objectives` that are done; `None` without any.
  pub objectives_done: Option<usize>,
  /// What a quest was started with, by the names of its parameters, or their types while none is started.
  pub values: BTreeMap<String, String>,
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

  /// Returns whether it is a quest that nothing has started yet.
  pub(crate) fn is_waiting(&self) -> bool {
    self.is_quest && self.state.as_deref() == Some(QuestStates::WAITING)
  }

  /// Describes where it stands, to follow its name: `in scanning for 12.5 s`, `finished in done`, `not started` or
  /// `runs for 3 subjects`. For a quest also `waiting to start`, how many objectives of its state are done, and what it
  /// was started with.
  pub fn describe(&self) -> String {
    let values = self.values.iter().map(|(name, value)| format!(", {name} {value}"));

    [self.describe_state()].into_iter().chain(values).collect()
  }

  fn describe_state(&self) -> String {
    match (&self.state, self.in_state_s) {
      (Some(state), _) if self.is_finished => format!("finished in {state}"),
      _ if self.is_waiting() => String::from("waiting to start"),
      (Some(state), Some(time)) => match (self.objectives_done, self.objectives) {
        (Some(done), Some(objectives)) => {
          format!("in {state} for {time:.1} s, {done} of {objectives} objectives done")
        }
        _ => format!("in {state} for {time:.1} s"),
      },
      (Some(state), None) => format!("in {state}"),
      (None, _) => match self.subjects.filter(|_| self.subject.is_none()) {
        Some(1) => String::from("runs for 1 subject"),
        Some(count) => format!("runs for {count} subjects"),
        None => String::from("not started"),
      },
    }
  }
}
