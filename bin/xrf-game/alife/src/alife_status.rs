use std::time::Duration;

use crate::schedule::alife_schedule_report::AlifeScheduleReport;
use crate::switch::alife_switch_report::AlifeSwitchReport;

/// Snapshot of A-Life and its registry for readers on other threads: counts and a few numbers, formatted the same for
/// every reader.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AlifeStatus {
  /// Registry objects; the other counts are online objects, squads and squad members.
  pub objects: usize,
  pub online: usize,
  pub squads: usize,
  pub members: usize,
  /// Online switch distance in metres; offline distance follows.
  pub online_distance: f32,
  pub offline_distance: f32,
  /// Simulated time left before the next update.
  pub until_update: Duration,
  /// Result of the last update's sweep and schedule.
  pub last_switch: AlifeSwitchReport,
  pub last_schedule: AlifeScheduleReport,
}

impl AlifeStatus {
  /// Describes the state, one line each: counts, distances and time to the next update.
  pub fn describe_state(&self) -> Vec<String> {
    vec![
      format!(
        "{} objects, {} online, {} squads of {} members",
        self.objects, self.online, self.squads, self.members
      ),
      format!(
        "Online within {:.0} m of the actor, offline beyond {:.0} m; the next update in {} ms",
        self.online_distance,
        self.offline_distance,
        self.until_update.as_millis()
      ),
    ]
  }

  /// Describes the last update, one line each: sweep and schedule, with their ticks.
  pub fn describe_update(&self) -> Vec<String> {
    vec![self.last_switch.describe(), self.last_schedule.describe()]
  }
}
