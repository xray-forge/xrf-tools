use xrf_game_animation::CreatureMotion;
use xrf_game_console::ConsoleAnswer;
use xrf_game_effects::EffectTime;
use xrf_game_health::Health;
use xrf_game_inventory::Inventory;
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{ObjectGroup, ObjectId, ObjectRecord, ObjectRegistry};
use xrf_game_relations::Relations;
use xrf_game_state::GameState;
use xrf_game_volumes::VolumeOccupants;
use xrf_game_world::{Online, Store};

use crate::read::game_object_reference::GameObjectReference;
use crate::read::game_read::GameRead;
use crate::read::inspect::game_inspect_attribute::GameInspectAttribute;
use crate::read::inspect::game_inspect_damage_model::GameInspectDamageModel;
use crate::read::inspect::game_inspect_effect::GameInspectEffect;
use crate::read::inspect::game_inspect_inventory::GameInspectInventory;
use crate::read::inspect::game_inspect_object::GameInspectObject;
use crate::read::inspect::game_inspect_projectile::GameInspectProjectile;
use crate::read::inspect::game_inspect_relative::GameInspectRelative;
use crate::read::inspect::game_inspect_relatives::GameInspectRelatives;
use crate::read::inspect::game_inspect_report::GameInspectReport;
use crate::read::inspect::game_inspect_rigid_body::GameInspectRigidBody;
use crate::read::inspect::game_inspect_stimulus::GameInspectStimulus;
use crate::read::inspect::game_inspect_worn_item::GameInspectWornItem;
use crate::read::relations::game_relation_reading::GameRelationReading;
use crate::read::weapon::game_attack_reading::GameAttackReading;

/// Read of one object, for the inspector and the console's `inspect`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GameInspectRead {
  pub target: GameObjectReference,
}

impl GameInspectRead {
  /// Maximum children or squad members listed per read.
  const LISTED: usize = 50;

  /// Copies object `id` from the state of `stepper`; `None` when there is none.
  fn copy(stepper: &LoopStepper<GameState>, id: ObjectId) -> Option<GameInspectObject> {
    let state: &GameState = stepper.get_state();
    let objects: &ObjectRegistry = &state.world.objects;
    let inventory: Inventory<'_> = state.get_inventory();
    let health: Health<'_> = state.get_health();
    let motions: &Store<CreatureMotion, Online> = &state.world.stores.animation.motions;
    let record: &ObjectRecord = objects.get_records().get(id)?;
    let squad: Option<ObjectId> = objects.get_members().get(id).map(|member| member.group);
    let group: Option<&ObjectGroup> = objects.get_groups().get(id);
    let smart: Option<ObjectId> = group
      .or_else(|| squad.and_then(|squad| objects.get_groups().get(squad)))
      .and_then(|group| group.smart);

    let is_creature: bool = objects.get_creatures().contains(id);
    // Effects and attributes belong to the online world, so nothing holds those of an offline creature.
    let is_affected: bool = is_creature && objects.is_online(id);
    let now: EffectTime = state.progress.time.get_effect_time(stepper.get_time());

    let relations: Relations<'_> = state.get_relations();
    let player: ObjectId = state.world.player;
    let read_relation = |holder: ObjectId, target: ObjectId| {
      (id != player)
        .then(|| GameRelationReading::of_objects(&relations, holder, target))
        .flatten()
    };

    let inside: &VolumeOccupants = &state.world.stores.volumes;
    let volumes: Vec<ObjectId> = inside.list_volumes(id).collect();
    let occupants: Vec<ObjectId> = inside.list_occupants(id).collect();

    Some(GameInspectObject {
      id,
      record: record.clone(),
      level: state
        .static_data
        .graph
        .get_level_name(objects.get_level(id))
        .map(String::from),
      online_since: objects.get_online().get(id).map(|online| online.since),
      parent: objects
        .get_parent(id)
        .and_then(|parent| GameInspectRelative::find(objects, parent)),
      children: GameInspectRelatives::find(objects, objects.get_children(id), Self::LISTED),
      squad: squad.and_then(|squad| GameInspectRelative::find(objects, squad)),
      members: group.map(|group| GameInspectRelatives::find(objects, &group.members, Self::LISTED)),
      smart: smart.and_then(|smart| GameInspectRelative::find(objects, smart)),
      volumes: GameInspectRelatives::find(objects, &volumes, Self::LISTED),
      occupants: GameInspectRelatives::find(objects, &occupants, Self::LISTED),
      faction: relations.get_faction_name(id).map(String::from),
      species: relations.get_species_name(id).map(String::from),
      to_player: read_relation(id, player),
      from_player: read_relation(player, id),
      schedule: objects.get_schedules().get(id).copied(),
      creature: objects.get_creatures().get(id).copied(),
      damage_model: state.get_damage_model(id).map(|model| {
        GameInspectDamageModel::of(
          &model,
          inventory,
          health.get_wounds(id),
          state.static_data.health.get_rules(),
        )
      }),
      effects: is_affected.then(|| {
        state
          .world
          .stores
          .effects
          .get(id)
          .iter()
          .flat_map(|active| &active.effects)
          .filter_map(|active| {
            GameInspectEffect::of(active, &state.static_data.effects, &state.static_data.attributes, &now)
          })
          .collect()
      }),
      attributes: is_affected.then(|| GameInspectAttribute::list(state, id)),
      worn: is_creature.then(|| GameInspectWornItem::list(inventory, objects, &state.static_data.attributes, id)),
      memory: state.world.stores.memories.get(id).map(|memory| {
        memory
          .stimuli
          .iter()
          .rev()
          .map(|stimulus| GameInspectStimulus::of(stimulus, objects, stepper.get_time()))
          .collect()
      }),
      motion: motions.get(id).cloned(),
      trader: objects.get_traders().get(id).cloned(),
      ammo: objects.get_ammo().get(id).copied(),
      weapon: objects.get_weapons().get(id).copied(),
      secondary_weapon: objects.get_secondary_weapons().get(id).copied(),
      attacks: GameAttackReading::list(state, id),
      projectile: state
        .find_projectile(id, stepper.get_time())
        .map(|projectile| GameInspectProjectile::of(&projectile, objects)),
      rigid_body: state.find_rigid_body(id).map(GameInspectRigidBody::of),
      place: inventory.get_place_name(id).map(String::from),
      inventory: inventory.find_inventory(objects, id).map(|_| GameInspectInventory {
        active_slot: inventory.get_active_slot_name(id).map(String::from),
        weight_kg: inventory.get_weight(objects, id),
        max_weight_kg: state.get_load(id).max_carry,
      }),
    })
  }
}

impl GameRead for GameInspectRead {
  type Report = GameInspectReport;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameInspectReport {
    let id: Option<ObjectId> = self.target.find(&stepper.get_state().world.objects);

    GameInspectReport {
      target: self.target,
      object: id.and_then(|id| Self::copy(stepper, id)),
    }
  }

  /// Describes the object on one line, or the reason there is none.
  fn describe(report: GameInspectReport) -> ConsoleAnswer {
    match &report.object {
      Some(object) => ConsoleAnswer::succeed(vec![object.describe_summary()]),
      None => ConsoleAnswer::fail(report.target.describe_missing()),
    }
  }
}
