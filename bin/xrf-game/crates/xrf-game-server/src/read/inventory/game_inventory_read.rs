use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::{LoopModelRead, LoopStepper};
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_game_state::{GameInventoryModelRead, GameState};

use crate::read::game_read::GameRead;
use crate::read::inventory::game_inventory_report::GameInventoryReport;

/// Read of `inventory`: the items and weights of `owner`, the player when `None`, or what is in an item, as a bag.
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

    let is_item: bool = state.get_inventory().find_inventory(objects, owner).is_none();

    if is_item && !state.get_inventory().is_holder(objects, owner) {
      return GameInventoryReport::default();
    }

    GameInventoryReport {
      owner: Some((owner.get_raw(), record.name.clone())),
      is_item,
      inventory: GameInventoryModelRead { owner }.build(state),
      money: state.get_inventory().get_money(owner),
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
