use serde::Serialize;
use xrf_game_objects::{ObjectRecord, ObjectScheduleKind, ObjectSwitching};

use crate::read::inspect::game_inspect_damage_model_reading::GameInspectDamageModelReading;
use crate::read::inspect::game_inspect_inventory::GameInspectInventory;
use crate::read::inspect::game_inspect_motion_reading::GameInspectMotionReading;
use crate::read::inspect::game_inspect_object::GameInspectObject;
use crate::read::inspect::game_inspect_relative::GameInspectRelative;
use crate::read::inspect::game_inspect_relatives::GameInspectRelatives;
use crate::read::inspect::game_inspect_stimulus_reading::GameInspectStimulusReading;

/// Inspected object as agents read it: identity, position in engine space, spawn angles in degrees, bounded relations,
/// and schedule and concern rows. A view because the objects crate has no serde, keeps angles in radians and names
/// kinds by Rust variant.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameInspectReading<'a> {
  /// Id as `inspect` takes it.
  pub(crate) id: u64,
  /// Registry slot.
  pub(crate) slot: u32,
  /// Slot generation.
  pub(crate) generation: u32,
  /// Name.
  pub(crate) name: &'a str,
  /// Config section.
  pub(crate) section: &'a str,
  /// Class as X-Ray names it.
  pub(crate) class: &'static str,
  /// Story id; null when none.
  pub(crate) story_id: Option<u32>,
  /// Spawn entry; null for an object created during play.
  pub(crate) spawn_id: Option<u16>,
  /// Online switching: `byDistance`, `alwaysOnline`, `alwaysOffline`, `group` or `never`.
  pub(crate) switching: &'static str,
  /// Tick the object came online at; null while offline.
  pub(crate) online_since_tick: Option<u64>,
  /// Position in metres.
  pub(crate) position_m: [f32; 3],
  /// Spawn angles in degrees.
  pub(crate) angles_deg: [f32; 3],
  /// Level by game graph id; null when unknown.
  pub(crate) level: Option<u8>,
  /// Game graph vertex; null when none.
  pub(crate) game_vertex: Option<u16>,
  /// Level graph vertex; null when none.
  pub(crate) level_vertex: Option<u32>,
  /// Parent; null when none.
  pub(crate) parent: Option<&'a GameInspectRelative>,
  /// Children.
  pub(crate) children: &'a GameInspectRelatives,
  /// Squad; null when none.
  pub(crate) squad: Option<&'a GameInspectRelative>,
  /// Squad members; null when the object is no squad.
  pub(crate) members: Option<&'a GameInspectRelatives>,
  /// Assigned smart terrain; null when none.
  pub(crate) smart: Option<&'a GameInspectRelative>,
  /// Schedule row kind: `creature`, `smartZone` or `group`; null when A-Life never updates the object offline.
  pub(crate) schedule_kind: Option<&'static str>,
  /// Whether a script controls the object directly; null without a schedule row.
  pub(crate) is_directly_controlled: Option<bool>,
  /// Tick of the last offline update; null before the first or without a schedule row.
  pub(crate) schedule_updated_tick: Option<u64>,
  /// Creature health from its record; null for a non-creature.
  pub(crate) health: Option<f32>,
  /// What weighs the creature's hits; null for an object hits do not harm.
  pub(crate) damage_model: Option<GameInspectDamageModelReading<'a>>,
  /// What the creature remembers, the newest first; null for an object with no memory.
  pub(crate) memory: Option<Vec<GameInspectStimulusReading<'a>>>,
  /// The cycle a walking creature plays; null for an object that does not walk.
  pub(crate) motion: Option<GameInspectMotionReading<'a>>,
  /// Trader profile; null for a non-trader.
  pub(crate) profile: Option<&'a str>,
  /// Trader character; null when none.
  pub(crate) character: Option<&'a str>,
  /// Trader rank; null when none.
  pub(crate) rank: Option<i32>,
  /// Trader reputation; null when none.
  pub(crate) reputation: Option<i32>,
  /// Whether the trader reloads from nothing while alive; null for a non-trader.
  pub(crate) is_infinite_ammo: Option<bool>,
  /// Ammunition rounds; null for non-ammunition.
  pub(crate) rounds: Option<u16>,
  /// Rounds in a firearm's magazine; null for an object that keeps none.
  pub(crate) magazine_rounds: Option<u16>,
  /// The loaded ammo type, an index into the firearm's `ammo_class`; null for an object that keeps none.
  pub(crate) ammo_type: Option<u8>,
  /// Place in the holder's inventory: `slot <n>`, `belt` or `ruck`; null when no owner holds it.
  pub(crate) item_place: Option<String>,
  /// Own inventory; null for an object that keeps none.
  pub(crate) inventory: Option<&'a GameInspectInventory>,
}

impl<'a> GameInspectReading<'a> {
  /// Creates the reading of `object`.
  pub fn of(object: &'a GameInspectObject) -> Self {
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
      position_m: record.position.to_array(),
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
      damage_model: object.damage_model.as_ref().map(GameInspectDamageModelReading::of),
      memory: object
        .memory
        .as_ref()
        .map(|memory| memory.iter().map(GameInspectStimulusReading::of).collect()),
      motion: object.motion.as_ref().map(GameInspectMotionReading::of),
      profile: object.trader.as_ref().map(|trader| trader.profile.as_str()),
      character: object.trader.as_ref().and_then(|trader| trader.character.as_deref()),
      rank: object.trader.as_ref().and_then(|trader| trader.rank),
      reputation: object.trader.as_ref().and_then(|trader| trader.reputation),
      is_infinite_ammo: object.trader.as_ref().map(|trader| trader.is_infinite_ammo),
      rounds: object.ammo.map(|ammo| ammo.rounds),
      magazine_rounds: object.weapon.map(|weapon| weapon.rounds),
      ammo_type: object.weapon.map(|weapon| weapon.ammo_type),
      item_place: object.place.map(|place| place.to_string()),
      inventory: object.inventory.as_ref(),
    }
  }

  /// Returns the reading name of `switching`.
  fn name_switching(switching: ObjectSwitching) -> &'static str {
    match switching {
      ObjectSwitching::ByDistance => "byDistance",
      ObjectSwitching::AlwaysOnline => "alwaysOnline",
      ObjectSwitching::AlwaysOffline => "alwaysOffline",
      ObjectSwitching::Group => "group",
      ObjectSwitching::Never => "never",
    }
  }

  /// Returns the reading name of a schedule row `kind`.
  fn name_schedule(kind: ObjectScheduleKind) -> &'static str {
    match kind {
      ObjectScheduleKind::Creature => "creature",
      ObjectScheduleKind::SmartZone => "smartZone",
      ObjectScheduleKind::Group => "group",
    }
  }
}
