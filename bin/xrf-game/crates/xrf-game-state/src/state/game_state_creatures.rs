use xrf_game_contract::CreatureType;
use xrf_game_objects::ObjectId;

use crate::state::game_state::GameState;

impl GameState {
  /// Returns the type of creature `id`, or `None` for any other object. Most objects have no creature row, so it is
  /// asked for before the entity's type.
  pub(crate) fn find_creature_type(&self, id: ObjectId) -> Option<CreatureType> {
    self.world.objects.get_creatures().get(id)?;
    self.static_data.creature_types.find(&self.world.objects, id)
  }
}
