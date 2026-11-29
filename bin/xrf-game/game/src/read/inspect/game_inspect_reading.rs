use serde::Serialize;
use xrf_game_objects::{ObjectRecord, ObjectScheduleKind, ObjectSwitching};

use crate::read::inspect::game_inspect_object::GameInspectObject;
use crate::read::inspect::game_inspect_relative::GameInspectRelative;
use crate::read::inspect::game_inspect_relatives::GameInspectRelatives;

/// What the inspector shows of one object, as an agent reads it from one inspect read: who it is (its id as `inspect`
/// takes it, with its slot and generation), where it stands in engine space with its spawn's angles in degrees, its
/// relations bounded as the inspector lists them, its schedule row and its concern tables' rows. A view, as the objects
/// crate keeps no serde, holds the angles in radians and names its kinds by Rust variant.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectReading<'a> {
  pub id: u64,
  pub slot: u32,
  pub generation: u32,
  pub name: &'a str,
  pub section: &'a str,
  pub class: &'static str,
  pub story_id: Option<u32>,
  /// Its entry in the spawn, none for an object made during play.
  pub spawn_id: Option<u16>,
  /// How it goes online and offline: `byDistance`, `alwaysOnline`, `alwaysOffline`, `group` or `never`.
  pub switching: &'static str,
  /// The tick it came online at, none while offline.
  pub online_since_tick: Option<u64>,
  pub position: [f32; 3],
  pub angles_deg: [f32; 3],
  pub level: Option<u8>,
  pub game_vertex: Option<u16>,
  pub level_vertex: Option<u32>,
  pub parent: Option<&'a GameInspectRelative>,
  pub children: &'a GameInspectRelatives,
  pub squad: Option<&'a GameInspectRelative>,
  pub members: Option<&'a GameInspectRelatives>,
  pub smart: Option<&'a GameInspectRelative>,
  /// Its schedule row's kind, `creature`, `smartZone` or `group`, none where A-Life never updates it offline.
  pub schedule_kind: Option<&'static str>,
  pub is_directly_controlled: Option<bool>,
  /// The tick of its last offline update, none before its first or without a schedule row.
  pub schedule_updated_tick: Option<u64>,
  pub health: Option<f32>,
  pub profile: Option<&'a str>,
  pub character: Option<&'a str>,
  pub rank: Option<i32>,
  pub reputation: Option<i32>,
  pub rounds: Option<u16>,
}

impl<'a> GameInspectReading<'a> {
  /// The reading of `object`.
  pub(crate) fn of(object: &'a GameInspectObject) -> Self {
    let record: &ObjectRecord = &object.record;

    Self {
      id: object.id.get_raw(),
      slot: object.id.get_index(),
      generation: object.id.get_generation(),
      name: &record.name,
      section: &record.section,
      class: record.class.get_class_name(),
      story_id: record.story_id,
      spawn_id: (record.spawn_id != ObjectRecord::NO_SPAWN_ID).then_some(record.spawn_id),
      switching: Self::name_switching(record.switching),
      online_since_tick: object.online_since,
      position: record.position.to_array(),
      angles_deg: record.direction.to_array().map(f32::to_degrees),
      level: object.level,
      game_vertex: record.game_vertex,
      level_vertex: record.level_vertex,
      parent: object.parent.as_ref(),
      children: &object.children,
      squad: object.squad.as_ref(),
      members: object.members.as_ref(),
      smart: object.smart.as_ref(),
      schedule_kind: object.schedule.map(|schedule| Self::name_schedule(schedule.kind)),
      is_directly_controlled: object.schedule.map(|schedule| schedule.direct_control),
      schedule_updated_tick: object.schedule.and_then(|schedule| schedule.updated),
      health: object.creature.map(|creature| creature.health),
      profile: object.trader.as_ref().map(|trader| trader.profile.as_str()),
      character: object.trader.as_ref().and_then(|trader| trader.character.as_deref()),
      rank: object.trader.as_ref().and_then(|trader| trader.rank),
      reputation: object.trader.as_ref().and_then(|trader| trader.reputation),
      rounds: object.ammo.map(|ammo| ammo.rounds),
    }
  }

  /// How an object switches, as the reading names it.
  fn name_switching(switching: ObjectSwitching) -> &'static str {
    match switching {
      ObjectSwitching::ByDistance => "byDistance",
      ObjectSwitching::AlwaysOnline => "alwaysOnline",
      ObjectSwitching::AlwaysOffline => "alwaysOffline",
      ObjectSwitching::Group => "group",
      ObjectSwitching::Never => "never",
    }
  }

  /// A schedule row's kind, as the reading names it.
  fn name_schedule(kind: ObjectScheduleKind) -> &'static str {
    match kind {
      ObjectScheduleKind::Creature => "creature",
      ObjectScheduleKind::SmartZone => "smartZone",
      ObjectScheduleKind::Group => "group",
    }
  }
}
