use std::time::Duration;

use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_math::glam::Vec3;

use crate::release::body_release_config::BodyReleaseConfig;

/// What a body release is decided from: the registry, the rules, where the player stands, the loop's tick and tick
/// length, and whether a body may go, its rule and hook asked together.
#[derive(Clone, Copy)]
pub struct BodyReleaseScene<'a> {
  pub objects: &'a ObjectRegistry,
  pub config: &'a BodyReleaseConfig,
  /// Where the player stands, corpses within `min_distance` of it staying.
  pub player: Vec3,
  /// The loop tick now.
  pub tick: u64,
  /// How long a tick is, timing how long a corpse has lain.
  pub step: Duration,
  /// Whether a body may be released now (`canReleaseObjectCorpse`, then the `death.can_release` hook).
  pub can_release: &'a dyn Fn(ObjectId) -> bool,
}
