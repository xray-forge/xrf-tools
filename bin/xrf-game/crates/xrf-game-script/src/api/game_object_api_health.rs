use xrf_game_health::Health;
use xrf_game_objects::{ObjectCreature, ObjectId};

use crate::api::game_object_api::GameObjectApi;

impl GameObjectApi<'_> {
  /// Returns the health of creature `id` (`game_object.health`); `None` without a creature row.
  pub fn get_health(&self, id: ObjectId) -> Option<f32> {
    self
      .context
      .objects
      .get_creatures()
      .get(id)
      .map(|creature| creature.health)
  }

  /// Sets the health of creature `id` at once (`game_object.health = ...`), clamped to its bounds; `false` without a
  /// creature row.
  ///
  /// A creature set to zero health dies in the next health step, as the engine's update kills it.
  pub fn set_health(&mut self, id: ObjectId, health: f32) -> bool {
    let Some(was): Option<ObjectCreature> = self.context.objects.get_creatures().get(id).copied() else {
      return false;
    };
    let left: ObjectCreature = ObjectCreature {
      health: health.clamp(Health::MIN_HEALTH, Health::MAX_HEALTH),
    };

    if was.is_alive() && !left.is_alive() {
      self.context.killed.insert(id, self.context.tick, self.context.tick);
    }

    self.context.objects.set_creature(id, left)
  }

  /// Returns whether creature `id` has health left (`game_object:alive()`).
  pub fn is_alive(&self, id: ObjectId) -> bool {
    self.context.objects.is_alive(id)
  }
}
