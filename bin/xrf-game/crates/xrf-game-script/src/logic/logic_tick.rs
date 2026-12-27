use std::time::Duration;

use xrf_game_facts::FactId;

use crate::api::game_object_api::GameObjectApi;
use crate::logic::logic_changes::LogicChanges;
use crate::logic::logic_event::LogicEvent;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::declared::state_machine_id::StateMachineId;
use crate::logic::state_machine::declared::transition_trigger::TransitionTrigger;
use crate::logic::state_machine::run::state_machine_instance::StateMachineInstance;
use crate::logic::wake::world_change::WorldChange;
use crate::logic::wake::world_read::WorldRead;

/// What a tick brings the world's logic, fixed before any of it runs.
pub(crate) struct LogicTick {
  pub(crate) number: u64,
  /// Simulated time of a tick.
  step: Duration,
  /// What changed since the last tick.
  pub(crate) changes: Vec<WorldChange>,
  /// Its events, in the order told.
  pub(crate) events: Vec<LogicEvent>,
  /// State machines that entered a state in the last tick.
  pub(crate) state_machines: Vec<StateMachineId>,
}

impl LogicTick {
  /// Takes what changed in the game `api` lends, and `changes` with it.
  pub(crate) fn take(api: &mut GameObjectApi<'_>, changes: &LogicChanges<'_>, step: Duration) -> Self {
    let LogicChanges {
      transfers,
      life_changes,
      volume_events,
      events,
    } = *changes;
    let facts: Vec<FactId> = api.context.facts.take_changed();
    let state_machines: Vec<StateMachineId> = api.context.state_machines.take_changed();
    let definitions: &StateMachineDefinitions = api.context.state_machine_definitions;
    let records = api.context.objects.get_records();
    let facts = facts
      .into_iter()
      .map(|fact| WorldChange::new(WorldRead::Fact(fact.get_number())));
    let states = state_machines
      .iter()
      .filter_map(|entered| definitions.get(*entered))
      .map(|entered| WorldChange::new(WorldRead::of_state_machine(&entered.name)));
    let items = transfers.iter().filter_map(|transfer| {
      Some(WorldChange::of_object(
        WorldRead::of_items(&transfer.section),
        transfer.to.or(transfer.from)?,
      ))
    });
    let lives = life_changes
      .iter()
      .map(|creature| WorldChange::of_object(WorldRead::Life, *creature));
    // One whose object is gone from the game wakes nothing, as it has no name left; nothing releases one in play.
    let volumes = volume_events.iter().filter_map(|told| {
      Some(WorldChange::of_object(
        WorldRead::of_volume(&records.get(told.volume)?.name),
        told.volume,
      ))
    });

    Self {
      number: api.get_tick(),
      step,
      changes: facts.chain(states).chain(items).chain(lives).chain(volumes).collect(),
      events: events.to_vec(),
      state_machines,
    }
  }

  /// Returns the ticks of `time`, at least one.
  pub(crate) fn count_ticks(&self, time: Duration) -> u64 {
    let step: u128 = self.step.as_nanos().max(1);
    // Rounded, as the seconds of a definition are an `f32`, often just below what is written.
    let ticks: u128 = ((time.as_nanos() + step / 2) / step).max(1);

    u64::try_from(ticks).unwrap_or(u64::MAX)
  }

  /// Returns whether a time that `trigger` waits for in the state of `row` ends at this tick.
  pub(crate) fn is_due(&self, trigger: &TransitionTrigger, row: &StateMachineInstance) -> bool {
    self.find_next(trigger, row, self.number.saturating_sub(1)) == Some(self.number)
  }

  /// Returns the first tick after `after` at which a time that `trigger` waits for in the state of `row` ends.
  pub(crate) fn find_next(&self, trigger: &TransitionTrigger, row: &StateMachineInstance, after: u64) -> Option<u64> {
    match trigger {
      TransitionTrigger::After(time) => row
        .entered
        .checked_add(self.count_ticks(*time))
        .filter(|next| *next > after),
      TransitionTrigger::Interval(time) => {
        let ticks: u64 = self.count_ticks(*time);
        let passed: u64 = after.saturating_sub(row.entered) / ticks;

        ticks
          .checked_mul(passed + 1)
          .and_then(|ticks| row.entered.checked_add(ticks))
      }
      TransitionTrigger::Condition | TransitionTrigger::Changed(_) | TransitionTrigger::Event(_) => None,
    }
  }
}
