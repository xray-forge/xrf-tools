use std::time::Duration;

use xrf_game_objects::{ObjectLifecycle, ObjectRegistry, StateDigest, StateHasher};

use crate::alife_config::AlifeConfig;
use crate::alife_status::AlifeStatus;
use crate::schedule::alife_schedule::AlifeSchedule;
use crate::schedule::alife_schedule_report::AlifeScheduleReport;
use crate::switch::alife_switch_report::AlifeSwitchReport;

/// What A-Life's steps write, owned and saved by the game world: the simulated time left before the next update, the
/// offline schedule's position, and the result of the last update's sweep and schedule. A new game's state updates at
/// its first step and starts the schedule at the first id.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AlifeState {
  /// Simulated time left before the next update; the first comes at the first step.
  pub until_update: Duration,
  pub schedule: AlifeSchedule,
  /// Result of the last update's sweep and schedule.
  pub last_switch: AlifeSwitchReport,
  pub last_schedule: AlifeScheduleReport,
}

impl AlifeState {
  /// Forgets nothing: A-Life keeps no row per object, and its schedule's cursor is an id the walk passes on once it
  /// names nothing.
  pub fn forget(&mut self, _: &ObjectLifecycle) {}

  /// Returns its status by `config` over `objects` in constant time: counts and its own numbers.
  pub fn get_status(&self, config: &AlifeConfig, objects: &ObjectRegistry) -> AlifeStatus {
    AlifeStatus {
      objects: objects.get_records().len(),
      online: objects.get_online().len(),
      squads: objects.get_groups().len(),
      members: objects.get_members().len(),
      online_distance: config.settings.get_online_distance(),
      offline_distance: config.settings.get_offline_distance(),
      until_update: self.until_update,
      last_switch: self.last_switch,
      last_schedule: self.last_schedule,
    }
  }
}

impl StateDigest for AlifeState {
  /// Digests the state kept between updates: time to the next update and the schedule position.
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      until_update,
      schedule,
      // What the last update did, told to readers: no step reads it back, and the ticks it carries would part two
      // states that agree on everything A-Life acts on.
      last_switch: _,
      last_schedule: _,
    } = self;

    until_update.digest(hasher);
    schedule.digest(hasher);
  }
}
