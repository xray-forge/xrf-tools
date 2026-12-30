use xrf_game_inventory::{Inventory, ItemPlace};
use xrf_game_loop::LoopModelRead;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::model::equipment::game_equipment_model::GameEquipmentModel;
use crate::model::equipment::game_equipped_item_model::GameEquippedItemModel;
use crate::model::game_model_key::GameModelKey;
use crate::state::game_state::GameState;

/// Subscribed read of the items in `owner`'s slots; empty for an object that holds nothing.
///
/// Keyed by the holding table and the places of all the owner carries, what is fitted to its items included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameEquipmentModelRead {
  pub owner: ObjectId,
}

impl LoopModelRead<GameState> for GameEquipmentModelRead {
  type Model = GameEquipmentModel;
  type Key = GameModelKey;

  fn find_key(&self, state: &GameState) -> GameModelKey {
    let objects: &ObjectRegistry = &state.world.objects;

    GameModelKey::new(
      vec![objects.get_children_stamp()],
      objects
        .iter_carried(self.owner)
        .map(|item| state.world.stores.inventory.places.get_changed_tick(item))
        .collect(),
      state.progress.time.get_tick(),
    )
  }

  fn build(&self, state: &GameState) -> GameEquipmentModel {
    let objects: &ObjectRegistry = &state.world.objects;
    let inventory: Inventory<'_> = state.get_inventory();

    GameEquipmentModel {
      items: inventory
        .list_ready(objects, self.owner)
        .into_iter()
        .filter(|(_, place)| matches!(place, ItemPlace::Slot(_)))
        .filter_map(|(item, _)| {
          Some(GameEquippedItemModel {
            entity: objects.get_entity(item)?.clone(),
            appearance: inventory.find_appearance(objects, item),
          })
        })
        .collect(),
    }
  }
}
