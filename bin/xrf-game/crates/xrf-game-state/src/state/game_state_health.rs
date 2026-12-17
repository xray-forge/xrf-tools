use xrf_game_contract::MovementCapabilities;
use xrf_game_health::{CreatureDamageModel, Health, HealthStores};
use xrf_game_objects::ObjectId;
use xrf_game_vitals::Stamina;
use xrf_game_world::{Online, Store};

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

  /// Returns what creature `id`'s stamina and health together let its body do: what its stamina permits, without a run
  /// while it limps on low health.
  pub(crate) fn find_capabilities(
    (stamina, health): (&Store<Stamina, Online>, &HealthStores),
    id: ObjectId,
  ) -> MovementCapabilities {
    let permitted: MovementCapabilities = stamina
      .get(id)
      .map_or_else(MovementCapabilities::default, MovementCapabilities::from);

    MovementCapabilities {
      can_run: permitted.can_run && !health.limping.contains(id),
      ..permitted
    }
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
