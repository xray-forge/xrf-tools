use std::ops::Range;

use serde::{Serialize, Serializer};
use xrf_collections::BTreeMap;
use xrf_game_definition::{DefinitionFieldIssue, DefinitionLoader, DefinitionTable};
use xrf_game_expression::{Condition, ExpressionParameter, ExpressionScope};
use xrf_game_facts::FactDefinitions;
use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateKeySpace;
use xrf_text::EditDistance;

use crate::event::declaration::event_definitions::EventDefinitions;
use crate::event::declaration::event_id::EventId;
use crate::function::action::game_action_call::GameActionCall;
use crate::function::expression::game_expression_functions::GameExpressionFunctions;
use crate::function::world::in_state_condition::InStateCondition;
use crate::function::world::start_quest_action::StartQuestAction;
use crate::logic::condition::condition_reads::ConditionReads;
use crate::logic::condition::state_read::StateRead;
use crate::logic::quest::quest_states::QuestStates;
use crate::logic::quest::quest_template::QuestTemplate;
use crate::logic::quest::written::quest_definition::QuestDefinition;
use crate::logic::state_machine::declared::declared_state_machine::DeclaredStateMachine;
use crate::logic::state_machine::declared::declared_transition::DeclaredTransition;
use crate::logic::state_machine::declared::state_machine_checks::StateMachineChecks;
use crate::logic::state_machine::declared::state_machine_entry::StateMachineEntry;
use crate::logic::state_machine::declared::state_machine_form::StateMachineForm;
use crate::logic::state_machine::declared::state_machine_id::StateMachineId;
use crate::logic::state_machine::declared::transition_id::TransitionId;
use crate::logic::state_machine::declared::transition_trigger::TransitionTrigger;
use crate::logic::state_machine::run::state_machine_error::StateMachineError;
use crate::logic::state_machine::run::state_machine_instance_id::StateMachineInstanceId;
use crate::logic::state_machine::written::state_machine_definition::StateMachineDefinition;
use crate::logic::wake::logic_index::LogicIndex;
use crate::logic::wake::world_read::WorldRead;

/// State machines of a game, quests among them, in name order, with the transitions that each trigger wakes. They are
/// read once at its start and never saved or digested; `WorldStateMachines` keeps the state of each.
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
  /// Reads every state machine and quest of `loader`, whose conditions and actions name `facts`, `events` and the
  /// native functions. Read them after both.
  ///
  /// It is a failure for one to name a state that is not there, or to have a transition that would never be evaluated,
  /// and for a quest to share its name with a state machine.
  pub fn read(loader: &mut DefinitionLoader, facts: &FactDefinitions, events: &EventDefinitions) -> Self {
    let functions: GameExpressionFunctions<'_> = GameExpressionFunctions::new(facts.get_definition_names());
    let scope: ExpressionScope<'_> = ExpressionScope {
      functions: Some(&functions),
      events: Some(events),
      // Whether it runs for one is known once it is read, and checked then.
      has_subject: true,
      ..ExpressionScope::of_facts(facts)
    };
    let mut declared: Self = Self::default();

    for (name, state_machine) in Self::read_each(loader, scope, facts) {
      if StateMachineChecks::new(&state_machine, events).check(loader) {
        declared.state_machines.push(name, state_machine);
      }
    }

    declared
      .state_machines
      .read_fingerprints::<StateMachineDefinition>(loader);
    declared.state_machines.read_fingerprints::<QuestDefinition>(loader);
    declared.index(facts, events);

    for (_, state_machine) in declared.iter() {
      let conditions = state_machine.transitions.iter().filter_map(|it| it.condition.as_ref());

      for problem in declared
        .list_read_problems(conditions)
        .into_iter()
        .chain(declared.list_start_problems(state_machine.list_actions(), scope))
      {
        state_machine
          .form
          .push_definition_failure(loader, &state_machine.name, problem);
      }
    }

    declared
  }

  /// Reads each state machine and quest of `loader` by its name.
  fn read_each(
    loader: &mut DefinitionLoader,
    scope: ExpressionScope<'_>,
    facts: &FactDefinitions,
  ) -> BTreeMap<String, DeclaredStateMachine> {
    let mut read: BTreeMap<String, DeclaredStateMachine> = BTreeMap::new();

    for (name, definition) in loader.read_in::<StateMachineDefinition>(scope) {
      let mut failures: Vec<(String, String)> = Vec::new();

      if let Some(state_machine) =
        DeclaredStateMachine::new(&mut failures, name.clone(), StateMachineForm::StateMachine, definition)
      {
        read.insert(name.clone(), state_machine);
      }

      for (path, problem) in failures {
        StateMachineForm::StateMachine.push_failure(loader, &name, &path, problem);
      }
    }

    let scope: ExpressionScope<'_> = ExpressionScope {
      has_subject: false,
      ..scope
    };

    let names: Vec<String> = loader.list_names::<QuestDefinition>().map(String::from).collect();
    let mut templates: BTreeMap<String, QuestTemplate> = names
      .into_iter()
      .filter_map(|name| Some((name.clone(), QuestTemplate::find(loader, &name)?)))
      .collect();
    let quests: BTreeMap<String, QuestDefinition> = loader.read_each_in(|name| ExpressionScope {
      parameters: templates.get(name).map_or(&[], |template| &template.parameters),
      ..scope
    });

    for (name, definition) in quests {
      if loader.list_names::<StateMachineDefinition>().any(|other| other == name) {
        StateMachineForm::Quest.push_definition_failure(
          loader,
          &name,
          "shares its name with a state machine, and conditions ask for the state of either by name",
        );

        continue;
      }

      let template: Option<QuestTemplate> = templates.remove(&name);
      let parameters: Vec<ExpressionParameter> = template
        .as_ref()
        .map(|template| template.parameters.clone())
        .unwrap_or_default();
      let scope: ExpressionScope<'_> = ExpressionScope {
        parameters: &parameters,
        ..scope
      };
      let failures: Vec<(String, String)> = match QuestStates::create_quest(&name, definition, scope, facts, template) {
        Ok(quest) => {
          let problems: Vec<(String, String)> = quest.template.as_ref().map_or_else(Vec::new, |template| {
            template.list_problems(&quest, |kind| loader.get_kinds().contains(kind))
          });

          read.insert(name.clone(), quest);

          problems
        }
        Err(issues) => issues
          .into_iter()
          .map(|DefinitionFieldIssue { path, message }| (path, message))
          .collect(),
      };

      for (path, problem) in failures {
        StateMachineForm::Quest.push_failure(loader, &name, &path, problem);
      }
    }

    read
  }

  /// Returns the state machine `state_machine`, or `None` for an id of other definitions.
  pub fn get(&self, state_machine: StateMachineId) -> Option<&DeclaredStateMachine> {
    self.state_machines.get(state_machine)
  }

  /// Returns the id of the state machine `name`.
  pub fn find(&self, name: &str) -> Option<StateMachineId> {
    self.state_machines.find(name)
  }

  /// Returns the state machine `name` with its id.
  ///
  /// # Errors
  ///
  /// Returns an error when no definition declares it.
  pub fn find_declared(&self, name: &str) -> Result<(StateMachineId, &DeclaredStateMachine), StateMachineError> {
    self
      .find(name)
      .and_then(|id| Some((id, self.get(id)?)))
      .ok_or_else(|| StateMachineError::Undeclared {
        state_machine: String::from(name),
        closest: self.find_closest(name).map(String::from),
      })
  }

  /// Returns the id of the state machine `text` as it runs for `subject`, if it runs for one. A quest started with
  /// parameters is named with its number, as in `bring_item#12`, whether it runs or not.
  ///
  /// # Errors
  ///
  /// Returns an error when no definition declares it, or it runs for a subject and has none, or the other way round,
  /// and for a quest with parameters that is named without its number.
  pub fn find_instance(
    &self,
    text: &str,
    subject: Option<ObjectId>,
  ) -> Result<StateMachineInstanceId, StateMachineError> {
    let (name, number): (&str, Option<u32>) = StateMachineInstanceId::split_name(text);
    let (state_machine, declared): (StateMachineId, &DeclaredStateMachine) = self.find_declared(name)?;

    match (declared.has_subject, subject) {
      _ if declared.template.is_some() && number.is_none() => Err(StateMachineError::QuestParameters {
        quest: String::from(name),
      }),
      _ if declared.template.is_none() && number.is_some() => Err(StateMachineError::QuestNotRunning {
        quest: String::from(text),
      }),
      (true, None) => Err(StateMachineError::MissingSubject {
        state_machine: String::from(name),
      }),
      (false, Some(_)) => Err(StateMachineError::UnexpectedSubject {
        form: declared.form,
        state_machine: String::from(name),
      }),
      _ => Ok(StateMachineInstanceId {
        state_machine,
        subject,
        number,
      }),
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

  /// Returns the condition of each transition that has one, with its state machine.
  pub fn list_conditions(&self) -> impl Iterator<Item = (&DeclaredStateMachine, &Condition)> {
    self.iter().flat_map(|(_, state_machine)| {
      state_machine
        .transitions
        .iter()
        .filter_map(move |transition| Some((state_machine, transition.condition.as_ref()?)))
    })
  }

  /// Returns every action of a state or a transition, with its state machine.
  pub fn list_actions(&self) -> impl Iterator<Item = (&DeclaredStateMachine, &GameActionCall)> {
    self
      .iter()
      .flat_map(|(_, state_machine)| state_machine.list_actions().map(move |action| (state_machine, action)))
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

  /// Returns the reasons that `conditions` ask for states which the state machines they name do not have, leave out the
  /// subject of one that runs for it, or ask for the one state of a quest that may run many times.
  pub(crate) fn list_read_problems<'c>(&self, conditions: impl Iterator<Item = &'c Condition>) -> Vec<String> {
    let conditions: Vec<&Condition> = conditions.collect();
    let ended = conditions
      .iter()
      .flat_map(|condition| ConditionReads::list_ended(condition))
      .filter_map(|quest| self.find_many_problem(quest));

    conditions
      .iter()
      .flat_map(|condition| ConditionReads::list_states(condition))
      .filter_map(|StateRead { condition, has_subject }| {
        let InStateCondition { state_machine, state } = condition;
        // A state machine that is not declared, or not read, is reported by itself.
        let state_machine: &DeclaredStateMachine = self.get(self.find(state_machine.get_name())?)?;

        if let Some(problem) = self.find_many_problem(&state_machine.name) {
          return Some(problem);
        }

        if state_machine.has_subject != has_subject {
          let name: &str = &state_machine.name;

          return Some(if has_subject {
            format!(
              "asks for the state of '{name}' for an object, and it runs for none: write in_state({name}, {state})"
            )
          } else {
            format!(
              "asks for the state of '{name}', which runs for a subject: name the object first, as in \
               in_state(fact.<name>, {name}, {state})"
            )
          });
        }

        Self::describe_missing_state(state_machine, state).map(|problem| format!("asks for {problem}"))
      })
      .chain(ended)
      .collect()
  }

  /// Returns the reason that the quest `name` has no one state to ask for or to enter: it has parameters, and may run
  /// many times at once.
  fn find_many_problem(&self, name: &str) -> Option<String> {
    self.get(self.find(name)?)?.template.as_ref().map(|_| {
      format!(
        "names '{name}', which has parameters and may run many times at once: 'start_quest' starts one, and \
         'quest_count' counts those that run"
      )
    })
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
  /// object, and no other does, and none enters a state it does not have. None starts a quest without parameters, which
  /// its own `starts` do, and one that starts another gives the values it asks for, read in `scope`.
  pub(crate) fn list_start_problems<'a>(
    &self,
    actions: impl IntoIterator<Item = &'a GameActionCall>,
    scope: ExpressionScope<'_>,
  ) -> Vec<String> {
    actions
      .into_iter()
      .filter_map(|action| {
        if let Some(StartQuestAction { quest, values }) = action.get_started_quest() {
          let quest: &DeclaredStateMachine = self.get(self.find(quest.get_name())?)?;

          return match &quest.template {
            Some(template) => template.find_call_problem(&quest.name, &values.0, scope),
            None => Some(format!(
              "starts the quest '{}', which has no parameters: its own 'starts' do",
              quest.name
            )),
          };
        }

        let entry: &StateMachineEntry = action.get_entry()?;
        let state_machine: &DeclaredStateMachine = self.get(self.find(&entry.state_machine)?)?;
        let name: &str = &state_machine.name;

        if let Some(problem) = self.find_many_problem(name) {
          return Some(problem);
        }

        if state_machine.form == StateMachineForm::Quest
          && entry.state.as_deref().unwrap_or(QuestStates::WAITING) == QuestStates::WAITING
        {
          return Some(format!(
            "starts the quest '{name}', which only its own 'starts' do: add one there"
          ));
        }

        match (state_machine.has_subject, action.has_object()) {
          (true, false) => Some(format!(
            "names '{name}', which runs for a subject: write the 'object' it runs for"
          )),
          (false, true) => Some(format!(
            "names '{name}' for an object, and it runs for none: leave 'object' out"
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

        if state_machine.is_asked_once(transition) {
          continue;
        }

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
          // The clock of its state or its quest wakes it.
          TransitionTrigger::Interval(_) | TransitionTrigger::Deadline(_) | TransitionTrigger::Objectives => {}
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
