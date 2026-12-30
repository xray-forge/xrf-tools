use xrf_game_inventory::{HolderSearch, Inventory};
use xrf_game_loop::LoopModelRead;
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};

use crate::model::game_model_key::GameModelKey;
use crate::model::inventory::game_inventory_model_read::GameInventoryModelRead;
use crate::model::search::game_search_model::GameSearchModel;
use crate::state::game_inventory_world::GameInventoryWorld;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

/// Subscribed read of `holder` as `owner` searches it; `None`, which closes the window, once the holder goes offline or
/// `Inventory::check_search` refuses it.
///
/// The check runs each time the key is found, and a refused search has no key. Otherwise the key is the holding, ammo
/// and item tables, the places of the held items, and the holder's position, read directly since the record table
/// changes whenever any object moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameSearchModelRead {
  pub owner: ObjectId,
  pub holder: ObjectId,
}

impl GameSearchModelRead {
  /// Returns whether `owner` may search `holder` now: it is online and the inventory's search rule admits it.
  fn is_admitted(&self, state: &GameState) -> bool {
    let world: GameInventoryWorld<'_> = GameInventoryWorld {
      bodies: &state.world.stores.character_bodies,
      level: &state.level,
    };

    state.world.objects.is_online(self.holder)
      && state
        .get_inventory()
        .check_search(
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
      name: if record.name.is_empty() {
        record.entity.to_string()
      } else {
        record.name.clone()
      },
      position: record.position,
      items: inventory
        .iter_held(objects, holder)
        .filter_map(|item| GameInventoryModelRead::build_item(state, item))
        .collect(),
      path: std::iter::successors(Some(holder), |held| objects.get_parent(*held)).collect(),
      is_own: objects.is_carrying(self.owner, holder),
    })
  }
}
