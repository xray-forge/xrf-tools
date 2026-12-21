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
  /// with no creature row. Taking a living creature to no health leaves its death to health's next step, as the
  /// engine's update kills it.
  pub fn set_health(&mut self, id: ObjectId, health: f32) -> bool {
    let Some(was): Option<ObjectCreature> = self.world.objects.get_creatures().get(id).copied() else {
      return false;
    };
    let left: ObjectCreature = ObjectCreature {
      health: health.clamp(Health::MIN_HEALTH, Health::MAX_HEALTH),
    };

    if was.is_alive() && !left.is_alive() {
      self.world.stores.health.killed.insert(id, self.tick, self.tick);
    }

    self.world.objects.set_creature(id, left)
  }

  /// Returns whether creature `id` lives (`game_object:alive()`): it has health left.
  pub fn is_alive(&self, id: ObjectId) -> bool {
    self.world.objects.is_alive(id)
  }
}
