use xrf_game_objects::ObjectRegistry;

use crate::model::body_model_cache::BodyModelCache;

/// Data for a step of the creature bodies: the object registry, and the cache that body models are read into.
pub struct CreatureBodiesContext<'a> {
  pub objects: &'a ObjectRegistry,
  pub models: &'a mut BodyModelCache,
}
