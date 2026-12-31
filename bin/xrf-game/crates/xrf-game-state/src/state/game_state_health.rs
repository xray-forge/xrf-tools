use xrf_game_contract::{Hit, MovementCapabilities};
use xrf_game_health::{CreatureDamageModel, CreatureHarm, CreatureLimp, Health, HealthOverrides, HealthStores};
use xrf_game_objects::ObjectId;
use xrf_game_vitals::Stamina;
use xrf_game_world::{Online, Store};

use crate::hit::game_creature_equipment::GameCreatureEquipment;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

impl GameState {
  /// Returns a view of every creature's health.
  pub fn get_health(&self) -> Health<'_> {
    Health::new(
      &self.static_data.health,
      Some(self.get_health_overrides()),
      &self.world.stores.health,
    )
  }

  /// Returns the values that the difficulties set for how the player takes hits.
  pub(crate) fn get_health_overrides(&self) -> HealthOverrides<'_> {
    self.difficulty.get_health_overrides(self.world.player)
  }

  /// Updates the limp of each online creature from the health and stamina the tick left it ([`Health::limp`]).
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

  /// Returns the movement creature `id`'s stamina permits, without running while it limps.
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

  /// Returns the damage model of creature `id` with the armour it wears now; `None` for an object whose hits
  /// are dropped ([`Health::get_damage_model`]).
  pub fn get_damage_model(&self, id: ObjectId) -> Option<CreatureDamageModel<'_>> {
    self.get_health().get_damage_model(
      id,
      &self.world.objects,
      &GameCreatureEquipment::new(&self.static_data, &self.world.stores.inventory),
    )
  }

  /// Returns the effect that `hit` would have on its target now; `None` for a target whose hits are dropped
  /// ([`Health::preview`]).
  pub fn preview_hit(&self, hit: &Hit) -> Option<CreatureHarm> {
    self.read_attributes(hit.target, |values| {
      self.get_health().preview(
        hit,
        &self.world.objects,
        &GameCreatureEquipment::new(&self.static_data, &self.world.stores.inventory),
        &values,
      )
    })
  }
}
