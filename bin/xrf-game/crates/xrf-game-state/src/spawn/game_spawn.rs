use uuid::Uuid;
use xrf_game_graph::{GamePatrols, WorldGraph};
use xrf_game_inventory::ItemDefinitions;
use xrf_game_objects::{ObjectRegistry, PlacementKey, Placements};

use crate::spawn::placement_parts::PlacementParts;

/// Tree spawn read in one pass: its identity, placements and their parts, game graph and patrol paths.
pub struct GameSpawn {
  /// GUID from the spawn's header, which X-Ray matches saves against and recordings name their tree by.
  pub guid: Uuid,
  pub placements: Placements,
  pub parts: PlacementParts,
  pub graph: WorldGraph,
  pub patrols: GamePatrols,
}

impl GameSpawn {
  /// Creates the objects of a new game, each with the rows its parts give. An item starts as a new one of its
  /// definition in `items`, changed by its own part.
  pub fn create_objects(&self, items: &ItemDefinitions) -> ObjectRegistry {
    let parts: &PlacementParts = &self.parts;
    let mut objects: ObjectRegistry = ObjectRegistry::of_placements(&self.placements);

    for placement in self.placements.iter() {
      let key: &PlacementKey = &placement.key;
      let Some(id) = objects.find_by_placement(key.as_str()) else {
        continue;
      };

      items.fill_placed(&mut objects, id, &parts.items.get(key).copied().unwrap_or_default());

      if let Some(visual) = parts.visuals.get(key) {
        objects.set_visual(id, visual.clone());
      }

      if let Some(inventory_box) = parts.boxes.get(key) {
        objects.set_box(id, *inventory_box);
      }

      if let Some(creature) = parts.creatures.get(key) {
        objects.set_creature(id, *creature);
      }

      if let Some(trader) = parts.traders.get(key) {
        objects.set_trader(id, trader.clone());
      }

      if let Some(schedule) = parts.schedules.get(key) {
        objects.set_schedule(id, *schedule);
      }
    }

    objects
  }
}
