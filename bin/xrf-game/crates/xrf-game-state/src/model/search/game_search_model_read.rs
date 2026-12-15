use xrf_game_inventory::{HolderSearch, Inventory};
use xrf_game_loop::LoopModelRead;
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};

use crate::model::game_model_key::GameModelKey;
use crate::model::inventory::game_inventory_model_read::GameInventoryModelRead;
use crate::model::search::game_search_model::GameSearchModel;
use crate::state::game_inventory_world::GameInventoryWorld;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

/// Subscribed read of `holder` as `owner` searches it, for the search window: `None` once the holder goes offline or
/// `Inventory::check_search` refuses it, out of reach or by the search rule, which closes the window. The gate runs
/// each time the key is found, and the key is `None` while it refuses; else it is keyed by the holding, ammo and item
/// tables, the places of what the holder holds and where it stands, read straight as the record table changes whenever
/// any object moves. Its name and section never change for its id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameSearchModelRead {
  pub owner: ObjectId,
  pub holder: ObjectId,
}

impl GameSearchModelRead {
  /// Returns whether `owner` may search `holder` in `state` now: an online holder the inventory's search rule admits.
  fn is_admitted(&self, state: &GameState) -> bool {
    let world: GameInventoryWorld<'_> = GameInventoryWorld {
      movers: &state.world.stores.movers,
      grid: state.level.navigation_grid.as_ref(),
    };

    state.world.objects.is_online(self.holder)
      && Inventory::check_search(
        &state.world.objects,
        &world,
        HolderSearch {
          owner: self.owner,
          holder: self.holder,
        },
      )
      .is_ok()
  }
}

impl LoopModelRead<GameState> for GameSearchModelRead {
  type Model = Option<GameSearchModel>;
  type Key = Option<GameModelKey>;

  fn find_key(&self, state: &GameState) -> Option<GameModelKey> {
    if !self.is_admitted(state) {
      return None;
    }

    let objects: &ObjectRegistry = &state.world.objects;
    let stores: &GameStores = &state.world.stores;

    Some(
      GameModelKey::new(
        vec![
          objects.get_children_stamp(),
          objects.get_ammo().get_stamp(),
          objects.get_items().get_stamp(),
        ],
        objects
          .get_children(self.holder)
          .iter()
          .map(|child| stores.inventory.places.get_changed_tick(*child))
          .collect(),
        state.progress.time.get_tick(),
      )
      .with_values(objects.get_records().get(self.holder).map_or_else(Vec::new, |record| {
        record.position.to_array().map(|axis| u64::from(axis.to_bits())).into()
      })),
    )
  }

  fn build(&self, state: &GameState) -> Option<GameSearchModel> {
    if !self.is_admitted(state) {
      return None;
    }

    let objects: &ObjectRegistry = &state.world.objects;
    let inventory: Inventory<'_> = state.get_inventory();
    let holder: ObjectId = self.holder;
    let record: &ObjectRecord = objects.get_records().get(holder)?;

    Some(GameSearchModel {
      holder,
      name: if record.name.is_empty() {
        record.section.clone()
      } else {
        record.name.clone()
      },
      position: record.position,
      items: objects
        .get_children(holder)
        .iter()
        .filter(|item| inventory.find_config(objects, **item).is_some())
        .map(|item| GameInventoryModelRead::build_item(state, *item, inventory.get_place(*item)))
        .collect(),
    })
  }
}
