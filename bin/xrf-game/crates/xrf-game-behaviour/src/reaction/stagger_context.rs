use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_contract::Hit;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};
use xrf_game_world::{Online, RandomStreams, Store};

use crate::reaction::creature_stagger_definition::CreatureStaggerDefinition;
use crate::reaction::stagger::Stagger;

/// Input and output of a stagger step.
pub struct StaggerContext<'a> {
  /// Stagger definitions of creatures by entity; a creature without one never staggers.
  pub definitions: &'a BTreeMap<EntityName, Arc<CreatureStaggerDefinition>>,
  /// Hits of the tick, already taken from health.
  pub hits: &'a [Hit],
  /// Creatures requested to stagger, regardless of their hits.
  pub asked: &'a [ObjectId],
  pub staggers: &'a mut Store<Stagger, Online>,
  pub objects: &'a ObjectRegistry,
  pub random: &'a mut RandomStreams,
  /// Returns whether a creature is on its feet and may stagger.
  pub is_standing: &'a dyn Fn(ObjectId) -> bool,
  /// Returns the length in seconds of a creature's motion, or `None` when its visual lacks it.
  pub find_length: &'a dyn Fn(ObjectId, &str) -> Option<f32>,
}
