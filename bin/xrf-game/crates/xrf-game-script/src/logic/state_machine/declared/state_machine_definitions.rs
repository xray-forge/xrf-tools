use std::cmp::Reverse;
use std::ops::Range;

use serde::{Serialize, Serializer};
use xrf_collections::{BTreeSet, OrderedMap};
use xrf_game_definition::DefinitionLoader;
use xrf_game_expression::{Condition, ExpressionScope};
use xrf_game_facts::FactDefinitions;
use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateKeySpace;
use xrf_text::EditDistance;

use crate::event::declaration::event_definitions::EventDefinitions;
use crate::event::declaration::event_id::EventId;
use crate::function::action::game_action_call::GameActionCall;
use crate::function::expression::game_expression_functions::GameExpressionFunctions;
use crate::function::world::in_state_condition::InStateCondition;
use crate::logic::condition::condition_reads::ConditionReads;
use crate::logic::condition::state_read::StateRead;
use crate::logic::rule::rule_definitions::RuleDefinitions;
use crate::logic::state_machine::declared::declared_state::DeclaredState;
use crate::logic::state_machine::declared::declared_state_machine::DeclaredStateMachine;
use crate::logic::state_machine::declared::declared_transition::DeclaredTransition;
use crate::logic::state_machine::declared::state_machine_checks::StateMachineChecks;
use crate::logic::state_machine::declared::state_machine_id::StateMachineId;
use crate::logic::state_machine::declared::transition_id::TransitionId;
use crate::logic::state_machine::declared::transition_trigger::TransitionTrigger;
use crate::logic::state_machine::run::state_machine_error::StateMachineError;
use crate::logic::state_machine::run::state_machine_instance_id::StateMachineInstanceId;
use crate::logic::state_machine::written::state_machine_definition::StateMachineDefinition;
use crate::logic::state_machine::written::transition_definition::TransitionDefinition;
use crate::logic::wake::logic_index::LogicIndex;
use crate::logic::wake::world_read::WorldRead;

/// State machines of a game, in name order, with the transitions that each trigger wakes. They are read once at its
/// start and never saved or digested; `WorldStateMachines` keeps the state of each.
#[derive(Debug, Default)]
pub struct StateMachineDefinitions {
  /// State machines sorted by name. The index of one is its id.
  state_machines: Vec<DeclaredStateMachine>,
  /// Numbers of each state machine's transitions.
  numbers: Vec<Range<u32>>,
  waiting: LogicIndex<TransitionId>,
}

impl StateMachineDefinitions {
  /// Reads every state machine of `loader`, whose conditions and actions name `facts`, `events` and the native
  /// functions. Read them after both.
  ///
  /// It is a failure for one to name a state that is not there, or to have a transition that would never be evaluated.
  /// A state nothing leads to, or nothing leaves without being final, is a warning.
  pub fn read(loader: &mut DefinitionLoader, facts: &FactDefinitions, events: &EventDefinitions) -> Self {
    let functions: GameExpressionFunctions<'_> = GameExpressionFunctions::new(facts.get_definition_names());
    let scope: ExpressionScope<'_> = ExpressionScope {
      facts,
      functions: Some(&functions),
      // Each transition is then held to the roles of the event it waits for.
      roles: events.get_roles(),
    };
    let mut declared: Self = Self::default();

    for (name, definition) in loader.read_in::<StateMachineDefinition>(scope) {
      if let Some(state_machine) = Self::declare(loader, name, definition)
        && StateMachineChecks::new(&state_machine, events).check(loader)
      {
        declared.state_machines.push(state_machine);
      }
    }

    declared.index(facts, events);

    for state_machine in &declared.state_machines {
      let conditions = state_machine.transitions.iter().filter_map(|it| it.condition.as_ref());

      for problem in declared
        .list_read_problems(conditions)
        .into_iter()
        .chain(declared.list_start_problems(state_machine.list_actions()))
      {
        loader.push_definition_failure::<StateMachineDefinition>(&state_machine.name, problem);
      }
    }

    declared
  }

  /// Warns of each state machine that nothing starts: not the game's start, an action of `rules`, nor a state machine
  /// that one of them starts. Skipped after a failure, as what was refused may be what starts it.
  pub fn check_started(&self, loader: &mut DefinitionLoader, rules: &RuleDefinitions) {
    if loader.has_failures() {
      return;
    }

    let mut started: BTreeSet<&str> = BTreeSet::new();
    let mut open: Vec<&str> = self
      .state_machines
      .iter()
      .filter(|state_machine| state_machine.is_autostart)
      .map(|state_machine| state_machine.name.as_str())
      .chain(
        rules
          .iter()
          .flat_map(|(_, rule)| &rule.actions)
          .filter_map(GameActionCall::get_started),
      )
      .collect();

    // Followed from what starts by itself, so state machines that only start each other are found.
    while let Some(name) = open.pop() {
      if started.insert(name)
        && let Some(state_machine) = self.find(name).and_then(|id| self.get(id))
      {
        open.extend(state_machine.list_started());
      }
    }

    for state_machine in &self.state_machines {
      if !started.contains(state_machine.name.as_str()) {
        loader.push_warning::<StateMachineDefinition>(
          &state_machine.name,
          if state_machine.has_subject {
            "never starts: start it by the action 'start_state_machine' with an 'entity'"
          } else {
            "never starts: write 'autostart = true', or start it by the action 'start_state_machine'"
          },
        );
      }
    }
  }

  /// Returns the state machine `state_machine`, or `None` for an id of other definitions.
  pub fn get(&self, state_machine: StateMachineId) -> Option<&DeclaredStateMachine> {
    self.state_machines.get(state_machine.get_index())
  }

  /// Returns the id of the state machine `name`.
  pub fn find(&self, name: &str) -> Option<StateMachineId> {
    self.find_index(name).map(|index| StateMachineId::new(index, name))
  }

  /// Returns the id of the state machine `name` as it runs for `subject`, if it runs for one.
  ///
  /// # Errors
  ///
  /// Returns an error when no definition declares it, or it runs for a subject and has none, or the other way round.
  pub fn find_instance(
    &self,
    name: &str,
    subject: Option<ObjectId>,
  ) -> Result<StateMachineInstanceId, StateMachineError> {
    let (state_machine, declared): (StateMachineId, &DeclaredStateMachine) = self
      .find(name)
      .and_then(|id| Some((id, self.get(id)?)))
      .ok_or_else(|| StateMachineError::Undeclared {
        state_machine: String::from(name),
        closest: self.find_closest(name).map(String::from),
      })?;

    match (declared.has_subject, subject) {
      (true, None) => Err(StateMachineError::MissingSubject {
        state_machine: String::from(name),
      }),
      (false, Some(_)) => Err(StateMachineError::UnexpectedSubject {
        state_machine: String::from(name),
      }),
      _ => Ok(StateMachineInstanceId { state_machine, subject }),
    }
  }

  /// Returns the declared name closest to the misspelt `name`, if any is close.
  pub fn find_closest(&self, name: &str) -> Option<&str> {
    EditDistance::find_closest(
      name,
      self
        .state_machines
        .iter()
        .map(|state_machine| state_machine.name.as_str()),
    )
  }

  /// Returns every state machine by its id, in name order.
  pub fn iter(&self) -> impl Iterator<Item = (StateMachineId, &DeclaredStateMachine)> {
    self
      .state_machines
      .iter()
      .zip(0..)
      .map(|(state_machine, index)| (StateMachineId::new(index, &state_machine.name), state_machine))
  }

  pub fn len(&self) -> usize {
    self.state_machines.len()
  }

  pub fn is_empty(&self) -> bool {
    self.state_machines.is_empty()
  }

  /// Returns whether a transition waits for an event, so that a tick without one need not list them.
  pub fn has_events(&self) -> bool {
    self.waiting.has_events()
  }

  /// Returns the reasons that `conditions` ask for states which the state machines they name do not have, or leave out
  /// the subject of one that runs for it.
  pub(crate) fn list_read_problems<'c>(&self, conditions: impl Iterator<Item = &'c Condition>) -> Vec<String> {
    conditions
      .flat_map(ConditionReads::list_states)
      .filter_map(|StateRead { condition, has_subject }| {
        let InStateCondition { state_machine, state } = condition;
        // A state machine that is not declared, or not read, is reported by itself.
        let state_machine: &DeclaredStateMachine = self.get(self.find(state_machine.get_name())?)?;

        if state_machine.has_subject != has_subject {
          let name: &str = &state_machine.name;

          return Some(if has_subject {
            format!(
              "asks for the state of '{name}' for an entity, and it runs for none: write in_state({name}, {state})"
            )
          } else {
            format!(
              "asks for the state of '{name}', which runs for a subject: name the entity first, as in \
               in_state(subject, {name}, {state})"
            )
          });
        }

        state_machine.find_state(state).is_none().then(|| {
          let name: &str = &state_machine.name;
          let states = state_machine.states.iter().map(|state| state.name.as_str());

          match EditDistance::find_closest(state, states) {
            Some(closest) => {
              format!("asks for the state '{state}', which '{name}' does not have; did you mean '{closest}'?")
            }
            None => format!("asks for the state '{state}', which '{name}' does not have"),
          }
        })
      })
      .collect()
  }

  /// Returns the reasons that `actions` cannot start the state machines they name: one that runs for a subject takes an
  /// entity, and no other does.
  pub(crate) fn list_start_problems<'a>(&self, actions: impl IntoIterator<Item = &'a GameActionCall>) -> Vec<String> {
    actions
      .into_iter()
      .filter_map(|action| {
        let state_machine: &DeclaredStateMachine = self.get(self.find(action.get_started()?)?)?;
        let name: &str = &state_machine.name;

        match (state_machine.has_subject, action.has_entity()) {
          (true, false) => Some(format!(
            "starts '{name}', which runs for a subject: write the 'entity' it runs for"
          )),
          (false, true) => Some(format!(
            "starts '{name}' for an entity, and it runs for none: leave 'entity' out"
          )),
          _ => None,
        }
      })
      .collect()
  }

  /// Returns the transitions that a change of `read` wakes, those of state machines in another state too.
  pub(crate) fn list_by_read(&self, read: &WorldRead) -> &[TransitionId] {
    self.waiting.list_by_read(read)
  }

  /// Returns the transitions that `event` wakes, those of state machines in another state too.
  pub(crate) fn list_by_event(&self, event: EventId) -> &[TransitionId] {
    self.waiting.list_by_event(event)
  }

  /// Returns whether a transition waits for `event`.
  pub fn waits_for(&self, event: EventId) -> bool {
    !self.list_by_event(event).is_empty()
  }

  /// Returns every transition of `state_machine` with its number, in the order they are evaluated.
  pub fn iter_transitions(
    &self,
    state_machine: StateMachineId,
  ) -> impl Iterator<Item = (TransitionId, &DeclaredTransition)> {
    self
      .get(state_machine)
      .zip(self.numbers.get(state_machine.get_index()))
      .into_iter()
      .flat_map(|(state_machine, numbers)| numbers.clone().zip(&state_machine.transitions))
      .map(|(number, transition)| (TransitionId(number), transition))
  }

  /// Returns the state machine of the transition `number`, and the transition.
  pub fn find_transition(&self, number: TransitionId) -> Option<(StateMachineId, &DeclaredTransition)> {
    let index: usize = self.numbers.partition_point(|numbers| numbers.end <= number.0);
    let state_machine: &DeclaredStateMachine = self.state_machines.get(index)?;
    let place: usize = usize::try_from(number.0.checked_sub(self.numbers.get(index)?.start)?).ok()?;

    Some((
      StateMachineId::new(u32::try_from(index).ok()?, &state_machine.name),
      state_machine.transitions.get(place)?,
    ))
  }

  /// Returns the transitions of `state_machine` out of `state` with their numbers, in the order they are evaluated.
  pub(crate) fn list_transitions<'d>(
    &'d self,
    state_machine: StateMachineId,
    state: &'d DeclaredState,
  ) -> impl Iterator<Item = (TransitionId, &'d DeclaredTransition)> {
    self
      .iter_transitions(state_machine)
      .filter(|(_, transition)| !state.is_final && transition.leaves(&state.name))
  }

  /// Creates the state machine `name` from its `definition`, or reports to `loader` why a transition waits for nothing
  /// sound.
  fn declare(
    loader: &mut DefinitionLoader,
    name: String,
    definition: StateMachineDefinition,
  ) -> Option<DeclaredStateMachine> {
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
          when,
          r#if: condition,
          to,
          priority,
          r#do: actions,
        } = transition;

        transitions.push(match TransitionTrigger::read(when) {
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
              &format!("{part}transitions.{transition_name}.when"),
              problem,
            );

            None
          }
        });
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

    Some(DeclaredStateMachine {
      fingerprint: loader.find_fingerprint::<StateMachineDefinition>(&name),
      name,
      initial,
      is_autostart,
      has_subject,
      states,
      transitions,
    })
  }

  /// Numbers the transitions, and lists them by what wakes them, changes of `facts` and `events` among it.
  fn index(&mut self, facts: &FactDefinitions, events: &EventDefinitions) {
    let mut numbers: Vec<Range<u32>> = Vec::with_capacity(self.state_machines.len());
    let mut waiting: LogicIndex<TransitionId> = LogicIndex::default();
    let mut next: u32 = 0;

    for state_machine in &self.state_machines {
      let first: u32 = next;

      for transition in &state_machine.transitions {
        let number: TransitionId = TransitionId(next);

        next += 1;

        match &transition.trigger {
          TransitionTrigger::Condition | TransitionTrigger::After(_) => {
            for read in transition
              .condition
              .iter()
              .flat_map(|it| ConditionReads::of(it).tracked)
            {
              waiting.add_read(read, number);
            }
          }
          TransitionTrigger::Changed(named) => {
            for read in WorldRead::list_facts(named, facts) {
              waiting.add_read(read, number);
            }
          }
          TransitionTrigger::Event(event) => {
            if let Some(event) = events.find(event.get_name()) {
              waiting.add_event(event, number);
            }
          }
          // The clock of its state wakes it.
          TransitionTrigger::Interval(_) => {}
        }
      }

      numbers.push(first..next);
    }

    self.numbers = numbers;
    self.waiting = waiting;
  }
}

impl Serialize for StateMachineDefinitions {
  /// Writes each state machine under its name.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_map(
      self
        .state_machines
        .iter()
        .map(|state_machine| (&state_machine.name, state_machine)),
    )
  }
}

impl StateKeySpace for StateMachineDefinitions {
  fn get_space(&self) -> &'static str {
    StateMachineId::SPACE
  }

  fn find_key(&self, index: u32) -> Option<&str> {
    self
      .state_machines
      .get(usize::try_from(index).ok()?)
      .map(|state_machine| state_machine.name.as_str())
  }

  fn find_index(&self, key: &str) -> Option<u32> {
    self
      .state_machines
      .binary_search_by(|state_machine| state_machine.name.as_str().cmp(key))
      .ok()
      .and_then(|index| u32::try_from(index).ok())
  }

  fn find_fingerprint(&self, index: u32) -> Option<u64> {
    self.state_machines.get(usize::try_from(index).ok()?)?.fingerprint
  }

  fn get_count(&self) -> u32 {
    // Ids are `u32`, so a table never holds more entries.
    u32::try_from(self.len()).unwrap_or(u32::MAX)
  }
}
