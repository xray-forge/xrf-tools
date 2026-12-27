use std::time::Duration;

use xrf_game_objects::{ObjectLifecycle, ObjectRegistry};
use xrf_game_serialization::StateSerialize;

use crate::alife_status::AlifeStatus;
use crate::schedule::alife_schedule::AlifeSchedule;
use crate::schedule::alife_schedule_report::AlifeScheduleReport;
use crate::settings::alife_settings::AlifeSettings;
use crate::switch::alife_switch_report::AlifeSwitchReport;

/// State of A-Life, owned and saved by the game world. In a new game it updates at the first step and starts the
/// schedule at the first id.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, StateSerialize)]
pub struct AlifeState {
  /// Simulated time left before the next update; zero in a new game and on entering a level.
  pub until_update: Duration,
  pub schedule: AlifeSchedule,
  /// Result of the last update's sweep.
  #[state(
    transient = "what the last update did, told to readers: no step reads it back, and the ticks it carries \
                           would part two states that agree on everything A-Life acts on"
  )]
  pub last_switch: AlifeSwitchReport,
  #[state(transient = "the last update's schedule, told to readers alone, as `last_switch`")]
  pub last_schedule: AlifeScheduleReport,
}

impl AlifeState {
  /// Makes the step that enters a level update, as X-Ray's first update on a loaded one does (`m_first_time`).
  ///
  /// Objects near the arrival are then online before the level is first drawn.
  pub fn enter_level(&mut self) {
    self.until_update = Duration::ZERO;
  }

  /// Returns whether the next step updates. It is true only between entering a level and that step, since every update
  /// sets an interval of at least 20 ms.
  pub fn is_update_due(&self) -> bool {
    self.until_update.is_zero()
  }

  /// Removes nothing, since A-Life has no row for each object.
  ///
  /// Every field is named, so a new one does not compile until it is handled here.
  pub fn forget(&mut self, _: &ObjectLifecycle) {
    let Self {
      // Simulated time, not keyed by an object.
      until_update: _,
      // The schedule's position is an id, which the walk skips when it names nothing.
      schedule: _,
      // Results of the last update, which the next one replaces.
      last_switch: _,
      last_schedule: _,
    } = self;
  }

  /// Returns its status under `settings` over `objects`, in constant time.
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
