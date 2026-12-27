use xrf_collections::BTreeSet;
use xrf_game_facts::FactId;
use xrf_game_serialization::{StateKeyChanges, StateSerialize};

use crate::logic::state_machine::declared::declared_state::DeclaredState;
use crate::logic::state_machine::declared::declared_state_machine::DeclaredStateMachine;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::declared::state_machine_id::StateMachineId;
use crate::logic::state_machine::run::state_machine_error::StateMachineError;
use crate::logic::state_machine::run::state_machine_instance::StateMachineInstance;
use crate::logic::state_machine::run::state_machine_request::StateMachineRequest;
use crate::logic::wake::world_read::WorldRead;

/// States of the state machines a game has started, finished ones too. Saves and digests keep them.
#[derive(Clone, Debug, Default, Eq, PartialEq, StateSerialize)]
pub struct WorldStateMachines {
  /// One row a state machine, sorted by state machine.
  rows: Vec<StateMachineInstance>,
  /// State machines that entered a state since [`Self::take_changed`], each once and sorted. What waits for them is
  /// told on the next tick, as for facts.
  changed: Vec<StateMachineId>,
  /// States to enter on the next tick, in the order asked.
  requests: Vec<StateMachineRequest>,
  /// State machines that a load found changed, whose transitions are evaluated on the next tick.
  redefined: BTreeSet<StateMachineId>,
}

impl WorldStateMachines {
  /// Returns the state of `state_machine`, or `None` before it starts.
  pub fn get(&self, state_machine: StateMachineId) -> Option<&StateMachineInstance> {
    self.find_row(state_machine).ok().map(|index| &self.rows[index])
  }

  /// Returns the state of each state machine that has started, in name order.
  pub fn iter(&self) -> impl Iterator<Item = &StateMachineInstance> {
    self.rows.iter()
  }

  /// Makes the state machine `name` enter `state` on the next tick, or its initial state without one, whatever it does
  /// now.
  ///
  /// # Errors
  ///
  /// Returns an error, with nothing changed, when no definition declares the state machine or it has no such state.
  pub fn request(
    &mut self,
    definitions: &StateMachineDefinitions,
    name: &str,
    state: Option<&str>,
  ) -> Result<(), StateMachineError> {
    let (id, state_machine): (StateMachineId, &DeclaredStateMachine) = definitions
      .find(name)
      .and_then(|id| Some((id, definitions.get(id)?)))
      .ok_or_else(|| StateMachineError::Undeclared {
        state_machine: String::from(name),
        closest: definitions.find_closest(name).map(String::from),
      })?;
    let state: &str = state.unwrap_or(&state_machine.initial);

    if state_machine.find_state(state).is_none() {
      return Err(StateMachineError::UnknownState {
        state_machine: String::from(name),
        state: String::from(state),
        states: state_machine.states.iter().map(|state| state.name.clone()).collect(),
      });
    }

    self.requests.retain(|request| request.state_machine != id);
    self.requests.push(StateMachineRequest {
      state_machine: id,
      state: String::from(state),
    });

    Ok(())
  }

  /// Makes the state machine `name` start on the next tick; `false` when it runs, or is to start already.
  pub(crate) fn start(&mut self, definitions: &StateMachineDefinitions, name: &str) -> bool {
    let Some(state_machine) = definitions.find(name) else {
      return false;
    };
    let is_running: bool = self
      .find_declared(definitions, state_machine)
      .is_some_and(|(_, state)| !state.is_final);

    !is_running
      && !self
        .requests
        .iter()
        .any(|request| request.state_machine == state_machine)
      && self.request(definitions, name, None).is_ok()
  }

  /// Asks for the start of each state machine of `definitions` that starts with the game and has not.
  pub(crate) fn start_all(&mut self, definitions: &StateMachineDefinitions) {
    for (id, state_machine) in definitions
      .iter()
      .filter(|(_, state_machine)| state_machine.is_autostart)
    {
      if self.get(id).is_none() {
        self.start(definitions, &state_machine.name);
      }
    }
  }

  /// Returns the row of `state_machine` with its state as `definitions` declare it.
  pub(crate) fn find_declared<'s>(
    &'s self,
    definitions: &'s StateMachineDefinitions,
    state_machine: StateMachineId,
  ) -> Option<(&'s StateMachineInstance, &'s DeclaredState)> {
    let row: &StateMachineInstance = self.get(state_machine)?;

    Some((row, definitions.get(state_machine)?.find_state(&row.state)?))
  }

  /// Puts `state_machine` in `state` at `tick`.
  pub(crate) fn enter(&mut self, state_machine: StateMachineId, state: &str, tick: u64) {
    let row: StateMachineInstance = StateMachineInstance {
      state_machine,
      state: String::from(state),
      entered: tick,
    };

    match self.find_row(state_machine) {
      Ok(index) => self.rows[index] = row,
      Err(index) => self.rows.insert(index, row),
    }

    if let Err(index) = self.changed.binary_search(&state_machine) {
      self.changed.insert(index, state_machine);
    }
  }

  /// Takes the state machines that entered a state since the last call, sorted.
  pub(crate) fn take_changed(&mut self) -> Vec<StateMachineId> {
    std::mem::take(&mut self.changed)
  }

  /// Takes the state machines that a load found changed.
  pub(crate) fn take_redefined(&mut self) -> BTreeSet<StateMachineId> {
    std::mem::take(&mut self.redefined)
  }

  /// Takes the states asked for since the last call.
  pub(crate) fn take_requests(&mut self) -> Vec<StateMachineRequest> {
    std::mem::take(&mut self.requests)
  }

  /// Fits the state machines of a save to `definitions`: drops each whose state is gone, which then starts again if it
  /// starts with the game, and returns a line for each.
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
    let mut has_state = |state_machine: StateMachineId, state: &str| -> bool {
      // A load names saved state machines by the game's definitions, so each is declared.
      let Some(declared) = definitions.get(state_machine) else {
        return false;
      };
      let is_there: bool = declared.find_state(state).is_some();

      if !is_there {
        dropped.push(format!(
          "State machine '{}' is not started: it has no state '{state}' any more",
          declared.name
        ));
      }

      is_there
    };

    self.rows.retain(|row| has_state(row.state_machine, &row.state));
    self
      .requests
      .retain(|request| has_state(request.state_machine, &request.state));

    let redefined: Vec<StateMachineId> = changes
      .iter(StateMachineId::SPACE)
      .filter_map(|name| definitions.find(name))
      .chain(
        facts
          .iter()
          .flat_map(|fact| definitions.list_by_read(&WorldRead::Fact(fact.get_number())))
          .filter_map(|number| Some(definitions.find_transition(*number)?.0)),
      )
      .filter(|state_machine| self.find_row(*state_machine).is_ok())
      .collect();

    self.redefined.extend(redefined);

    dropped
  }

  /// Returns the index of the row of `state_machine`, or the index it would take.
  fn find_row(&self, state_machine: StateMachineId) -> Result<usize, usize> {
    self.rows.binary_search_by_key(&state_machine, |row| row.state_machine)
  }
}
