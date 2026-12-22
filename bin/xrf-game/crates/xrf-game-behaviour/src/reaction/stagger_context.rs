use xrf_game_contract::Hit;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{Online, RandomStreams, Store};

use crate::reaction::stagger::Stagger;
use crate::reaction::stagger_configs::StaggerConfigs;

/// What a step of staggers reads and the rows it writes.
pub struct StaggerContext<'a> {
  pub configs: &'a StaggerConfigs,
  /// The tick's hits, which took their health before.
  pub hits: &'a [Hit],
  /// The creatures asked to stagger, whatever wore them down.
  pub asked: &'a [ObjectId],
  pub staggers: &'a mut Store<Stagger, Online>,
  pub objects: &'a ObjectRegistry,
  pub random: &'a mut RandomStreams,
  /// Whether a creature stands on its feet, so it may stagger.
  pub is_standing: &'a dyn Fn(ObjectId) -> bool,
  /// Returns the seconds a creature's motion of a name plays for; `None` for one its visual lacks.
  pub find_length: &'a dyn Fn(ObjectId, &str) -> Option<f32>,
}
