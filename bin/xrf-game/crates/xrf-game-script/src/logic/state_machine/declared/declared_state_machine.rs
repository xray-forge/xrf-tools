use std::cmp::Reverse;

use serde::Serialize;
use xrf_collections::{BTreeSet, OrderedMap};
use xrf_game_definition::DefinitionLoader;
use xrf_game_facts::FactDefinitions;

use crate::function::action::game_action_call::GameActionCall;
use crate::logic::condition::condition_reads::ConditionReads;
use crate::logic::condition::logic_fields::LogicFields;
use crate::logic::state_machine::declared::declared_state::DeclaredState;
use crate::logic::state_machine::declared::declared_transition::DeclaredTransition;
use crate::logic::state_machine::declared::transition_trigger::TransitionTrigger;
use crate::logic::state_machine::written::state_machine_definition::StateMachineDefinition;
use crate::logic::state_machine::written::transition_definition::TransitionDefinition;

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
}

impl DeclaredStateMachine {
  /// Creates the state machine `name` from its `definition`, or reports to `loader` why a transition waits for nothing
  /// sound.
  pub(crate) fn new(loader: &mut DefinitionLoader, name: String, definition: StateMachineDefinition) -> Option<Self> {
    let StateMachineDefinition {
      initial,
      autostart: is_autostart,
      subject: has_subject,
      states: written,
      transitions: shared,
    } = definition;
    let mut states: Vec<DeclaredState> = Vec::with_capacity(written.len());
    let mut transitions: Vec<Option<DeclaredTransition>> = Vec::new();
    let mut declare = |from: Option<&str>, written: OrderedMap<String, TransitionDefinition>| {
      for (transition_name, transition) in written {
        let TransitionDefinition {
          on,
          changed,
          after,
          after_game,
          every,
          every_game,
          r#if: condition,
          to,
          priority,
          r#do: actions,
        } = transition;

        transitions.push(
          match TransitionTrigger::read(on, changed, after, after_game, every, every_game) {
            Ok(trigger) => Some(DeclaredTransition {
              name: transition_name,
              from: from.map(String::from),
              to,
              trigger,
              condition,
              priority,
              actions,
            }),
            Err(problem) => {
              let part: String = from.map(|state| format!("states.{state}.")).unwrap_or_default();

              loader.push_failure::<StateMachineDefinition>(
                &name,
                &format!("{part}transitions.{transition_name}"),
                problem,
              );

              None
            }
          },
        );
      }
    };

    for (state, definition) in written {
      declare(Some(&state), definition.transitions);
      states.push(DeclaredState {
        name: state,
        enter: definition.enter,
        is_final: definition.r#final,
      });
    }

    declare(None, shared);

    let mut transitions: Vec<DeclaredTransition> = transitions.into_iter().collect::<Option<_>>()?;

    // Stable, so those of one priority stay as written.
    transitions.sort_by_key(|transition| Reverse(transition.priority));

    Some(Self {
      name,
      initial,
      is_autostart,
      has_subject,
      states,
      transitions,
    })
  }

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

  /// Returns a warning for each field of an event that one of its transitions reads and that hides one of `facts`.
  pub(crate) fn list_hidden(&self, facts: &FactDefinitions) -> BTreeSet<String> {
    self
      .transitions
      .iter()
      .flat_map(|transition| LogicFields::new(transition.condition.as_ref(), &transition.actions).list_hidden(facts))
      .collect()
  }

  /// Returns the actions of its states, then those of its transitions.
  pub fn list_actions(&self) -> impl Iterator<Item = &GameActionCall> {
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
