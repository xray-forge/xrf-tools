use std::time::Duration;

use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_math::glam::Vec3;

use crate::release::body_release_config::BodyReleaseConfig;

/// Data that decides which bodies are released.
#[derive(Clone, Copy)]
pub struct BodyReleaseScene<'a> {
  pub objects: &'a ObjectRegistry,
  pub config: &'a BodyReleaseConfig,
  /// Position of the player. Corpses within `min_distance` of it stay.
  pub player: Vec3,
  /// Current loop tick.
  pub tick: u64,
  /// Length of a tick, which times how long a corpse has lain.
  pub step: Duration,
  /// Returns whether a body may be released now (`canReleaseObjectCorpse`, then the `death.can_release` hook).
  pub can_release: &'a dyn Fn(ObjectId) -> bool,
}
