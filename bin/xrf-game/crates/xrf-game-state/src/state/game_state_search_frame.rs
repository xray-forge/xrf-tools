use xrf_game_inventory::{HolderSearch, Inventory};
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};

use crate::state::game_inventory_world::GameInventoryWorld;
use crate::state::game_search_frame::GameSearchFrame;
use crate::state::game_state::GameState;

impl GameState {
  /// The holders the player may search now, in id order: online objects `Inventory::check_search` admits, within its
  /// reach, each with what it holds. The `inventory.search` guard is asked only as an item moves, so a holder it refuses
  /// is offered and each take or put refused.
  pub(crate) fn get_search_frames(&self) -> Vec<GameSearchFrame> {
    let objects: &ObjectRegistry = &self.world.objects;
    let player: ObjectId = self.world.player;
    let world: GameInventoryWorld<'_> = GameInventoryWorld {
      movers: &self.world.stores.movers,
      grid: self.level.navigation_grid.as_ref(),
    };
    let inventory: Inventory<'_> = self.get_inventory();

    objects
      .get_online()
      .iter()
      .filter_map(|(holder, _)| {
        Inventory::check_search(objects, &world, HolderSearch { owner: player, holder }).ok()?;

        let record: &ObjectRecord = objects.get_records().get(holder)?;

        Some(GameSearchFrame {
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
            .map(|item| self.get_item_frame(*item, inventory.get_place(*item)))
            .collect(),
        })
      })
      .collect()
  }
}
