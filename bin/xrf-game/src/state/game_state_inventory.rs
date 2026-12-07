use xrf_game_inventory::{Inventory, InventoryCommand, InventoryConfig, InventoryMut, InventoryRefusal};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_vitals::{StaminaLoad, WornPowerLoss};
use xrf_game_world::GameWorld;

use crate::state::game_inventory_world::GameInventoryWorld;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

impl GameState {
  /// A read of every owner's inventory as it stands.
  pub(crate) fn get_inventory(&self) -> Inventory<'_> {
    Inventory {
      config: &self.static_data.inventory,
      items: &self.static_data.items,
      stores: &self.world.stores.inventory,
    }
  }

  /// Applies an inventory `command` at the current tick, owners' eyes their movers' cameras and the ground the level's
  /// AI map.
  pub(crate) fn apply_inventory(&mut self, command: InventoryCommand) -> Result<(), InventoryRefusal> {
    let GameWorld { objects, stores, .. } = &mut self.world;
    let GameStores { movers, inventory, .. } = stores;
    let world: GameInventoryWorld<'_> = GameInventoryWorld {
      movers,
      grid: self.level.navigation_grid.as_ref(),
    };

    InventoryMut {
      config: &self.static_data.inventory,
      items: &self.static_data.items,
      stores: inventory,
      tick: self.progress.time.get_tick(),
    }
    .apply(command, (objects, &world))
  }

  /// Returns what `owner` carries and wears by `inventory`, which stamina weighs before the owner moves.
  pub(crate) fn find_load((inventory, objects): (Inventory<'_>, &ObjectRegistry), owner: ObjectId) -> StaminaLoad {
    let worn = |slot: u8| -> Option<f32> { inventory.find_worn(objects, (owner, slot))?.power_loss };

    StaminaLoad {
      carried: inventory.get_weight(objects, owner),
      max_carry: inventory.get_max_weight(objects, owner),
      extra: inventory.get_extra_weight(objects, owner),
      worn: WornPowerLoss {
        outfit: worn(InventoryConfig::OUTFIT_SLOT),
        helmet: worn(InventoryConfig::HELMET_SLOT),
        backpack: worn(InventoryConfig::BACKPACK_SLOT),
      },
    }
  }
}
