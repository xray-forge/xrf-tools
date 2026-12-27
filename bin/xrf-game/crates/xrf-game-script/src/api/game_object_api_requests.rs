use xrf_game_contract::CreatureRequests;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::api::game_object_api::GameObjectApi;

impl GameObjectApi<'_> {
  /// Adds to the requests of creature `id` with `ask`; `false` for an offline object, whose requests no system
  /// takes, and for one that is no creature.
  ///
  /// Each system takes its part at its next step, so one that already stepped this tick takes it in the next.
  pub fn request(&mut self, id: ObjectId, ask: impl FnOnce(&mut CreatureRequests)) -> bool {
    let objects: &ObjectRegistry = self.context.objects;

    if !objects.is_online(id) || !objects.get_creatures().contains(id) {
      return false;
    }

    ask(&mut self.context.requests.get_mut_or_default(id, self.context.tick));

    true
  }
}
