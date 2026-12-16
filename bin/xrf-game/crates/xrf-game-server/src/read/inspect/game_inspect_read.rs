use xrf_game_animation::CreatureMotion;
use xrf_game_console::ConsoleAnswer;
use xrf_game_health::Health;
use xrf_game_inventory::{Inventory, InventoryOwner};
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{ObjectGroup, ObjectId, ObjectRecord, ObjectRegistry};
use xrf_game_state::{GameCreatureEquipment, GameState};
use xrf_game_world::{Online, Store};
use xrf_spawn::AlifeClass;

use crate::read::game_read::GameRead;
use crate::read::inspect::game_inspect_damage_model::GameInspectDamageModel;
use crate::read::inspect::game_inspect_inventory::GameInspectInventory;
use crate::read::inspect::game_inspect_object::GameInspectObject;
use crate::read::inspect::game_inspect_relative::GameInspectRelative;
use crate::read::inspect::game_inspect_relatives::GameInspectRelatives;
use crate::read::inspect::game_inspect_report::GameInspectReport;
use crate::read::inspect::game_inspect_stimulus::GameInspectStimulus;
use crate::read::inspect::game_inspect_target::GameInspectTarget;

/// Inspect read of one registry object by id or slot, with relations, schedule and concern rows, and bounded children
/// and squad members. Asked by the inspector and by console `inspect`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GameInspectRead {
  pub target: GameInspectTarget,
}

impl GameInspectRead {
  /// Maximum children or squad members listed per read.
  const LISTED: usize = 50;

  /// Returns the id of the object in `slot` now, whatever its generation; `None` for an empty slot.
  fn find_in_slot(objects: &ObjectRegistry, slot: u32) -> Option<ObjectId> {
    objects
      .get_records()
      .iter_from(ObjectId::of_index(slot))
      .next()
      .map(|(id, _)| id)
      .filter(|id| id.get_index() == slot)
  }

  /// Copies object `id` from the registry of `stepper`'s state, with its place in a holder's inventory and its own, its
  /// carry limit as stamina weighs it, and its memory aged by the loop's tick; `None` when there is no such object.
  fn copy(stepper: &LoopStepper<GameState>, id: ObjectId) -> Option<GameInspectObject> {
    let state: &GameState = stepper.get_state();
    let objects: &ObjectRegistry = &state.world.objects;
    let inventory: Inventory<'_> = state.get_inventory();
    let health: Health<'_> = Health::new(
      &state.static_data.health,
      state.caches.peek_health_visuals(),
      &state.world.stores.health,
    );
    let motions: &Store<CreatureMotion, Online> = &state.world.stores.animation.motions;
    let record: &ObjectRecord = objects.get_records().get(id)?;
    let squad: Option<ObjectId> = objects.get_members().get(id).map(|member| member.group);
    let group: Option<&ObjectGroup> = objects.get_groups().get(id);
    let smart: Option<ObjectId> = group
      .or_else(|| squad.and_then(|squad| objects.get_groups().get(squad)))
      .and_then(|group| group.smart);

    Some(GameInspectObject {
      id,
      record: record.clone(),
      level: objects.get_level(id),
      online_since: objects.get_online().get(id).map(|online| online.since),
      parent: objects
        .get_parent(id)
        .and_then(|parent| GameInspectRelative::find(objects, parent)),
      children: GameInspectRelatives::find(objects, objects.get_children(id), Self::LISTED),
      squad: squad.and_then(|squad| GameInspectRelative::find(objects, squad)),
      members: group.map(|group| GameInspectRelatives::find(objects, &group.members, Self::LISTED)),
      smart: smart.and_then(|smart| GameInspectRelative::find(objects, smart)),
      schedule: objects.get_schedules().get(id).copied(),
      creature: objects.get_creatures().get(id).copied(),
      damage_model: health
        .get_damage_model(id, (objects, &GameCreatureEquipment { inventory }))
        .map(|model| GameInspectDamageModel::of(&model, (objects, health.get_wounds(id)))),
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
      place: inventory.get_place(id),
      inventory: InventoryOwner::of_class(AlifeClass::from_cls_id(&record.class)).map(|_| GameInspectInventory {
        active_slot: inventory.get_active_slot(id),
        weight_kg: inventory.get_weight(objects, id),
        max_weight_kg: state.get_load(id).max_carry,
      }),
    })
  }
}

impl GameRead for GameInspectRead {
  type Report = GameInspectReport;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameInspectReport {
    let objects: &ObjectRegistry = &stepper.get_state().world.objects;
    let id: Option<ObjectId> = match self.target {
      GameInspectTarget::Id(id) => Some(id),
      GameInspectTarget::Slot(slot) => Self::find_in_slot(objects, slot),
    };

    GameInspectReport {
      target: self.target,
      object: id.and_then(|id| Self::copy(stepper, id)),
    }
  }

  /// Returns the object summary line, or why there is none.
  fn describe(report: GameInspectReport) -> ConsoleAnswer {
    match &report.object {
      Some(object) => ConsoleAnswer::succeed(vec![object.describe_summary()]),
      None => ConsoleAnswer::fail(report.describe_absent()),
    }
  }
}
