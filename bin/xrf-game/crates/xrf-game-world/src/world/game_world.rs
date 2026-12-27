use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_serialization::StateSerialize;

use crate::random::random_streams::RandomStreams;

/// State that the game's steps read and write, reachable by one borrow: the objects, the player, the random streams and
/// the stores.
///
/// The game defines the stores `S`, grouped by domain, since their row types are in the crates that write them. A save
/// keeps the world whole, and the digest covers it.
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct GameWorld<S = ()> {
  #[state(required)]
  pub objects: ObjectRegistry,
  /// Player's object, whose record the registry keeps for the whole game.
  #[state(required)]
  pub player: ObjectId,
  #[state(required)]
  pub random: RandomStreams,
  /// Per-object stores. One that a save lacks reads as its default.
  #[state(required)]
  pub stores: S,
}
