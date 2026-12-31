use xrf_game_contract::CreatureRequests;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::game_action_error::GameActionError;

impl GameObjectApi<'_> {
  /// Adds to the requests of creature `id` with `ask`.
  ///
  /// Each system takes its part at its next step, so one that already stepped this tick takes it in the next.
  ///
  /// # Errors
  ///
  /// Returns an error for an object that is no creature, and for an offline one, whose requests no system takes.
  pub fn request(&mut self, id: ObjectId, ask: impl FnOnce(&mut CreatureRequests)) -> Result<(), GameActionError> {
    let objects: &ObjectRegistry = self.context.objects;
    let object: u64 = id.get_raw();

    if !objects.get_creatures().contains(id) {
      return Err(GameActionError::NotCreature { object });
    }

    if !objects.is_online(id) {
      return Err(GameActionError::Offline { object });
    }

    ask(&mut self.context.requests.get_mut_or_default(id, self.context.tick));

    Ok(())
  }
}
