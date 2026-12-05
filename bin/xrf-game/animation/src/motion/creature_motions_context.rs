use xrf_game_objects::ObjectRegistry;

/// Per-step creature motions context: the object registry, whose online creatures, places and health it reads, and
/// the game's seed, which keys each death motion's draw.
pub struct CreatureMotionsContext<'a> {
  pub objects: &'a ObjectRegistry,
  pub seed: u64,
}
