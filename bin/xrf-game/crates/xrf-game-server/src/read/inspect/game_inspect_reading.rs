use serde::Serialize;
use xrf_game_graph::GraphVertexId;
use xrf_game_objects::{ObjectRecord, ObjectScheduleKind, ObjectSwitching, PlacementKey, StoryId};

use crate::read::inspect::game_inspect_attribute::GameInspectAttribute;
use crate::read::inspect::game_inspect_damage_model_reading::GameInspectDamageModelReading;
use crate::read::inspect::game_inspect_effect::GameInspectEffect;
use crate::read::inspect::game_inspect_inventory::GameInspectInventory;
use crate::read::inspect::game_inspect_motion_reading::GameInspectMotionReading;
use crate::read::inspect::game_inspect_object::GameInspectObject;
use crate::read::inspect::game_inspect_projectile::GameInspectProjectile;
use crate::read::inspect::game_inspect_relative::GameInspectRelative;
use crate::read::inspect::game_inspect_relatives::GameInspectRelatives;
use crate::read::inspect::game_inspect_rigid_body::GameInspectRigidBody;
use crate::read::inspect::game_inspect_stimulus_reading::GameInspectStimulusReading;
use crate::read::inspect::game_inspect_worn_item::GameInspectWornItem;
use crate::read::relations::game_relation_reading::GameRelationReading;
use crate::read::weapon::game_attack_reading::GameAttackReading;

/// Inspected object as agents read it. Positions are in engine space.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameInspectReading<'a> {
  /// Id, as `inspect` takes it.
  pub(crate) id: u64,
  /// Registry slot.
  pub(crate) slot: u32,
  /// Slot generation.
  pub(crate) generation: u32,
  /// Name.
  pub(crate) name: &'a str,
  /// Entity it is an object of.
  pub(crate) entity: &'a str,
  /// Placement key, as `inspect` takes it too; null for an object created during play.
  pub(crate) placement: Option<&'a str>,
  /// Story id; null when none.
  pub(crate) story_id: Option<&'a str>,
  /// Online switching: `byDistance`, `alwaysOnline`, `alwaysOffline`, `group` or `never`.
  pub(crate) switching: &'static str,
  /// Tick the object came online at; null while offline.
  pub(crate) online_since_tick: Option<u64>,
  /// Position in metres.
  pub(crate) position_m: [f32; 3],
  /// Spawn angles in degrees.
  pub(crate) angles_deg: [f32; 3],
  /// Name of its level; null off the graph.
  pub(crate) level: Option<&'a str>,
  /// World graph vertex; null when none.
  pub(crate) game_vertex: Option<usize>,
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
  /// Volumes, such as quest zones and smart terrains, that a creature is inside of.
  pub(crate) volumes: &'a GameInspectRelatives,
  /// Creatures inside the object's own volume.
  pub(crate) occupants: &'a GameInspectRelatives,
  /// Faction of a person or a squad; null for any other.
  pub(crate) faction: Option<&'a str>,
  /// Species of a creature; null for any other.
  pub(crate) species: Option<&'a str>,
  /// Its regard for the player, as `relation` gives it; null for the player and where nothing tells.
  pub(crate) to_player: Option<&'a GameRelationReading>,
  /// Regard of the player for it.
  pub(crate) from_player: Option<&'a GameRelationReading>,
  /// Schedule row kind: `creature`, `smartTerrain` or `group`; null when A-Life never updates the object offline.
  pub(crate) schedule_kind: Option<&'static str>,
  /// Whether a script controls the object directly; null without a schedule row.
  pub(crate) is_directly_controlled: Option<bool>,
  /// Tick of the last offline update; null before the first or without a schedule row.
  pub(crate) schedule_updated_tick: Option<u64>,
  /// Creature health from its record; null for a non-creature.
  pub(crate) health: Option<f32>,
  /// Damage model of a creature; null for an object without one.
  pub(crate) damage_model: Option<GameInspectDamageModelReading<'a>>,
  /// Effects on a creature, in the order first put on; null for an object that is no creature online.
  pub(crate) effects: Option<&'a [GameInspectEffect]>,
  /// Attributes of a creature: each stored one, and each other one an effect or a worn item modifies; null for an
  /// object that is no creature online.
  pub(crate) attributes: Option<&'a [GameInspectAttribute]>,
  /// Items a creature wears, with what each changes; null for an object that is no creature.
  pub(crate) worn: Option<&'a [GameInspectWornItem]>,
  /// Memory of a creature, newest first; null for an object without one.
  pub(crate) memory: Option<Vec<GameInspectStimulusReading<'a>>>,
  /// Cycle of a walking creature; null for an object that does not walk.
  pub(crate) motion: Option<GameInspectMotionReading<'a>>,
  /// Trader profile; null for a non-trader.
  pub(crate) profile: Option<&'a str>,
  /// Trader character; null when none.
  pub(crate) character: Option<&'a str>,
  /// Trader rank; null when none.
  pub(crate) rank: Option<i32>,
  /// Trader reputation; null when none.
  pub(crate) reputation: Option<i32>,
  /// Whether a living trader reloads without ammo in its inventory; null for a non-trader.
  pub(crate) is_infinite_ammo: Option<bool>,
  /// Ammunition rounds; null for non-ammunition.
  pub(crate) rounds: Option<u16>,
  /// Rounds in a firearm's magazine; null for other objects.
  pub(crate) magazine_rounds: Option<u16>,
  /// Loaded ammo type, an index into the firearm's `ammo_class`; null for other objects.
  pub(crate) ammo_type: Option<u8>,
  /// Rounds for the second attack built into a firearm; null for other objects, and until it was first loaded.
  pub(crate) secondary_magazine_rounds: Option<u16>,
  /// Ways a weapon attacks, its own first, with each value of the next shot or strike and its `sources`; null for
  /// other objects.
  pub(crate) attacks: Option<&'a [GameAttackReading]>,
  /// Flight of a projectile; null for an object that flies nowhere.
  pub(crate) projectile: Option<&'a GameInspectProjectile>,
  /// Fall of a loose item; null for an object at rest or held.
  pub(crate) rigid_body: Option<&'a GameInspectRigidBody>,
  /// Place in the holder's inventory: the name of its slot, or `pack`; null when no owner holds it.
  pub(crate) item_place: Option<String>,
  /// Inventory of the object; null when it keeps none.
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
      entity: record.entity.as_str(),
      placement: record.placement.as_ref().map(PlacementKey::as_str),
      story_id: record.story_id.as_ref().map(StoryId::as_str),
      switching: Self::name_switching(record.switching),
      online_since_tick: object.online_since,
      position_m: record.position.to_array(),
      angles_deg: record.direction.to_array().map(f32::to_degrees),
      level: object.level.as_deref(),
      game_vertex: record.game_vertex.map(GraphVertexId::get_index),
      parent: object.parent.as_ref(),
      children: &object.children,
      squad: object.squad.as_ref(),
      members: object.members.as_ref(),
      smart: object.smart.as_ref(),
      volumes: &object.volumes,
      occupants: &object.occupants,
      faction: object.faction.as_deref(),
      species: object.species.as_deref(),
      to_player: object.to_player.as_ref(),
      from_player: object.from_player.as_ref(),
      schedule_kind: object.schedule.map(|schedule| Self::name_schedule(schedule.kind)),
      is_directly_controlled: object.schedule.map(|schedule| schedule.direct_control),
      schedule_updated_tick: object.schedule.and_then(|schedule| schedule.updated),
      health: object.creature.map(|creature| creature.health),
      damage_model: object.damage_model.as_ref().map(GameInspectDamageModelReading::of),
      effects: object.effects.as_deref(),
      attributes: object.attributes.as_deref(),
      worn: object.worn.as_deref(),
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
      secondary_magazine_rounds: object.secondary_weapon.map(|weapon| weapon.rounds),
      attacks: (!object.attacks.is_empty()).then_some(object.attacks.as_slice()),
      projectile: object.projectile.as_ref(),
      rigid_body: object.rigid_body.as_ref(),
      item_place: object.place.clone(),
      inventory: object.inventory.as_ref(),
    }
  }

  /// Returns the name of `switching` in the reading.
  fn name_switching(switching: ObjectSwitching) -> &'static str {
    match switching {
      ObjectSwitching::ByDistance => "byDistance",
      ObjectSwitching::AlwaysOnline => "alwaysOnline",
      ObjectSwitching::AlwaysOffline => "alwaysOffline",
      ObjectSwitching::Group => "group",
    }
  }

  /// Returns the name of the schedule row `kind` in the reading.
  fn name_schedule(kind: ObjectScheduleKind) -> &'static str {
    match kind {
      ObjectScheduleKind::Creature => "creature",
      ObjectScheduleKind::SmartTerrain => "smartTerrain",
      ObjectScheduleKind::Group => "group",
    }
  }
}
