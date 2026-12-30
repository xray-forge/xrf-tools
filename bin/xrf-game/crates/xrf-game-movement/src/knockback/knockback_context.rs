use xrf_collections::OrderedMap;
use xrf_game_contract::{Hit, HitKind};
use xrf_game_objects::{EntityName, ObjectId};
use xrf_math::glam::Vec3;

use crate::knockback::body_build::BodyBuild;
use crate::knockback::knockback_rule::KnockbackRule;
use crate::knockdown::knockdown_context::KnockdownContext;

/// Inputs of a knockback step and the bodies it moves.
pub struct KnockbackContext<'a> {
  /// Hits of the tick, already taken from their targets' health.
  pub hits: &'a [Hit],
  /// Creatures to knock down regardless of hits, each with a velocity change in m/s.
  pub asked: &'a OrderedMap<ObjectId, Vec3>,
  pub knockdown: KnockdownContext<'a>,
  /// Returns the rule of the damage type of a hit.
  pub get_rule: &'a dyn Fn(HitKind) -> KnockbackRule,
  /// Returns the build of the creatures of an entity, or of a man for `None`.
  pub get_build: &'a dyn Fn(Option<&EntityName>) -> BodyBuild,
  /// Returns the ragdoll part that holds a creature's bone of the given name.
  pub find_part: &'a dyn Fn(ObjectId, &str) -> Option<usize>,
}
