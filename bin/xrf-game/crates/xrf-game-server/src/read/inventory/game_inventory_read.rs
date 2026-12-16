use xrf_game_console::ConsoleAnswer;
use xrf_game_inventory::InventoryOwner;
use xrf_game_loop::{LoopModelRead, LoopStepper};
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_game_state::{GameInventoryModelRead, GameState};
use xrf_spawn::AlifeClass;

use crate::read::game_read::GameRead;
use crate::read::inventory::game_inventory_report::GameInventoryReport;

/// `inventory` read: what `owner` holds, the player when `None`, with its weights. It walks the owner's children once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GameInventoryRead {
  pub(crate) owner: Option<u64>,
}

impl GameRead for GameInventoryRead {
  type Report = GameInventoryReport;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameInventoryReport {
    let state: &GameState = stepper.get_state();
    let objects: &ObjectRegistry = &state.world.objects;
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

    GameInventoryReport {
      owner: Some((owner.get_raw(), record.name.clone())),
      inventory: GameInventoryModelRead { owner }.build(state),
      max_walk_kg: (owner == player).then(|| state.static_data.stamina.max_walk_weight + state.get_load(owner).extra),
    }
  }

  fn describe(report: GameInventoryReport) -> ConsoleAnswer {
    match report.describe() {
      Ok(lines) => ConsoleAnswer::succeed(lines),
      Err(reason) => ConsoleAnswer::fail(reason),
    }
  }
}
