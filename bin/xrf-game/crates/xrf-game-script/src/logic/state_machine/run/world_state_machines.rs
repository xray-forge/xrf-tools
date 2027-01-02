use xrf_collections::BTreeSet;
use xrf_game_definition::DefinitionId;
use xrf_game_expression::{ExpressionFieldValue, ExpressionFields, ExpressionParameter};
use xrf_game_facts::FactId;
use xrf_game_objects::ObjectLifecycle;
use xrf_game_serialization::{StateKeyChanges, StateSerialize};

use crate::logic::quest::quest_ending::QuestEnding;
use crate::logic::quest::quest_states::QuestStates;
use crate::logic::state_machine::declared::declared_state::DeclaredState;
use crate::logic::state_machine::declared::declared_state_machine::DeclaredStateMachine;
use crate::logic::state_machine::declared::declared_transition::DeclaredTransition;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::declared::state_machine_form::StateMachineForm;
use crate::logic::state_machine::declared::state_machine_id::StateMachineId;
use crate::logic::state_machine::run::state_machine_error::StateMachineError;
use crate::logic::state_machine::run::state_machine_instance::StateMachineInstance;
use crate::logic::state_machine::run::state_machine_instance_id::StateMachineInstanceId;
use crate::logic::state_machine::run::state_machine_request::StateMachineRequest;
use crate::logic::wake::logic_moment::LogicMoment;
use crate::logic::wake::world_read::WorldRead;

/// States of the state machines a game has started, finished ones too. Saves and digests keep them.
#[derive(Clone, Debug, Default, PartialEq, StateSerialize)]
pub struct WorldStateMachines {
  /// One row a state machine and subject, sorted by both.
  rows: Vec<StateMachineInstance>,
  /// State machines that entered a state since [`Self::take_changed`], or whose subject left the game, each once and
  /// sorted. What waits for them is told on the next tick, as for facts.
  changed: Vec<StateMachineInstanceId>,
  /// States to enter on the next tick, in the order asked.
  requests: Vec<StateMachineRequest>,
  /// State machines that a load found changed, whose transitions are evaluated on the next tick.
  redefined: BTreeSet<StateMachineInstanceId>,
  /// Number of the quest started last of those with parameters, 0 before the first. None is given twice.
  last_number: u32,
}

impl WorldStateMachines {
  /// Number of quests with parameters that may run at once.
  pub const MAX_STARTED: usize = 1024;

  /// Returns the state of `id`, or `None` before it starts.
  pub fn get(&self, id: StateMachineInstanceId) -> Option<&StateMachineInstance> {
    self.find_row(id).ok().map(|index| &self.rows[index])
  }

  /// Returns the state of `state_machine` for each subject it has started for, or its only one, in subject order.
  pub fn list_instances(&self, state_machine: StateMachineId) -> &[StateMachineInstance] {
    let first: usize = self.rows.partition_point(|row| row.id.state_machine < state_machine);
    let count: usize = self.rows[first..].partition_point(|row| row.id.state_machine == state_machine);

    &self.rows[first..first + count]
  }

  /// Returns the state of each state machine that has started, in name order and then in subject order.
  pub fn iter(&self) -> impl Iterator<Item = &StateMachineInstance> {
    self.rows.iter()
  }

  /// Makes `id`, one that [`StateMachineDefinitions::find_instance`] found, enter `state` on the next tick, or its
  /// initial state without one, whatever it does now.
  ///
  /// # Errors
  ///
  /// Returns an error, with nothing changed, when it has no such state, or is a quest that has ended and `state` is not
  /// its first, or one started with parameters that does not run or would start again.
  pub fn request(
    &mut self,
    definitions: &StateMachineDefinitions,
    id: StateMachineInstanceId,
    state: Option<&str>,
  ) -> Result<(), StateMachineError> {
    let Some(state_machine) = definitions.get(id.state_machine) else {
      return Ok(());
    };
    let state: &str = state.unwrap_or(&state_machine.initial);

    if id.number.is_some() && self.get(id).is_none() {
      return Err(StateMachineError::QuestNotRunning {
        quest: id.write_name(&state_machine.name),
      });
    }

    if id.number.is_some() && state == state_machine.initial {
      return Err(StateMachineError::QuestParameters {
        quest: state_machine.name.clone(),
      });
    }

    if state_machine.find_state(state).is_none() {
      return Err(StateMachineError::UnknownState {
        form: state_machine.form,
        state_machine: state_machine.name.clone(),
        state: String::from(state),
        states: state_machine.states.iter().map(|state| state.name.clone()).collect(),
      });
    }

    if self.is_kept_ended(definitions, id, state)
      && let Some(row) = self.get(id)
    {
      return Err(StateMachineError::QuestEnded {
        quest: state_machine.name.clone(),
        ending: row.state.clone(),
      });
    }

    self.push_request(id, state, None);

    Ok(())
  }

  /// Returns whether `id` is a quest that has ended, which `state` would take out of its ending. Its first state may: a
  /// developer sets a quest back so.
  pub(crate) fn is_kept_ended(
    &self,
    definitions: &StateMachineDefinitions,
    id: StateMachineInstanceId,
    state: &str,
  ) -> bool {
    definitions
      .get(id.state_machine)
      .is_some_and(|declared| declared.form == StateMachineForm::Quest && declared.initial != state)
      && self
        .find_declared(definitions, id)
        .is_some_and(|(_, state)| state.is_final)
  }

  /// Makes `id` start on the next tick, unless it runs, or is to start already.
  pub(crate) fn start(&mut self, definitions: &StateMachineDefinitions, id: StateMachineInstanceId) {
    let Some(state_machine) = definitions.get(id.state_machine) else {
      return;
    };
    let is_running: bool = self
      .find_declared(definitions, id)
      .is_some_and(|(_, state)| !state.is_final);

    if !is_running && !self.requests.iter().any(|request| request.id == id) {
      self.requests.push(StateMachineRequest {
        id,
        state: state_machine.initial.clone(),
        start: None,
      });
    }
  }

  /// Asks for the start of each state machine of `definitions` that starts with the game and has not.
  pub(crate) fn start_all(&mut self, definitions: &StateMachineDefinitions) {
    for (state_machine, _) in definitions
      .iter()
      .filter(|(_, state_machine)| state_machine.is_autostart)
    {
      let id: StateMachineInstanceId = StateMachineInstanceId {
        state_machine,
        subject: None,
        number: None,
      };

      if self.get(id).is_none() {
        self.start(definitions, id);
      }
    }
  }

  /// Returns the row of `id` with its state as `definitions` declare it.
  pub(crate) fn find_declared<'s>(
    &'s self,
    definitions: &'s StateMachineDefinitions,
    id: StateMachineInstanceId,
  ) -> Option<(&'s StateMachineInstance, &'s DeclaredState)> {
    let row: &StateMachineInstance = self.get(id)?;

    Some((row, definitions.get(id.state_machine)?.find_state(&row.state)?))
  }

  /// Returns the number of the next quest that starts with parameters, or `None` while as many run as may.
  pub(crate) fn find_next_number(&self) -> Option<u32> {
    let running: usize = self
      .rows
      .iter()
      .filter(|row| row.id.number.is_some() && QuestEnding::find(&row.state).is_none())
      .count();

    (running < Self::MAX_STARTED)
      .then(|| self.last_number.checked_add(1))
      .flatten()
  }

  /// Starts `id`, a quest of the next number, with `values` at `tick`: it takes `start` on the next tick.
  pub(crate) fn start_quest(
    &mut self,
    id: StateMachineInstanceId,
    values: ExpressionFields,
    start: &DeclaredTransition,
    tick: u64,
  ) {
    self.last_number = id.number.unwrap_or(self.last_number);
    self.insert(StateMachineInstance {
      id,
      state: String::from(QuestStates::WAITING),
      entered: tick,
      // Nothing waits by the clock in this state, which it leaves on the next tick.
      entered_game_time: 0,
      started: tick,
      started_game_time: 0,
      done_objectives: BTreeSet::new(),
      values,
    });
    self.push_request(id, &start.to, Some(start.name.clone()));
  }

  /// Returns how many of `quest` run now. One started with parameters does from its start, and another from when it
  /// leaves the state it waits in.
  pub(crate) fn count_running(&self, quest: StateMachineId) -> u32 {
    let running: usize = self
      .list_instances(quest)
      .iter()
      .filter(|row| {
        QuestEnding::find(&row.state).is_none() && (row.id.number.is_some() || row.state != QuestStates::WAITING)
      })
      .count();

    u32::try_from(running).unwrap_or(u32::MAX)
  }

  /// Ends `id` and keeps nothing of it.
  pub(crate) fn remove(&mut self, id: StateMachineInstanceId) {
    if let Ok(index) = self.find_row(id) {
      self.rows.remove(index);
      self.note_change(id);
    }

    self.requests.retain(|request| request.id != id);
    self.redefined.remove(&id);
  }

  /// Puts `id` in `state` at `now`.
  pub(crate) fn enter(&mut self, id: StateMachineInstanceId, state: &str, now: LogicMoment) {
    let former: Option<&StateMachineInstance> = self.get(id);
    let values: ExpressionFields = former.map(|row| row.values.clone()).unwrap_or_default();
    let (started, started_game_time): (u64, u64) = former
      .filter(|row| row.state != QuestStates::WAITING)
      .map_or((now.tick, now.game_time), |row| (row.started, row.started_game_time));

    self.insert(StateMachineInstance {
      id,
      state: String::from(state),
      entered: now.tick,
      entered_game_time: now.game_time,
      started,
      started_game_time,
      done_objectives: BTreeSet::new(),
      values,
    });
  }

  /// Marks `objective` of the state that `id` is in as done.
  pub(crate) fn complete(&mut self, id: StateMachineInstanceId, objective: &str) {
    if let Ok(index) = self.find_row(id) {
      self.rows[index].done_objectives.insert(String::from(objective));
    }
  }

  /// Ends the state machines of the subjects that `lifecycle` released. What asks for their state is told, as when they
  /// enter one. A quest of `definitions` that was started with a released object goes on without it if it may, and is
  /// else cancelled on the next tick.
  pub fn forget(&mut self, definitions: &StateMachineDefinitions, lifecycle: &ObjectLifecycle) {
    if lifecycle.get_released().is_empty() {
      return;
    }

    self.forget_values(definitions, lifecycle);

    let is_gone = |id: StateMachineInstanceId| id.subject.is_some_and(|subject| lifecycle.is_released(subject));
    let gone: Vec<StateMachineInstanceId> = self.rows.iter().map(|row| row.id).filter(|id| is_gone(*id)).collect();

    self.rows.retain(|row| !is_gone(row.id));
    self.requests.retain(|request| !is_gone(request.id));
    self.redefined.retain(|id| !is_gone(*id));

    for id in gone {
      self.note_change(id);
    }
  }

  /// Takes the objects that `lifecycle` released from the values of the quests started with them.
  fn forget_values(&mut self, definitions: &StateMachineDefinitions, lifecycle: &ObjectLifecycle) {
    let is_gone = |value: &ExpressionFieldValue| matches!(value, ExpressionFieldValue::Object(object) if lifecycle.is_released(*object));
    let mut cancelled: Vec<StateMachineInstanceId> = Vec::new();

    for row in &mut self.rows {
      if !row.values.iter().any(|entry| is_gone(&entry.value)) {
        continue;
      }

      let parameters: &[ExpressionParameter] = definitions
        .get(row.id.state_machine)
        .and_then(|quest| quest.template.as_ref())
        .map_or(&[], |template| &template.parameters);
      // A parameter that the definition no longer has is not needed either.
      let is_needed = |text: &str| {
        parameters
          .iter()
          .any(|parameter| &*parameter.text == text && !parameter.is_optional)
      };

      if row
        .values
        .iter()
        .any(|entry| is_gone(&entry.value) && is_needed(&entry.field))
      {
        cancelled.push(row.id);
      } else {
        row.values = row
          .values
          .iter()
          .filter(|entry| !is_gone(&entry.value))
          .cloned()
          .collect();
        self.redefined.insert(row.id);
      }
    }

    for id in cancelled {
      self.push_request(id, QuestEnding::Cancelled.get_state(), None);
    }
  }

  /// Takes the state machines that entered a state since the last call, or whose subject left the game, sorted.
  pub(crate) fn take_changed(&mut self) -> Vec<StateMachineInstanceId> {
    std::mem::take(&mut self.changed)
  }

  /// Takes the state machines that a load found changed.
  pub(crate) fn take_redefined(&mut self) -> BTreeSet<StateMachineInstanceId> {
    std::mem::take(&mut self.redefined)
  }

  /// Takes the states asked for since the last call.
  pub(crate) fn take_requests(&mut self) -> Vec<StateMachineRequest> {
    std::mem::take(&mut self.requests)
  }

  /// Fits the state machines of a save to `definitions`: moves each quest whose state is gone to the one its definition
  /// names for it, or cancels it, and runs no action of either. Drops each other whose state is gone, which then starts
  /// again if it starts with the game, and each that ran for a subject and no longer does, or the other way round.
  /// Returns a line for each. An objective that a quest no longer has is forgotten.
  ///
  /// The transitions of those that `changes` tells of, or that read one of `facts`, whose declaration changed, are
  /// evaluated on the next tick, a time that has passed by the new definition included.
  pub fn reconcile(
    &mut self,
    definitions: &StateMachineDefinitions,
    facts: &[FactId],
    changes: &StateKeyChanges,
  ) -> Vec<String> {
    let mut dropped: Vec<String> = self.move_lost_quests(definitions);
    let mut has_state = |id: StateMachineInstanceId, state: &str| -> bool {
      // A load names saved state machines by the game's definitions, so each is declared.
      let Some(declared) = definitions.get(id.state_machine) else {
        return false;
      };
      let problem: String = match (declared.has_subject, id.subject) {
        _ if declared.template.is_some() && id.number.is_none() => String::from("it has parameters now"),
        _ if declared.template.is_none() && id.number.is_some() => String::from("it has no parameters any more"),
        (true, None) => String::from("it runs for a subject now"),
        (false, Some(subject)) => format!("it runs for no subject any more, and ran for {subject}"),
        _ if declared.find_state(state).is_none() => format!("it has no state '{state}' any more"),
        _ => return true,
      };

      let kind: &str = match declared.form {
        StateMachineForm::StateMachine => "State machine",
        StateMachineForm::Quest => "Quest",
      };

      dropped.push(format!(
        "{kind} '{}' is not started: {problem}",
        id.write_name(&declared.name)
      ));

      false
    };

    self.rows.retain(|row| has_state(row.id, &row.state));
    self.requests.retain(|request| has_state(request.id, &request.state));

    // One with parameters is over once it is in an ending, and is nothing when what should start it is gone.
    let is_starting = |id: StateMachineInstanceId| self.requests.iter().any(|request| request.id == id);

    self.rows.retain(|row| {
      row.id.number.is_none()
        || if row.state == QuestStates::WAITING {
          is_starting(row.id)
        } else {
          QuestEnding::find(&row.state).is_none()
        }
    });

    for row in &mut self.rows {
      // An older save does not tell when a quest started. Its state was entered no earlier, so a deadline that its
      // definition has now gives it all of its time from there.
      if (row.started, row.started_game_time) == (0, 0) {
        row.started = row.entered;
        row.started_game_time = row.entered_game_time;
      }

      if let Some(state) = definitions
        .get(row.id.state_machine)
        .and_then(|declared| declared.find_state(&row.state))
      {
        row
          .done_objectives
          .retain(|done| state.objectives.iter().any(|objective| objective.name == *done));
      }
    }

    let redefined: Vec<StateMachineInstanceId> = changes
      .iter(StateMachineId::SPACE)
      .filter_map(|name| definitions.find(name))
      .chain(
        facts
          .iter()
          .flat_map(|fact| definitions.list_by_read(&WorldRead::Fact(fact.get_number())))
          .filter_map(|number| Some(definitions.find_transition(*number)?.0)),
      )
      .flat_map(|state_machine| self.list_instances(state_machine))
      .map(|row| row.id)
      .collect();

    self.redefined.extend(redefined);

    dropped
  }

  /// Puts each quest whose state is gone in the one its definition names for it, or else in `cancelled`. A state asked
  /// for that is gone is replaced so too, or else not entered. Returns a line for each that is not moved as told.
  fn move_lost_quests(&mut self, definitions: &StateMachineDefinitions) -> Vec<String> {
    let find_later = |id: StateMachineInstanceId, state: &str| -> Option<(String, Option<&str>)> {
      let declared: &DeclaredStateMachine = definitions.get(id.state_machine)?;

      // One that ran for a subject was no quest then, and is dropped as such.
      if id.subject.is_some() || declared.find_state(state).is_some() {
        return None;
      }

      (declared.form == StateMachineForm::Quest).then(|| {
        (
          id.write_name(&declared.name),
          declared.former.get(state).map(String::as_str),
        )
      })
    };
    let mut told: Vec<String> = Vec::new();
    let mut moved: Vec<StateMachineInstanceId> = Vec::new();

    for row in &mut self.rows {
      if let Some((quest, later)) = find_later(row.id, &row.state) {
        if later.is_none() {
          told.push(format!(
            "Quest '{quest}' is cancelled: it has no state '{}' any more",
            row.state
          ));
        }

        row.state = String::from(later.unwrap_or(QuestEnding::Cancelled.get_state()));
        moved.push(row.id);
      }
    }

    self
      .requests
      .retain_mut(|request| match find_later(request.id, &request.state) {
        None => true,
        Some((_, Some(later))) => {
          request.state = String::from(later);

          true
        }
        Some((quest, None)) => {
          told.push(format!(
            "Quest '{quest}' does not enter '{}', a state it no longer has",
            request.state
          ));

          false
        }
      });

    for id in moved {
      self.note_change(id);
      self.redefined.insert(id);
    }

    told
  }

  /// Puts `row` in its place, in place of the one it may have.
  fn insert(&mut self, row: StateMachineInstance) {
    let id: StateMachineInstanceId = row.id;

    match self.find_row(id) {
      Ok(index) => self.rows[index] = row,
      Err(index) => self.rows.insert(index, row),
    }

    self.note_change(id);
  }

  /// Has `id` enter `state` on the next tick, in place of what was asked before.
  fn push_request(&mut self, id: StateMachineInstanceId, state: &str, start: Option<String>) {
    self.requests.retain(|request| request.id != id);
    self.requests.push(StateMachineRequest {
      id,
      state: String::from(state),
      start,
    });
  }

  fn note_change(&mut self, id: StateMachineInstanceId) {
    if let Err(index) = self.changed.binary_search(&id) {
      self.changed.insert(index, id);
    }
  }

  /// Returns the index of the row of `id`, or the index it would take.
  fn find_row(&self, id: StateMachineInstanceId) -> Result<usize, usize> {
    self.rows.binary_search_by_key(&id, |row| row.id)
  }
}
