use std::error::Error;
use std::fmt::{self, Display, Formatter};

use crate::logic::state_machine::declared::state_machine_form::StateMachineForm;
use crate::logic::state_machine::run::world_state_machines::WorldStateMachines;

/// Reason a state machine is not started or put in a state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StateMachineError {
  /// No definition declares the state machine.
  Undeclared {
    state_machine: String,
    closest: Option<String>,
  },
  /// The state machine runs for a subject, and none is given.
  MissingSubject { state_machine: String },
  /// The state machine runs for no subject, and one is given.
  UnexpectedSubject {
    form: StateMachineForm,
    state_machine: String,
  },
  /// The game has no object of the subject's raw id.
  SubjectNotFound { subject: u64 },
  /// The state machine has no such state.
  UnknownState {
    form: StateMachineForm,
    state_machine: String,
    state: String,
    /// Names of the states it has.
    states: Vec<String>,
  },
  /// The quest starts by its own starts alone.
  QuestStart { quest: String },
  /// The quest has parameters, so it runs as many times as it is started.
  QuestParameters { quest: String },
  /// The values do not fit the quest, for this reason.
  QuestValues { quest: String, problem: String },
  /// None of the quest's starts holds.
  QuestNotStarted { quest: String },
  /// No quest of this name and number runs.
  QuestNotRunning { quest: String },
  /// As many quests started with parameters run as may.
  TooManyQuests,
  /// The quest has ended, which no definition changes.
  QuestEnded { quest: String, ending: String },
}

impl Display for StateMachineError {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::Undeclared {
        state_machine,
        closest: None,
      } => write!(formatter, "no definition declares a state machine '{state_machine}'"),
      Self::Undeclared {
        state_machine,
        closest: Some(closest),
      } => write!(
        formatter,
        "no definition declares a state machine '{state_machine}'; did you mean '{closest}'?"
      ),
      Self::MissingSubject { state_machine } => write!(
        formatter,
        "state machine '{state_machine}' runs for a subject: give the id of the object"
      ),
      Self::UnexpectedSubject { form, state_machine } => {
        write!(formatter, "{} '{state_machine}' runs for no subject", form.get_noun())
      }
      Self::SubjectNotFound { subject } => write!(formatter, "the game has no object {subject}"),
      Self::UnknownState {
        form,
        state_machine,
        state,
        states,
      } => write!(
        formatter,
        "{} '{state_machine}' has no state '{state}', only {}",
        form.get_noun(),
        states.join(", ")
      ),
      Self::QuestStart { quest } => write!(formatter, "quest '{quest}' starts by its own 'starts' alone"),
      Self::QuestParameters { quest } => write!(
        formatter,
        "quest '{quest}' has parameters and may run many times: 'start_quest' starts one, and 'quest_count' counts them"
      ),
      Self::QuestValues { quest, problem } => write!(formatter, "quest '{quest}' is not started: {problem}"),
      Self::QuestNotStarted { quest } => {
        write!(
          formatter,
          "quest '{quest}' is not started: none of its 'starts' holds now"
        )
      }
      Self::QuestNotRunning { quest } => write!(formatter, "no quest '{quest}' runs"),
      Self::TooManyQuests => write!(
        formatter,
        "{} quests started with parameters run already, the most that may",
        WorldStateMachines::MAX_STARTED
      ),
      Self::QuestEnded { quest, ending } => write!(formatter, "quest '{quest}' has ended in '{ending}' and stays so"),
    }
  }
}

impl Error for StateMachineError {}
