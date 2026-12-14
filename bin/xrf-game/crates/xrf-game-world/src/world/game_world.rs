use xrf_game_archive::Archived;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::random::random_streams::RandomStreams;

/// The game's state reachable by one borrow, as Bevy's `World` is: the object registry, the player's id, the game's
/// random streams and the per-object stores grouped by domain (`S`), which the composing game names since their row
/// types live in the crates whose rules write them. It is a plain struct of public parts, so the composing state lends
/// each step the parts its context names; archived whole, it is the world a save keeps and the digest covers.
#[derive(Clone, Debug, PartialEq, Archived)]
pub struct GameWorld<S = ()> {
  #[archived(required)]
  pub objects: ObjectRegistry,
  /// Player object, whose record the registry holds for the whole game.
  #[archived(required)]
  pub player: ObjectId,
  #[archived(required)]
  pub random: RandomStreams,
  /// The stores, which a save holds as a whole; a store inside them a save lacks reads as its own default.
  #[archived(required)]
  pub stores: S,
}
