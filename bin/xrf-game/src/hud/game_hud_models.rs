use std::sync::Arc;

use xrf_game_loop::{GameLoop, LoopModel, LoopSubscription};
use xrf_game_objects::ObjectId;
use xrf_game_state::{
  GameConditionModel, GameConditionModelRead, GameInventoryModel, GameInventoryModelRead, GameState, GameWeaponModel,
  GameWeaponModelRead,
};

/// The models the HUD shows while a game plays, subscribed to as the game starts and let go with it: the player's
/// drawn firearm, its condition and its inventory, whose quick slots the HUD lists and which the inventory window and
/// the drop key read too.
#[derive(Debug)]
pub(crate) struct GameHudModels {
  weapon: LoopSubscription<Option<GameWeaponModel>>,
  condition: LoopSubscription<Option<GameConditionModel>>,
  inventory: LoopSubscription<GameInventoryModel>,
}

impl GameHudModels {
  /// Subscribes to `game_loop`'s models of `player` the HUD shows.
  pub(crate) fn subscribe(game_loop: &GameLoop<GameState>, player: ObjectId) -> Self {
    Self {
      weapon: game_loop.subscribe(GameWeaponModelRead),
      condition: game_loop.subscribe(GameConditionModelRead),
      inventory: game_loop.subscribe(GameInventoryModelRead { owner: player }),
    }
  }

  /// Returns the latest model of the drawn firearm; `None` until the loop took the subscription.
  pub(crate) fn get_weapon(&self) -> Option<Arc<LoopModel<Option<GameWeaponModel>>>> {
    self.weapon.get_latest()
  }

  /// Returns the latest model of the player's condition; `None` until the loop took the subscription.
  pub(crate) fn get_condition(&self) -> Option<Arc<LoopModel<Option<GameConditionModel>>>> {
    self.condition.get_latest()
  }

  /// Returns the latest model of the player's inventory; `None` until the loop took the subscription.
  pub(crate) fn get_inventory(&self) -> Option<Arc<LoopModel<GameInventoryModel>>> {
    self.inventory.get_latest()
  }
}
