use xrf_game_inventory::InventoryMut;
use xrf_game_objects::{EntityName, ObjectId, ObjectPlace, ObjectRegistry};

use crate::api::spawn_error::SpawnError;

/// Creation of creatures in play. It takes more of the game than scripts are lent: its configs, characters, their
/// hooks and supplies.
pub trait CreatureSpawner {
  /// Creates a monster or stalker of `entity` online at `place` at full health, a stalker with a character and its
  /// supplies.
  ///
  /// # Errors
  ///
  /// Returns the reason it cannot be made, creating nothing.
  fn spawn(
    &mut self,
    objects: &mut ObjectRegistry,
    inventory: &mut InventoryMut<'_>,
    entity: &EntityName,
    place: ObjectPlace,
  ) -> Result<ObjectId, SpawnError>;
}
