use xrf_collections::OrderedMap;
use xrf_game_contract::Hit;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::knockback::body_build::BodyBuild;
use crate::knockdown::knockdown_context::KnockdownContext;

/// What a knockback step reads and the bodies it moves.
pub struct KnockbackContext<'a> {
  /// The tick's hits, which took their health before.
  pub hits: &'a [Hit],
  /// The creatures asked to fall, each by a change of velocity in m/s.
  pub asked: &'a OrderedMap<ObjectId, Vec3>,
  pub knockdown: KnockdownContext<'a>,
  /// Returns the build of a creature section.
  pub get_build: &'a dyn Fn(&str) -> BodyBuild,
  /// Returns the part of a creature's ragdoll its bone of a name is of.
  pub find_part: &'a dyn Fn(ObjectId, &str) -> Option<usize>,
}
