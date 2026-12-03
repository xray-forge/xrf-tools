use xrf_game_objects::ObjectRegistry;

use crate::navigation::navigation::Navigation;

/// Formation context: the object registry, read for where commanders and followers stand, and navigation, whose moves
/// the followers request and whose commanders' requests they read.
pub struct FormationContext<'a> {
  pub objects: &'a ObjectRegistry,
  pub navigation: &'a mut Navigation,
}
