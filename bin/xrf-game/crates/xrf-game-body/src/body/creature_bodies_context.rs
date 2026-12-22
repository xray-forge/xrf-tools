use xrf_game_objects::ObjectRegistry;

use crate::model::body_model_cache::BodyModelCache;

/// Per-step creature bodies context: the object registry, whose online creatures and their visuals it reads, and the
/// cache their body models are read into.
pub struct CreatureBodiesContext<'a> {
  pub objects: &'a ObjectRegistry,
  pub models: &'a mut BodyModelCache,
}
