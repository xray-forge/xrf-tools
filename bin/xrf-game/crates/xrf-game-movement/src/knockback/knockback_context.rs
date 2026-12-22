use xrf_game_contract::Hit;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{Online, Store};

use crate::character_body::CharacterBody;
use crate::mover::Mover;

/// What a knockback step reads and the movers it launches.
pub struct KnockbackContext<'a> {
  /// The tick's hits, which took their health before.
  pub hits: &'a [Hit],
  pub movers: &'a mut Store<Mover, Online>,
  /// The bodies of those moved by keys, which stand or are in the air.
  pub bodies: &'a Store<CharacterBody, Online>,
  /// Read for who lives: the dead move no more.
  pub objects: &'a ObjectRegistry,
  /// Returns a creature's mass in kilograms.
  pub mass: &'a dyn Fn(ObjectId) -> f32,
}
