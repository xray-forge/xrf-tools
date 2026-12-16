use serde::Serialize;
use xrf_game_alife::AlifeStatus;

/// A-Life status as agents read it, from `AlifeStatus`: registry counts, switch distances in metres, time to the next
/// update in milliseconds, and the last sweep and schedule with their ticks. A serializable view, since A-Life's crate
/// has no serde.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameAlifeStatusReading {
  pub(crate) objects: usize,
  pub(crate) online: usize,
  pub(crate) squads: usize,
  pub(crate) members: usize,
  pub(crate) online_distance_m: f32,
  pub(crate) offline_distance_m: f32,
  pub(crate) until_update_ms: u64,
  /// Tick of the last switch sweep; `None` before the first or while resting.
  pub(crate) switch_tick: Option<u64>,
  pub(crate) switch_swept: usize,
  pub(crate) switch_went_online: usize,
  pub(crate) switch_went_offline: usize,
  /// Tick of the last schedule update; `None` before the first.
  pub(crate) schedule_tick: Option<u64>,
  pub(crate) schedule_updated: usize,
}

impl GameAlifeStatusReading {
  /// Creates the reading of `status`.
  pub fn of(status: &AlifeStatus) -> Self {
    Self {
      objects: status.objects,
      online: status.online,
      squads: status.squads,
      members: status.members,
      online_distance_m: status.online_distance,
      offline_distance_m: status.offline_distance,
      until_update_ms: u64::try_from(status.until_update.as_millis()).unwrap_or(u64::MAX),
      switch_tick: status.last_switch.tick,
      switch_swept: status.last_switch.swept,
      switch_went_online: status.last_switch.went_online,
      switch_went_offline: status.last_switch.went_offline,
      schedule_tick: status.last_schedule.tick,
      schedule_updated: status.last_schedule.updated,
    }
  }
}
