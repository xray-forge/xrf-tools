use xrf_game_contract::CreatureType;
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::api::game_query_context::GameQueryContext;
use crate::value::script_value::ScriptValue;

/// Access of a handler that runs before an event: it reads the game and draws, and changes nothing.
///
/// A later handler may still refuse the event, so a change made here could be for something that never happens.
pub struct GameReadApi<'a, 'w> {
  api: &'a mut GameObjectApi<'w>,
}

impl<'a, 'w> GameReadApi<'a, 'w> {
  pub(crate) fn new(api: &'a mut GameObjectApi<'w>) -> Self {
    Self { api }
  }

  /// Returns the game as conditions and value queries read it.
  pub fn get_query_context(&self) -> GameQueryContext<'_> {
    self.api.get_query_context()
  }

  /// Returns the creature that the player plays.
  pub fn get_actor(&self) -> ObjectId {
    self.api.get_actor()
  }

  /// Returns what kind of creature object `id` is, or `None` for no creature.
  pub fn get_creature_type(&self, id: ObjectId) -> Option<CreatureType> {
    self.api.get_creature_type(id)
  }

  /// Returns the value stored on object `id` as `name`, if any.
  pub fn get_value(&self, id: ObjectId, name: &str) -> Option<&ScriptValue> {
    self.api.get_value(id, name)
  }

  pub fn get_tick(&self) -> u64 {
    self.api.get_tick()
  }

  /// Returns the next draw in [0, 1), as [`GameObjectApi::draw`].
  pub fn draw(&mut self) -> f64 {
    self.api.draw()
  }
}
