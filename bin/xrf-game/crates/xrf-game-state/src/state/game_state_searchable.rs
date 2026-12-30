use xrf_game_inventory::{HolderSearch, Inventory, SearchedHolder};
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::state::game_inventory_world::GameInventoryWorld;
use crate::state::game_searchable_holder::GameSearchableHolder;
use crate::state::game_state::GameState;

impl GameState {
  /// Returns the holders `searcher` may search now, in id order: online objects within reach that
  /// `Inventory::check_search` admits. An item that holds others is not among them, as the use key takes it.
  ///
  /// The `inventory.search` guard runs only when items move, so a holder it refuses is listed here and each take or put
  /// is refused.
  pub(crate) fn find_searchable_holders(&self, searcher: ObjectId) -> Vec<GameSearchableHolder> {
    let objects: &ObjectRegistry = &self.world.objects;
    let inventory: Inventory<'_> = self.get_inventory();
    let world: GameInventoryWorld<'_> = GameInventoryWorld {
      bodies: &self.world.stores.character_bodies,
      level: &self.level,
    };

    objects
      .get_online()
      .iter()
      .filter_map(|(holder, _)| {
        let found: SearchedHolder = inventory
          .check_search(
            objects,
            &world,
            HolderSearch {
              owner: searcher,
              holder,
            },
          )
          .ok()?;

        if matches!(found, SearchedHolder::Item { .. }) {
          return None;
        }

        Some(GameSearchableHolder {
          holder,
          position: objects.get_records().get(holder)?.position,
        })
      })
      .collect()
  }
}
