use xrf_game_objects::ObjectRegistry;

use crate::hit_box::hit_box_cache::HitBoxCache;

/// Per-step creature bodies context: the object registry, whose online creatures and their visuals it reads, and the
/// cache their hitbox sets are read into.
pub struct CreatureBodiesContext<'a> {
  pub objects: &'a ObjectRegistry,
  pub hit_boxes: &'a mut HitBoxCache,
}
