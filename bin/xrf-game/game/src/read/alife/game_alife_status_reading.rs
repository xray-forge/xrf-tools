use serde::Serialize;
use xrf_game_alife::AlifeStatus;

/// Where A-Life stands as an agent reads it, from `AlifeStatus`: the registry's counts, the switch distances in metres,
/// the time to the next update in milliseconds, and what the last update's sweep and schedule did with the tick each
/// ran at. A view, as A-Life's crate keeps no serde and holds the time left as a `Duration`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameAlifeStatusReading {
  pub objects: usize,
  pub online: usize,
  pub squads: usize,
  pub members: usize,
  pub online_distance_m: f32,
  pub offline_distance_m: f32,
  pub until_update_ms: u64,
  /// The tick the switch last swept at, none before its first sweep or while it rests.
  pub switch_tick: Option<u64>,
  pub switch_swept: usize,
  pub switch_went_online: usize,
  pub switch_went_offline: usize,
  /// The tick the schedule last updated at, none before its first update.
  pub schedule_tick: Option<u64>,
  pub schedule_updated: usize,
}

impl GameAlifeStatusReading {
  /// The reading of `status`.
  pub(crate) fn of(status: &AlifeStatus) -> Self {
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
