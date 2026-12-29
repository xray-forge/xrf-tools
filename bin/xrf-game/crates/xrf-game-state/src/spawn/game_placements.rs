use xrf_error::{XrfError, XrfResult};
use xrf_game_config::ConfigSource;
use xrf_game_graph::GamePatrols;
use xrf_game_objects::{EntityName, ObjectRegistry, PlacementKey, Placements};
use xrf_game_simulation::SimulationCreature;

use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::placement_parts::PlacementParts;

/// Objects that definitions place in the levels of a world graph, with their parts, and the patrols there.
#[derive(Debug, Default)]
pub struct GamePlacements {
  pub placements: Placements,
  pub parts: PlacementParts,
  pub patrols: GamePatrols,
  /// Why placements and patrols are left out, a line for each level that the graph lacks and for each other one.
  pub left_out: Vec<String>,
}

impl GamePlacements {
  /// Creates the objects of a new game, each with the rows that its entity and its item in `definitions` give, changed
  /// by what its placement chooses. A creature starts as one made in play does, from its section of `configs`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error naming a placed creature without a section in `system.ltx`.
  pub fn create_objects(&self, definitions: &GameDefinitions, configs: &dyn ConfigSource) -> XrfResult<ObjectRegistry> {
    let parts: &PlacementParts = &self.parts;
    let mut objects: ObjectRegistry = ObjectRegistry::of_placements(&self.placements);

    for placement in self.placements.iter() {
      let key: &PlacementKey = &placement.key;
      let entity: &EntityName = &placement.entity;
      let Some(id) = objects.find_by_placement(key.as_str()) else {
        continue;
      };

      definitions.entities.fill(&mut objects, id, placement.switching);

      if let Some(r#type) = definitions.creatures.types.get(entity) {
        let creature: SimulationCreature = definitions.entities.read_creature(entity, configs).ok_or_else(|| {
          XrfError::invalid(format!(
            "[placement.{key}] is refused: system.ltx has no section of its creature '{entity}'"
          ))
        })?;

        creature.set_rows(&mut objects, id, Some(r#type));

        if let Some(character) = parts.characters.get(key) {
          character.apply(&mut objects, id);
        }
      }

      if let Some(item) = parts.items.get(key) {
        definitions.items.fill_placed(&mut objects, id, item);
      } else {
        definitions.items.fill_made(&mut objects, id);
      }

      if let Some(visual) = parts.visuals.get(key) {
        objects.set_visual(id, visual.clone());
      }
    }

    Ok(objects)
  }
}
