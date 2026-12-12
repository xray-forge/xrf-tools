use xrf_game_console::ConsoleAnswer;
use xrf_game_inventory::{Inventory, InventoryOwner};
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_game_vitals::StaminaLoad;
use xrf_spawn::AlifeClass;

use crate::read::game_read::GameRead;
use crate::read::inventory::game_inventory_report::GameInventoryReport;
use crate::read::inventory::game_inventory_row::GameInventoryRow;
use crate::state::game_state::GameState;

/// `inventory` read: what `owner` holds, the player when `None`, with its weights. It walks the owner's children once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GameInventoryRead {
  pub owner: Option<u64>,
}

impl GameRead for GameInventoryRead {
  type Report = GameInventoryReport;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameInventoryReport {
    let state: &GameState = stepper.get_state();
    let objects: &ObjectRegistry = &state.world.objects;
    let inventory: Inventory<'_> = state.get_inventory();
    let player: ObjectId = state.world.player;
    let owner: ObjectId = match self.owner {
      None => player,
      Some(raw) => match ObjectId::of_raw(raw) {
        Some(owner) => owner,
        None => return GameInventoryReport::default(),
      },
    };
    let Some(record): Option<&ObjectRecord> = objects.get_records().get(owner) else {
      return GameInventoryReport::default();
    };

    if InventoryOwner::of_class(AlifeClass::from_cls_id(&record.class)).is_none() {
      return GameInventoryReport::default();
    }

    // Its carry limits as stamina weighs them, boosts included.
    let load: StaminaLoad = state.get_load(owner);

    GameInventoryReport {
      owner: Some((owner.get_raw(), record.name.clone())),
      rows: inventory
        .list(objects, owner)
        .into_iter()
        .map(|(item, place)| GameInventoryRow {
          id: item.get_raw(),
          section: objects
            .get_records()
            .get(item)
            .map(|item| item.section.clone())
            .unwrap_or_default(),
          place,
          weight_kg: inventory.get_item_weight(objects, item),
          uses_left: inventory
            .find_config(objects, item)
            .and_then(|config| config.usage.as_ref())
            .map(|_| inventory.get_uses_left(objects, item)),
        })
        .collect(),
      active_slot: inventory.get_active_slot(owner),
      quick: state.get_quick_frames(owner),
      weight_kg: inventory.get_weight(objects, owner),
      max_weight_kg: load.max_carry,
      max_walk_kg: (owner == player).then_some(state.static_data.stamina.max_walk_weight + load.extra),
    }
  }

  fn describe(report: GameInventoryReport) -> ConsoleAnswer {
    match report.describe() {
      Ok(lines) => ConsoleAnswer::succeed(lines),
      Err(reason) => ConsoleAnswer::fail(reason),
    }
  }
}
