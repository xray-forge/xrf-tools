use std::time::Duration;

use xrf_game_archive::Archived;
use xrf_game_objects::{ObjectLifecycle, ObjectRegistry};

use crate::alife_status::AlifeStatus;
use crate::schedule::alife_schedule::AlifeSchedule;
use crate::schedule::alife_schedule_report::AlifeScheduleReport;
use crate::settings::alife_settings::AlifeSettings;
use crate::switch::alife_switch_report::AlifeSwitchReport;

/// What A-Life's steps write, owned and saved by the game world: the simulated time left before the next update, the
/// offline schedule's position, and the result of the last update's sweep and schedule. A new game's state updates at
/// its first step and starts the schedule at the first id.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Archived)]
pub struct AlifeState {
  /// Simulated time left before the next update; the first comes at the first step, on a new game and on each level
  /// entered.
  pub until_update: Duration,
  pub schedule: AlifeSchedule,
  /// Result of the last update's sweep and schedule.
  #[archived(
    transient = "what the last update did, told to readers: no step reads it back, and the ticks it carries \
                           would part two states that agree on everything A-Life acts on"
  )]
  pub last_switch: AlifeSwitchReport,
  #[archived(transient = "the last update's schedule, told to readers alone, as `last_switch`")]
  pub last_schedule: AlifeScheduleReport,
}

impl AlifeState {
  /// Updates at the step that enters a level, as X-Ray's first update on a loaded one (`m_first_time`), so what stands
  /// near the arrival is online before the level is first drawn.
  pub fn enter_level(&mut self) {
    self.until_update = Duration::ZERO;
  }

  /// Whether its update runs at the next step: only between entering a level and that step, as every update waits its
  /// interval, at least 20 ms, after it.
  pub fn is_update_due(&self) -> bool {
    self.until_update.is_zero()
  }

  /// Forgets nothing: A-Life keeps no row per object. Every field is named, so a new field does not build until it is
  /// forgotten here or skipped with a reason.
  pub fn forget(&mut self, _: &ObjectLifecycle) {
    let Self {
      // Simulated time, keyed by no object.
      until_update: _,
      // The schedule's cursor is an id the walk passes on once it names nothing.
      schedule: _,
      // What the last update's sweep and schedule did, both rewritten whole by the next.
      last_switch: _,
      last_schedule: _,
    } = self;
  }

  /// Returns its status by `settings` over `objects` in constant time: counts and its own numbers.
  pub fn get_status(&self, settings: &AlifeSettings, objects: &ObjectRegistry) -> AlifeStatus {
    AlifeStatus {
      objects: objects.get_records().len(),
      online: objects.get_online().len(),
      squads: objects.get_groups().len(),
      members: objects.get_members().len(),
      online_distance: settings.get_online_distance(),
      offline_distance: settings.get_offline_distance(),
      until_update: self.until_update,
      last_switch: self.last_switch,
      last_schedule: self.last_schedule,
    }
  }
}
