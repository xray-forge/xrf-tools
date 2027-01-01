use xrf_game_relations::Relations;

use crate::state::game_state::GameState;

impl GameState {
  /// Returns read access to how the game's creatures and squads regard each other.
  pub fn get_relations(&self) -> Relations<'_> {
    Relations {
      definitions: &self.static_data.relations,
      species: &self.static_data.creature_species,
      factions: &self.world.stores.factions,
      objects: &self.world.objects,
    }
  }
}
