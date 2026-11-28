use std::time::Duration;

use crate::schedule::alife_schedule_report::AlifeScheduleReport;
use crate::switch::alife_switch_report::AlifeSwitchReport;

/// Where A-Life stands, copied out of its state and the registry it runs over for a reader on another thread: counts
/// and a few numbers, nothing walked.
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
