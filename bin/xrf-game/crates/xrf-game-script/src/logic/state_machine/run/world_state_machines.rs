use xrf_collections::BTreeSet;
use xrf_game_definition::DefinitionId;
use xrf_game_facts::FactId;
use xrf_game_objects::ObjectLifecycle;
use xrf_game_serialization::{StateKeyChanges, StateSerialize};

use crate::logic::state_machine::declared::declared_state::DeclaredState;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::declared::state_machine_id::StateMachineId;
use crate::logic::state_machine::run::state_machine_error::StateMachineError;
use crate::logic::state_machine::run::state_machine_instance::StateMachineInstance;
use crate::logic::state_machine::run::state_machine_instance_id::StateMachineInstanceId;
use crate::logic::state_machine::run::state_machine_request::StateMachineRequest;
use crate::logic::wake::world_read::WorldRead;

/// States of the state machines a game has started, finished ones too. Saves and digests keep them.
#[derive(Clone, Debug, Default, Eq, PartialEq, StateSerialize)]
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
}

impl WorldStateMachines {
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
  /// Returns an error, with nothing changed, when it has no such state.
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

    if state_machine.find_state(state).is_none() {
      return Err(StateMachineError::UnknownState {
        state_machine: state_machine.name.clone(),
        state: String::from(state),
        states: state_machine.states.iter().map(|state| state.name.clone()).collect(),
      });
    }

    self.requests.retain(|request| request.id != id);
    self.requests.push(StateMachineRequest {
      id,
      state: String::from(state),
    });

    Ok(())
  }

  /// Makes `id` start on the next tick.
  ///
  /// # Errors
  ///
  /// Returns an error, with nothing changed, when it runs, or is to start already.
  pub(crate) fn start(
    &mut self,
    definitions: &StateMachineDefinitions,
    id: StateMachineInstanceId,
  ) -> Result<(), StateMachineError> {
    let is_running: bool = self
      .find_declared(definitions, id)
      .is_some_and(|(_, state)| !state.is_final);

    if is_running || self.requests.iter().any(|request| request.id == id) {
      return Err(StateMachineError::AlreadyRunning {
        state_machine: definitions
          .get(id.state_machine)
          .map(|state_machine| state_machine.name.clone())
          .unwrap_or_default(),
      });
    }

    self.request(definitions, id, None)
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
      };

      if self.get(id).is_none() {
        // One asked for already starts by that request.
        let _ = self.start(definitions, id);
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

  /// Puts `id` in `state` at `tick`.
  pub(crate) fn enter(&mut self, id: StateMachineInstanceId, state: &str, tick: u64) {
    let row: StateMachineInstance = StateMachineInstance {
      id,
      state: String::from(state),
      entered: tick,
    };

    match self.find_row(id) {
      Ok(index) => self.rows[index] = row,
      Err(index) => self.rows.insert(index, row),
    }

    self.note_change(id);
  }

  /// Ends the state machines of the subjects that `lifecycle` released. What asks for their state is told, as when they
  /// enter one.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    if lifecycle.get_released().is_empty() {
      return;
    }

    let is_gone = |id: StateMachineInstanceId| id.subject.is_some_and(|subject| lifecycle.is_released(subject));
    let gone: Vec<StateMachineInstanceId> = self.rows.iter().map(|row| row.id).filter(|id| is_gone(*id)).collect();

    self.rows.retain(|row| !is_gone(row.id));
    self.requests.retain(|request| !is_gone(request.id));
    self.redefined.retain(|id| !is_gone(*id));

    for id in gone {
      self.note_change(id);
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

  /// Fits the state machines of a save to `definitions`: drops each whose state is gone, which then starts again if it
  /// starts with the game, and each that ran for a subject and no longer does, or the other way round. Returns a line
  /// for each.
  ///
  /// The transitions of those that `changes` tells of, or that read one of `facts`, whose declaration changed, are
  /// evaluated on the next tick, a time that has passed by the new definition included.
  pub fn reconcile(
    &mut self,
    definitions: &StateMachineDefinitions,
    facts: &[FactId],
    changes: &StateKeyChanges,
  ) -> Vec<String> {
    let mut dropped: Vec<String> = Vec::new();
    let mut has_state = |id: StateMachineInstanceId, state: &str| -> bool {
      // A load names saved state machines by the game's definitions, so each is declared.
      let Some(declared) = definitions.get(id.state_machine) else {
        return false;
      };
      let problem: String = match (declared.has_subject, id.subject) {
        (true, None) => String::from("it runs for a subject now"),
        (false, Some(subject)) => format!("it runs for no subject any more, and ran for {subject}"),
        _ if declared.find_state(state).is_none() => format!("it has no state '{state}' any more"),
        _ => return true,
      };

      dropped.push(format!("State machine '{}' is not started: {problem}", declared.name));

      false
    };

    self.rows.retain(|row| has_state(row.id, &row.state));
    self.requests.retain(|request| has_state(request.id, &request.state));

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
