use std::time::Duration;

use crate::schedule::alife_schedule_report::AlifeScheduleReport;
use crate::switch::alife_switch_report::AlifeSwitchReport;

/// Where A-Life stands, copied out of its state and the registry it runs over for a reader on another thread: counts
/// and a few numbers, nothing walked. It says itself as text, so every reader shows it alike.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AlifeStatus {
  /// Objects the registry holds, online, in squads, and squads' members.
  pub objects: usize,
  pub online: usize,
  pub squads: usize,
  pub members: usize,
  /// How near the actor an offline object comes online, and how far an online one goes offline, in metres.
  pub online_distance: f32,
  pub offline_distance: f32,
  /// Simulated time left before the next update.
  pub until_update: Duration,
  /// What the last update's sweep and schedule did.
  pub last_switch: AlifeSwitchReport,
  pub last_schedule: AlifeScheduleReport,
}

impl AlifeStatus {
  /// Where it stands, a line each: the counts, then the distances and the time to the next update.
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

  /// What the last update did, a line each: the switch's sweep, then the schedule, each with the tick it ran at.
  pub fn describe_update(&self) -> Vec<String> {
    vec![self.last_switch.describe(), self.last_schedule.describe()]
  }
}
