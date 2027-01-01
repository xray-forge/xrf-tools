use std::cmp::Reverse;
use std::ops::Range;

use serde::{Serialize, Serializer};
use xrf_collections::{BTreeSet, OrderedMap};
use xrf_game_definition::{DefinitionLoader, DefinitionTable};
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
use crate::logic::state_machine::declared::state_machine_entry::StateMachineEntry;
use crate::logic::state_machine::declared::state_machine_id::StateMachineId;
use crate::logic::state_machine::declared::state_machine_warnings::StateMachineWarnings;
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
  /// State machines, in name order.
  state_machines: DefinitionTable<StateMachineId, DeclaredStateMachine>,
  /// Numbers of each state machine's transitions.
  numbers: Vec<Range<u32>>,
  waiting: LogicIndex<TransitionId>,
  /// Transitions that wait for a change that concerns their subject.
  waiting_for_subject: LogicIndex<TransitionId>,
}

impl StateMachineDefinitions {
  /// Reads every state machine of `loader`, whose conditions and actions name `facts`, `events` and the native
  /// functions. Read them after both.
  ///
  /// It is a failure for one to name a state that is not there, or to have a transition that would never be evaluated.
  pub fn read(loader: &mut DefinitionLoader, facts: &FactDefinitions, events: &EventDefinitions) -> Self {
    let functions: GameExpressionFunctions<'_> = GameExpressionFunctions::new(facts.get_definition_names());
    let scope: ExpressionScope<'_> = ExpressionScope {
      facts,
      functions: Some(&functions),
      // Each transition is then held to the roles of the event it waits for.
      roles: events.get_roles(),
      objects: None,
    };
    let mut declared: Self = Self::default();

    for (name, definition) in loader.read_in::<StateMachineDefinition>(scope) {
      if let Some(state_machine) = Self::declare(loader, name, definition)
        && StateMachineChecks::new(&state_machine, events).check(loader)
      {
        declared.state_machines.push(state_machine.name.clone(), state_machine);
      }
    }

    declared
      .state_machines
      .read_fingerprints::<StateMachineDefinition>(loader);
    declared.index(facts, events);

    for (_, state_machine) in declared.iter() {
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

  /// Warns of each state machine that nothing starts, each state nothing leads to, and each that nothing leaves without
  /// being final. The actions of `rules` and of every state machine count, so it is skipped after a failure: what was
  /// refused may be what starts one or enters a state.
  pub fn check_graphs(&self, loader: &mut DefinitionLoader, rules: &RuleDefinitions) {
    if loader.has_failures() {
      return;
    }

    self.warn_not_started(loader, rules);

    let entries: Vec<&StateMachineEntry> = rules
      .iter()
      .flat_map(|(_, rule)| &rule.actions)
      .chain(self.iter().flat_map(|(_, state_machine)| state_machine.list_actions()))
      .filter_map(GameActionCall::get_entry)
      .collect();

    for (_, state_machine) in self.iter() {
      StateMachineWarnings {
        state_machine,
        entered: entries
          .iter()
          .filter(|entry| entry.state_machine == state_machine.name)
          .filter_map(|entry| entry.state.as_deref())
          .collect(),
      }
      .report(loader);
    }
  }

  /// Warns of each state machine that nothing starts: not the game's start, an action of `rules`, nor a state machine
  /// that one of them starts.
  fn warn_not_started(&self, loader: &mut DefinitionLoader, rules: &RuleDefinitions) {
    let mut started: BTreeSet<&str> = BTreeSet::new();
    let mut open: Vec<&str> = self
      .iter()
      .filter(|(_, state_machine)| state_machine.is_autostart)
      .map(|(_, state_machine)| state_machine.name.as_str())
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

    for (_, state_machine) in self.iter() {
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
    self.state_machines.get(state_machine)
  }

  /// Returns the id of the state machine `name`.
  pub fn find(&self, name: &str) -> Option<StateMachineId> {
    self.state_machines.find(name)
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
    self.state_machines.find_closest(name)
  }

  /// Returns every state machine by its id, in name order.
  pub fn iter(&self) -> impl Iterator<Item = (StateMachineId, &DeclaredStateMachine)> {
    self.state_machines.iter()
  }

  /// Returns the condition of each transition that has one, with the name of its state machine.
  pub fn list_conditions(&self) -> impl Iterator<Item = (&str, &Condition)> {
    self.iter().flat_map(|(_, state_machine)| {
      state_machine
        .transitions
        .iter()
        .filter_map(|transition| Some((state_machine.name.as_str(), transition.condition.as_ref()?)))
    })
  }

  /// Returns every action of a state or a transition, with the name of its state machine.
  pub fn list_actions(&self) -> impl Iterator<Item = (&str, &GameActionCall)> {
    self.iter().flat_map(|(_, state_machine)| {
      state_machine
        .list_actions()
        .map(|action| (state_machine.name.as_str(), action))
    })
  }

  /// Returns the key space by which a save names state machines.
  pub fn get_key_space(&self) -> &dyn StateKeySpace {
    &self.state_machines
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

        Self::describe_missing_state(state_machine, state).map(|problem| format!("asks for {problem}"))
      })
      .collect()
  }

  /// Returns the words for a `state` that `state_machine` does not have, with the closest one, or `None` if it has it.
  fn describe_missing_state(state_machine: &DeclaredStateMachine, state: &str) -> Option<String> {
    if state_machine.find_state(state).is_some() {
      return None;
    }

    let name: &str = &state_machine.name;
    let states = state_machine.states.iter().map(|state| state.name.as_str());

    Some(match EditDistance::find_closest(state, states) {
      Some(closest) => format!("the state '{state}', which '{name}' does not have; did you mean '{closest}'?"),
      None => format!("the state '{state}', which '{name}' does not have"),
    })
  }

  /// Returns the reasons that `actions` cannot start the state machines they name: one that runs for a subject takes an
  /// entity, and no other does, and none enters a state it does not have.
  pub(crate) fn list_start_problems<'a>(&self, actions: impl IntoIterator<Item = &'a GameActionCall>) -> Vec<String> {
    actions
      .into_iter()
      .filter_map(|action| {
        let entry: &StateMachineEntry = action.get_entry()?;
        let state_machine: &DeclaredStateMachine = self.get(self.find(&entry.state_machine)?)?;
        let name: &str = &state_machine.name;

        match (state_machine.has_subject, action.has_entity()) {
          (true, false) => Some(format!(
            "names '{name}', which runs for a subject: write the 'entity' it runs for"
          )),
          (false, true) => Some(format!(
            "names '{name}' for an entity, and it runs for none: leave 'entity' out"
          )),
          _ => Self::describe_missing_state(state_machine, entry.state.as_deref()?)
            .map(|problem| format!("enters {problem}")),
        }
      })
      .collect()
  }

  /// Returns the transitions that any change of `read` wakes, for every subject, those of state machines in another
  /// state too.
  pub(crate) fn list_by_read(&self, read: &WorldRead) -> &[TransitionId] {
    self.waiting.list_by_read(read)
  }

  /// Returns the transitions that a change of `read` wakes for the subject it concerns alone, those of state machines
  /// in another state too.
  pub(crate) fn list_by_read_of_subject(&self, read: &WorldRead) -> &[TransitionId] {
    self.waiting_for_subject.list_by_read(read)
  }

  /// Returns the transitions that `event` wakes, those of state machines in another state too.
  pub(crate) fn list_by_event(&self, event: EventId) -> &[TransitionId] {
    self.waiting.list_by_event(event)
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
    let state_machine: StateMachineId = self.state_machines.get_id(u32::try_from(index).ok()?)?;
    let place: usize = usize::try_from(number.0.checked_sub(self.numbers.get(index)?.start)?).ok()?;

    Some((state_machine, self.get(state_machine)?.transitions.get(place)?))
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
    let mut waiting_for_subject: LogicIndex<TransitionId> = LogicIndex::default();
    let mut next: u32 = 0;

    for (_, state_machine) in self.iter() {
      let first: u32 = next;

      for transition in &state_machine.transitions {
        let number: TransitionId = TransitionId(next);

        next += 1;

        match &transition.trigger {
          TransitionTrigger::Condition | TransitionTrigger::After(_) => {
            let reads: ConditionReads = transition
              .condition
              .as_ref()
              .map(ConditionReads::of)
              .unwrap_or_default();

            for read in reads.tracked {
              if reads.of_subject.contains(&read) {
                waiting_for_subject.add_read(read, number);
              } else {
                waiting.add_read(read, number);
              }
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
    self.waiting_for_subject = waiting_for_subject;
  }
}

impl Serialize for StateMachineDefinitions {
  /// Writes each state machine under its name.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    self.state_machines.serialize(serializer)
  }
}
