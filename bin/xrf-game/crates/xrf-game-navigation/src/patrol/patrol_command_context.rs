use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::formation::formation_slots::FormationSlots;
use crate::navigation::navigation::Navigation;

/// Per-command patrol context: the object registry with the player's id, read to check the object, navigation, whose
/// moves the patrol requests and aborts, and the formation slots a squad's followers take.
pub struct PatrolCommandContext<'a> {
  pub objects: &'a ObjectRegistry,
  pub player: ObjectId,
  pub navigation: &'a mut Navigation,
  pub formation: &'a mut FormationSlots,
}
