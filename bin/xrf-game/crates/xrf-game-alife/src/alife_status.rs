use std::time::Duration;

use crate::schedule::alife_schedule_report::AlifeScheduleReport;
use crate::switch::alife_switch_report::AlifeSwitchReport;

/// Snapshot of A-Life and its registry for readers on other threads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AlifeStatus {
  /// Number of objects in the registry; the next counts are of online objects, squads and squad members.
  pub objects: usize,
  pub online: usize,
  pub squads: usize,
  pub members: usize,
  /// Online switch distance in metres, followed by the offline one.
  pub online_distance: f32,
  pub offline_distance: f32,
  /// Simulated time left before the next update.
  pub until_update: Duration,
  /// Result of the last update's sweep.
  pub last_switch: AlifeSwitchReport,
  pub last_schedule: AlifeScheduleReport,
}

impl AlifeStatus {
  /// Describes the counts, the distances and the time to the next update, one line each.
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

  /// Describes the last update's sweep and schedule with their ticks, one line each.
  pub fn describe_update(&self) -> Vec<String> {
    vec![self.last_switch.describe(), self.last_schedule.describe()]
  }
}
