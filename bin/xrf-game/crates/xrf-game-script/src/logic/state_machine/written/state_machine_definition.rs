use xrf_collections::{BTreeMap, OrderedMap};
use xrf_game_definition::Definition;

use crate::logic::state_machine::written::state_definition::StateDefinition;
use crate::logic::state_machine::written::state_machine_kind::StateMachineKind;
use crate::logic::state_machine::written::transition_definition::TransitionDefinition;

/// A state machine: something of the world that is in one state at a time, such as an alarm, or each door of a level.
/// Saves keep the state. A quest has a kind of its own, `quest`.
#[derive(Debug, Definition)]
#[definition(kind = StateMachineKind)]
pub struct StateMachineDefinition {
  /// State it starts in.
  pub initial: String,
  /// Whether it starts with the game, or as soon as a save made without it is loaded. Any other starts by the action
  /// `start_state_machine`.
  #[field(default = false)]
  pub autostart: bool,
  /// Whether it runs for an object, its subject, and for several at once, each in a state of its own. Its conditions
  /// and actions name that object as `param.subject`, and an event about another one does not wake it. It ends when the
  /// object leaves the game.
  #[field(default = false)]
  pub subject: bool,
  /// States of the state machine, at least the initial one.
  pub states: BTreeMap<String, StateDefinition>,
  /// Transitions out of every state that is not final, but for the state each leads to. Of one priority, those of the
  /// state itself go first.
  pub transitions: OrderedMap<String, TransitionDefinition>,
}
