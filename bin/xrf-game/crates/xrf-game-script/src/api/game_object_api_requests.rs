use xrf_game_contract::CreatureRequests;
use xrf_game_effects::EffectRequest;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::api::game_object_api::GameObjectApi;
use crate::function::creature::creature_error::CreatureError;

impl GameObjectApi<'_> {
  /// Adds to the requests of creature `id` with `ask`.
  ///
  /// Each system takes its part at its next step, so one that already stepped this tick takes it in the next.
  ///
  /// # Errors
  ///
  /// Returns an error for an object that is no creature, and for an offline one, whose requests no system takes.
  pub fn request(&mut self, id: ObjectId, ask: impl FnOnce(&mut CreatureRequests)) -> Result<(), CreatureError> {
    self.ensure_online_creature(id)?;

    ask(&mut self.context.requests.get_mut_or_default(id, self.context.tick));

    Ok(())
  }

  /// Asks for `change` of the effects on creature `id`, which their next step makes.
  ///
  /// # Errors
  ///
  /// Returns an error for an object that is no living creature online.
  pub(crate) fn request_effect(&mut self, id: ObjectId, change: EffectRequest) -> Result<(), CreatureError> {
    self.ensure_living(id)?;

    self
      .context
      .effects
      .requests
      .get_mut_or_default(id, self.context.tick)
      .requests
      .push(change);

    Ok(())
  }

  /// Checks that `id` is a creature online, dead or alive.
  ///
  /// # Errors
  ///
  /// Returns an error for an object that is no creature or is offline.
  pub(crate) fn ensure_online_creature(&self, id: ObjectId) -> Result<(), CreatureError> {
    let objects: &ObjectRegistry = self.context.objects;
    let object: u64 = id.get_raw();

    if !objects.get_creatures().contains(id) {
      return Err(CreatureError::NotCreature { object });
    }

    if !objects.is_online(id) {
      return Err(CreatureError::Offline { object });
    }

    Ok(())
  }

  /// Checks that `id` is a living creature online.
  ///
  /// # Errors
  ///
  /// Returns an error for an object that is no creature, is offline or is dead.
  pub(crate) fn ensure_living(&self, id: ObjectId) -> Result<(), CreatureError> {
    self.ensure_online_creature(id)?;

    if !self.context.objects.is_alive(id) {
      return Err(CreatureError::Dead { object: id.get_raw() });
    }

    Ok(())
  }
}
