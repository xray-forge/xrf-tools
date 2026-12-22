use xrf_game_inventory::{HolderSearch, Inventory};
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::state::game_inventory_world::GameInventoryWorld;
use crate::state::game_searchable_holder::GameSearchableHolder;
use crate::state::game_state::GameState;

impl GameState {
  /// The holders `searcher` may search now, in id order, with where each stands: online objects
  /// `Inventory::check_search` admits, within its reach. The `inventory.search` guard is asked only as items move,
  /// so a holder it refuses is offered and each take or put refused.
  pub(crate) fn find_searchable_holders(&self, searcher: ObjectId) -> Vec<GameSearchableHolder> {
    let objects: &ObjectRegistry = &self.world.objects;
    let world: GameInventoryWorld<'_> = GameInventoryWorld {
      bodies: &self.world.stores.character_bodies,
      grid: self.level.navigation_grid.as_ref(),
    };

    objects
      .get_online()
      .iter()
      .filter_map(|(holder, _)| {
        Inventory::check_search(
          objects,
          &world,
          HolderSearch {
            owner: searcher,
            holder,
          },
        )
        .ok()?;

        Some(GameSearchableHolder {
          holder,
          position: objects.get_records().get(holder)?.position,
        })
      })
      .collect()
  }
}
