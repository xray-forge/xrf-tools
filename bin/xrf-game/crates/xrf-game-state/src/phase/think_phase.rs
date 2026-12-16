use xrf_game_behaviour::{AttackContext, AttackController};
use xrf_game_inventory::Inventory;
use xrf_game_loop::LoopTime;

use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

impl GameState {
  /// Creatures' controllers decide what they ask this tick: each creature told to attack aims and pulls its trigger
  /// through its intent and requests.
  pub(crate) fn step_think(&mut self, time: &LoopTime) {
    let GameStores {
      attacks,
      intents,
      requests,
      inventory,
      ..
    } = &mut self.world.stores;
    let inventory: Inventory<'_> = Inventory {
      config: &self.static_data.inventory,
      items: &self.static_data.items,
      stores: inventory,
    };

    AttackController::think(
      time,
      AttackContext {
        orders: attacks,
        objects: &self.world.objects,
        inventory,
        intents,
        requests,
      },
    );
  }
}
