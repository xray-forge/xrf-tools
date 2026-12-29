use uuid::Uuid;
use xrf_game_graph::{GamePatrols, WorldGraph};
use xrf_game_objects::{ObjectRegistry, Placement, PlacementKey, Placements};

use crate::spawn::game_definitions::GameDefinitions;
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
  /// Creates the objects of a new game, each with the rows that its entity and its item in `definitions` give, changed
  /// by what its placement chooses.
  pub fn create_objects(&self, definitions: &GameDefinitions) -> ObjectRegistry {
    let parts: &PlacementParts = &self.parts;
    let mut objects: ObjectRegistry = ObjectRegistry::of_placements(&self.placements);

    for placement in self.placements.iter() {
      let key: &PlacementKey = &placement.key;
      let Some(id) = objects.find_by_placement(key.as_str()) else {
        continue;
      };

      definitions.entities.fill(&mut objects, id, placement.switching);

      if let Some(item) = parts.items.get(key) {
        definitions.items.fill_placed(&mut objects, id, item);
      } else {
        definitions.items.fill_made(&mut objects, id);
      }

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
    }

    objects
  }

  /// Returns a line telling of the placements whose entity `definitions` do not declare; `None` when all are.
  pub(crate) fn describe_undeclared(&self, definitions: &GameDefinitions) -> Option<String> {
    let mut undeclared = self
      .placements
      .iter()
      .filter(|placement| definitions.entities.get(&placement.entity).is_none());
    let first: &Placement = undeclared.next()?;

    Some(format!(
      "{} placements name an entity that nothing declares, so their objects do nothing; the first is '{}' of '{}'",
      1 + undeclared.count(),
      first.key,
      first.entity
    ))
  }
}
