use xrf_game_contract::MovementCapabilities;
use xrf_game_health::{CreatureDamageModel, CreatureLimp, Health, HealthStores};
use xrf_game_objects::ObjectId;
use xrf_game_vitals::Stamina;
use xrf_game_world::{Online, Store};

use crate::hit::game_creature_equipment::GameCreatureEquipment;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

impl GameState {
  /// A read of every creature's health as it stands, with the visuals read so far.
  pub fn get_health(&self) -> Health<'_> {
    Health::new(
      &self.static_data.health,
      self.caches.peek_health_visuals(),
      &self.world.stores.health,
    )
  }

  /// Has each online creature limp by the health and the stamina the tick left it with ([`Health::limp`]).
  pub(crate) fn step_limp(&mut self, tick: u64) {
    let GameStores { health, stamina, .. } = &mut self.world.stores;
    let limp: CreatureLimp = CreatureLimp {
      begin: self.static_data.stamina.limp_begin,
      end: self.static_data.stamina.limp_end,
    };

    Health::limp(
      &self.static_data.health,
      health,
      &self.world.objects,
      |id| stamina.get(id).map(|row| (row.get_value(), limp)),
      tick,
    );
  }

  /// Returns what creature `id`'s stamina and health together let its body do: what its stamina permits, without a run
  /// while it limps.
  pub(crate) fn find_capabilities(
    stamina: &Store<Stamina, Online>,
    health: &HealthStores,
    id: ObjectId,
  ) -> MovementCapabilities {
    let permitted: MovementCapabilities = stamina
      .get(id)
      .map_or_else(MovementCapabilities::default, MovementCapabilities::from);

    MovementCapabilities {
      can_run: !health.limping.contains(id),
      ..permitted
    }
  }

  /// Returns what weighs creature `id`'s hits now, in what it wears as the inventory places it; `None` for an object
  /// whose hits are dropped ([`Health::get_damage_model`]).
  pub fn get_damage_model(&self, id: ObjectId) -> Option<CreatureDamageModel<'_>> {
    self.get_health().get_damage_model(
      id,
      &self.world.objects,
      &GameCreatureEquipment::new(&self.static_data, &self.world.stores.inventory),
    )
  }
}
