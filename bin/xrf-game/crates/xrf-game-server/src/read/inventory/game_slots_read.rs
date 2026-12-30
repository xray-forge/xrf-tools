use xrf_game_console::ConsoleAnswer;
use xrf_game_inventory::CreatureInventoryDefinition;
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_state::GameState;

use crate::read::game_read::GameRead;
use crate::read::inventory::game_slots_report::GameSlotsReport;

/// Read of `inventory slots`: the slots that the definition of `owner`, the player when `None`, gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GameSlotsRead {
  pub(crate) owner: Option<u64>,
}

impl GameRead for GameSlotsRead {
  type Report = GameSlotsReport;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameSlotsReport {
    let state: &GameState = stepper.get_state();
    let objects: &ObjectRegistry = &state.world.objects;
    let owner: Option<ObjectId> = self.owner.map_or(Some(state.world.player), ObjectId::of_raw);
    let found: Option<(ObjectId, &CreatureInventoryDefinition)> =
      owner.and_then(|owner| Some((owner, state.get_inventory().find_inventory(objects, owner)?)));

    let Some((owner, inventory)) = found else {
      return GameSlotsReport::default();
    };

    GameSlotsReport {
      owner: objects
        .get_records()
        .get(owner)
        .map(|record| (owner.get_raw(), record.name.clone())),
      slots: state
        .get_inventory()
        .config
        .declared_slots
        .iter()
        .filter_map(|(name, slot)| Some((String::from(name), *inventory.slots.get(name)?, slot.clone())))
        .collect(),
    }
  }

  fn describe(report: GameSlotsReport) -> ConsoleAnswer {
    match report.describe() {
      Ok(lines) => ConsoleAnswer::succeed(lines),
      Err(reason) => ConsoleAnswer::fail(reason),
    }
  }
}
