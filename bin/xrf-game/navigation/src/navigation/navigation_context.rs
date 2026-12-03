use xrf_game_objects::ObjectRegistry;

use crate::locomotion::locomotion::Locomotion;

/// Per-step navigation context: the object registry, read for where objects stand, and locomotion, whose move targets
/// navigation sets.
pub struct NavigationContext<'a> {
  pub objects: &'a ObjectRegistry,
  pub locomotion: &'a mut Locomotion,
}
