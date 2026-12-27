use xrf_game_contract::CreatureRequests;
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;

impl GameObjectApi<'_> {
  /// Adds to the requests of creature `id` with `ask`; `false` without a creature row.
  ///
  /// Each system takes its part at its next step, so one that already stepped this tick takes it in the next.
  pub fn request(&mut self, id: ObjectId, ask: impl FnOnce(&mut CreatureRequests)) -> bool {
    if !self.context.objects.get_creatures().contains(id) {
      return false;
    }

    ask(&mut self.context.requests.get_mut_or_default(id, self.context.tick));

    true
  }
}
