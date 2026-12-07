use xrf_game_health::Health;
use xrf_game_objects::{ObjectCreature, ObjectId};

use crate::script::game_object_api::GameObjectApi;

impl GameObjectApi<'_> {
  /// Returns creature `id`'s health (`game_object.health`); `None` for an object with no creature row.
  pub fn get_health(&self, id: ObjectId) -> Option<f32> {
    self
      .world
      .objects
      .get_creatures()
      .get(id)
      .map(|creature| creature.health)
  }

  /// Sets creature `id`'s health at once (`game_object.health = ...`), held within its bounds; false for an object
  /// with no creature row. Taking a living creature to no health leaves its death to health's next step, as monolith's
  /// update kills it.
  pub fn set_health(&mut self, id: ObjectId, health: f32) -> bool {
    let Some(was): Option<f32> = self.get_health(id) else {
      return false;
    };
    let health: f32 = health.clamp(Health::MIN_HEALTH, Health::MAX_HEALTH);

    if was > 0.0 && health <= 0.0 {
      self.world.stores.health.killed.insert(id, self.tick, self.tick);
    }

    self.world.objects.set_creature(id, ObjectCreature { health })
  }

  /// Returns whether creature `id` lives (`game_object:alive()`): it has health left.
  pub fn is_alive(&self, id: ObjectId) -> bool {
    self.get_health(id).is_some_and(|health| health > 0.0)
  }
}
