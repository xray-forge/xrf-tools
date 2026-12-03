use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::navigation::navigation::Navigation;

/// Per-command patrol context: the object registry with the player's id, read to check the object, and navigation,
/// whose moves the patrol requests and aborts.
pub struct PatrolCommandContext<'a> {
  pub objects: &'a ObjectRegistry,
  pub player: ObjectId,
  pub navigation: &'a mut Navigation,
}
