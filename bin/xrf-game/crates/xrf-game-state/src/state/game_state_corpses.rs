use xrf_game_death::{BodyRelease, BodyReleaseScene, DeathReleaseGuard};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_math::glam::Vec3;

use crate::state::game_state::GameState;

impl GameState {
  /// Registers the dead stalker `body` as a corpse, as xrf-engine's `ReleaseBodyManager` does, unless it may never be
  /// released.
  ///
  /// When more corpses lie than the cap allows, the farthest releasable one is released ([`BodyRelease`]). A body is
  /// releasable when it has no story id and no kept item, and the `death.can_release` hook agrees.
  pub(crate) fn register_corpse(&mut self, body: ObjectId, time: &LoopTime) {
    let objects: &ObjectRegistry = &self.world.objects;
    let guard: &DeathReleaseGuard = self.hooks.death.can_release.get();
    let can_release =
      |body: ObjectId| BodyRelease::can_release(objects, &self.static_data.death_loot, body) && guard(objects, body);

    if !can_release(body) || !self.world.stores.corpses.register(body, time.tick) {
      return;
    }

    if self.world.stores.corpses.len() <= self.static_data.body_release.max_bodies {
      return;
    }

    let scene: BodyReleaseScene<'_> = BodyReleaseScene {
      objects,
      config: &self.static_data.body_release,
      player: objects
        .get_place(self.world.player)
        .map_or(Vec3::ZERO, |place| place.position),
      tick: time.tick,
      step: time.step,
      can_release: &can_release,
    };
    let released: Vec<ObjectId> = BodyRelease::pick(&mut self.world.stores.corpses, &scene);

    for corpse in &released {
      log::debug!(
        "Releasing corpse '{}', past {} corpses",
        objects
          .get_records()
          .get(*corpse)
          .map_or("", |record| record.name.as_str()),
        self.static_data.body_release.max_bodies
      );
    }

    for corpse in released {
      self.world.objects.release(corpse);
    }
  }
}
