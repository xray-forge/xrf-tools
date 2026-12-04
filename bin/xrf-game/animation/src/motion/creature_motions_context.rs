use xrf_game_objects::ObjectRegistry;

/// Per-step creature motions context: the object registry, whose online creatures and places it reads.
pub struct CreatureMotionsContext<'a> {
  pub objects: &'a ObjectRegistry,
}
