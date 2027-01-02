use xrf_collections::BTreeSet;
use xrf_game_facts::FactId;

use crate::api::game_object_api::GameObjectApi;
use crate::logic::logic_changes::LogicChanges;
use crate::logic::logic_event::LogicEvent;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::run::state_machine_instance_id::StateMachineInstanceId;
use crate::logic::trace::logic_id::LogicId;
use crate::logic::wake::logic_time::LogicTime;
use crate::logic::wake::world_change::WorldChange;
use crate::logic::wake::world_read::WorldRead;

/// Input of the world's logic for one tick, fixed before any of it runs.
pub(crate) struct LogicTick {
  pub(crate) time: LogicTime,
  /// Changes since the last tick, each once and sorted, so those of one read follow each other.
  pub(crate) changes: Vec<WorldChange>,
  /// Events of the tick, in the order told.
  pub(crate) events: Vec<LogicEvent>,
  /// State machines that entered a state in the last tick, or whose subject left the game.
  pub(crate) state_machines: Vec<StateMachineInstanceId>,
  /// State machines that a load found changed.
  pub(crate) redefined: BTreeSet<StateMachineInstanceId>,
  /// Rules and transitions that time wakes.
  pub(crate) due: Vec<LogicId>,
}

impl LogicTick {
  /// Takes what changed in the game `api` lends, and `changes` with it. What is due is added once the states entered
  /// have queued their times.
  pub(crate) fn take(api: &mut GameObjectApi<'_>, changes: &LogicChanges<'_>, time: LogicTime) -> Self {
    let LogicChanges {
      transfers,
      life_changes,
      volume_events,
      events,
    } = *changes;
    let facts: Vec<FactId> = api.context.facts.take_changed();
    let state_machines: Vec<StateMachineInstanceId> = api.context.logic.state_machines.take_changed();
    let definitions: &StateMachineDefinitions = api.context.logic.definitions.state_machines;
    let facts = facts
      .into_iter()
      .map(|fact| WorldChange::new(WorldRead::Fact(fact.get_number())));
    let states = state_machines.iter().filter_map(|entered| {
      Some(WorldChange {
        read: WorldRead::of_state_machine(&definitions.get(entered.state_machine)?.name),
        object: entered.subject,
      })
    });
    let items = transfers.iter().flat_map(|transfer| {
      [transfer.from, transfer.to]
        .into_iter()
        .flatten()
        .map(|carrier| WorldChange::of_object(WorldRead::Items(transfer.entity.clone()), carrier))
    });
    let money = api
      .context
      .inventory
      .stores
      .money
      .take_changed()
      .into_iter()
      .map(|owner| WorldChange::of_object(WorldRead::Money, owner));
    let lives = life_changes
      .iter()
      .map(|creature| WorldChange::of_object(WorldRead::Life, *creature));
    // By its placement, as the volumes of a level that was left are gone from the game.
    let volumes = volume_events
      .iter()
      .map(|told| WorldChange::of_object(WorldRead::of_volume(told.placement.get_name()), told.creature));
    let mut changes: Vec<WorldChange> = facts
      .chain(states)
      .chain(items)
      .chain(money)
      .chain(lives)
      .chain(volumes)
      .collect();

    changes.sort_unstable();
    changes.dedup();

    Self {
      time,
      changes,
      events: events.to_vec(),
      state_machines,
      redefined: api.context.logic.state_machines.take_redefined(),
      due: Vec::new(),
    }
  }
}
