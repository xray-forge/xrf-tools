use std::time::Duration;

use xrf_collections::BTreeSet;
use xrf_game_facts::FactId;

use crate::api::game_object_api::GameObjectApi;
use crate::logic::logic_changes::LogicChanges;
use crate::logic::logic_event::LogicEvent;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::run::state_machine_instance_id::StateMachineInstanceId;
use crate::logic::trace::logic_id::LogicId;
use crate::logic::wake::world_change::WorldChange;
use crate::logic::wake::world_read::WorldRead;

/// Input of the world's logic for one tick, fixed before any of it runs.
pub(crate) struct LogicTick {
  pub(crate) number: u64,
  /// Simulated time of a tick.
  step: Duration,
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
  pub(crate) fn take(api: &mut GameObjectApi<'_>, changes: &LogicChanges<'_>, step: Duration) -> Self {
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
    let lives = life_changes
      .iter()
      .map(|creature| WorldChange::of_object(WorldRead::Life, *creature));
    // By its placement, as the volumes of a level that was left are gone from the game.
    let volumes = volume_events
      .iter()
      .map(|told| WorldChange::of_object(WorldRead::of_volume(told.placement.get_name()), told.creature));
    let mut changes: Vec<WorldChange> = facts.chain(states).chain(items).chain(lives).chain(volumes).collect();

    changes.sort_unstable();
    changes.dedup();

    Self {
      number: api.get_tick(),
      step,
      changes,
      events: events.to_vec(),
      state_machines,
      redefined: api.context.logic.state_machines.take_redefined(),
      due: Vec::new(),
    }
  }

  /// Returns the ticks of `time`, at least one.
  fn count_ticks(&self, time: Duration) -> u64 {
    let step: u128 = self.step.as_nanos().max(1);
    // Rounded, as the seconds of a definition are an `f32`, often just below what is written.
    let ticks: u128 = ((time.as_nanos() + step / 2) / step).max(1);

    u64::try_from(ticks).unwrap_or(u64::MAX)
  }

  /// Returns the tick at which `time`, counted from the tick `since`, has passed.
  pub(crate) fn find_end(&self, time: Duration, since: u64) -> u64 {
    since.saturating_add(self.count_ticks(time))
  }

  /// Returns the first tick, `from` or later, at which an `interval` ends of those that follow each other from the tick
  /// `since`.
  pub(crate) fn find_interval_end(&self, interval: Duration, since: u64, from: u64) -> u64 {
    let ticks: u64 = self.count_ticks(interval);
    let ended: u64 = from.saturating_sub(since).div_ceil(ticks).max(1);

    since.saturating_add(ticks.saturating_mul(ended))
  }
}
