use serde::Serialize;
use xrf_game_definition::{DefinitionKind, DefinitionLoader};

use crate::logic::quest::quest_states::QuestStates;
use crate::logic::quest::written::quest_definition::QuestDefinition;
use crate::logic::quest::written::quest_kind::QuestKind;
use crate::logic::state_machine::written::state_machine_definition::StateMachineDefinition;
use crate::logic::state_machine::written::state_machine_kind::StateMachineKind;

/// Kind of definition that a state machine is written as, at which its issues are reported.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StateMachineForm {
  StateMachine,
  Quest,
}

impl StateMachineForm {
  /// Returns the word that names the kind in headers.
  pub fn get_kind(self) -> &'static str {
    match self {
      Self::StateMachine => StateMachineKind::NAME,
      Self::Quest => QuestKind::NAME,
    }
  }

  /// Returns what a sentence calls it.
  pub fn get_noun(self) -> &'static str {
    match self {
      Self::StateMachine => "state machine",
      Self::Quest => "quest",
    }
  }

  /// Returns the path of the transitions out of `state`, or of those out of every state without one.
  pub(crate) fn get_transitions_path(self, state: Option<&str>) -> String {
    match (self, state) {
      (Self::Quest, Some(QuestStates::WAITING)) => String::from("starts"),
      (_, Some(state)) => format!("states.{state}.transitions"),
      (_, None) => String::from("transitions"),
    }
  }

  /// Reports a failure of the field at `path` of the definition `name`.
  pub(crate) fn push_failure(self, loader: &mut DefinitionLoader, name: &str, path: &str, problem: impl Into<String>) {
    match self {
      Self::StateMachine => loader.push_failure::<StateMachineDefinition>(name, path, problem),
      Self::Quest => loader.push_failure::<QuestDefinition>(name, path, problem),
    }
  }

  /// Reports a failure of the definition `name` as a whole.
  pub(crate) fn push_definition_failure(self, loader: &mut DefinitionLoader, name: &str, problem: impl Into<String>) {
    match self {
      Self::StateMachine => loader.push_definition_failure::<StateMachineDefinition>(name, problem),
      Self::Quest => loader.push_definition_failure::<QuestDefinition>(name, problem),
    }
  }

  /// Reports a warning of the definition `name` as a whole.
  pub fn push_warning(self, loader: &mut DefinitionLoader, name: &str, problem: impl Into<String>) {
    match self {
      Self::StateMachine => loader.push_warning::<StateMachineDefinition>(name, problem),
      Self::Quest => loader.push_warning::<QuestDefinition>(name, problem),
    }
  }
}
