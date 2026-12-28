use serde::Serialize;
use xrf_collections::BTreeSet;

use crate::function::action::game_action_call::GameActionCall;
use crate::logic::condition::condition_reads::ConditionReads;
use crate::logic::state_machine::declared::declared_state::DeclaredState;
use crate::logic::state_machine::declared::declared_transition::DeclaredTransition;

/// State machine of a game.
#[derive(Debug, Serialize)]
pub struct DeclaredStateMachine {
  pub name: String,
  /// State it starts in, one of `states`.
  pub initial: String,
  /// Whether it starts with the game.
  pub is_autostart: bool,
  /// Whether it runs for a subject, and for several at once.
  pub has_subject: bool,
  /// States, by name.
  pub states: Vec<DeclaredState>,
  /// Transitions, in the order they are evaluated: by priority, then those of each state as written, then those out of
  /// every state.
  pub transitions: Vec<DeclaredTransition>,
  /// Fingerprint of the definition it is read from (`DefinitionLoader::find_fingerprint`).
  #[serde(skip)]
  pub(crate) fingerprint: Option<u64>,
}

impl DeclaredStateMachine {
  /// Returns the state `name`.
  pub fn find_state(&self, name: &str) -> Option<&DeclaredState> {
    self
      .states
      .binary_search_by(|state| state.name.as_str().cmp(name))
      .ok()
      .map(|index| &self.states[index])
  }

  /// Returns the transitions out of `state`, in the order they are evaluated; none out of a final one.
  pub fn list_transitions(&self, state: &DeclaredState) -> impl Iterator<Item = &DeclaredTransition> {
    self
      .transitions
      .iter()
      .filter(|transition| !state.is_final && transition.leaves(&state.name))
  }

  /// Returns the names of the state machines whose state its conditions ask for, sorted.
  pub fn list_read(&self) -> BTreeSet<&str> {
    self
      .transitions
      .iter()
      .filter_map(|transition| transition.condition.as_ref())
      .flat_map(ConditionReads::list_states)
      .map(|read| read.condition.state_machine.get_name())
      .collect()
  }

  /// Returns the actions of its states, then those of its transitions.
  pub(crate) fn list_actions(&self) -> impl Iterator<Item = &GameActionCall> {
    self
      .states
      .iter()
      .flat_map(|state| &state.enter)
      .chain(self.transitions.iter().flat_map(|transition| &transition.actions))
  }

  /// Returns the names of the state machines its actions start.
  pub fn list_started(&self) -> impl Iterator<Item = &str> {
    self.list_actions().filter_map(GameActionCall::get_started)
  }
}
