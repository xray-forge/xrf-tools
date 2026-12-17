use xrf_game_health::{CreatureDamageModel, Health};
use xrf_game_objects::ObjectId;

use crate::hit::game_creature_equipment::GameCreatureEquipment;
use crate::state::game_state::GameState;

impl GameState {
  /// A read of every creature's health as it stands, with the visuals read so far.
  pub fn get_health(&self) -> Health<'_> {
    Health::new(
      &self.static_data.health,
      self.caches.peek_health_visuals(),
      &self.world.stores.health,
    )
  }

  /// Returns what weighs creature `id`'s hits now, in what it wears as the inventory places it; `None` for an object
  /// whose hits are dropped ([`Health::get_damage_model`]).
  pub fn get_damage_model(&self, id: ObjectId) -> Option<CreatureDamageModel<'_>> {
    self.get_health().get_damage_model(
      id,
      (
        &self.world.objects,
        &GameCreatureEquipment::new(&self.static_data, &self.world.stores.inventory),
      ),
    )
  }
}
