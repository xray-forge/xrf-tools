use xrf_game_objects::{ObjectId, ObjectRegistry, StateDigest, StateHasher};

use crate::archive::digest_archive::DigestArchive;
use crate::archive::state_archive::StateArchive;
use crate::random::random_streams::RandomStreams;

/// The game's state reachable by one borrow, as Bevy's `World` is: the object registry, the player's id and the game's
/// random streams, beside which per-object data joins as stores grouped by domain. It is a plain struct of public
/// parts, so the composing state lends each system the parts its context names, and a walk (`archive`) names every
/// part for saves and digests.
#[derive(Clone, Debug, PartialEq)]
pub struct GameWorld {
  pub objects: ObjectRegistry,
  /// Player object, whose record the registry holds for the whole game.
  pub player: ObjectId,
  pub random: RandomStreams,
}

impl GameWorld {
  /// Walks every part, each named saved or transient; a new part does not build until it is listed here.
  pub fn archive(&self, archive: &mut dyn StateArchive) {
    let Self {
      objects,
      player,
      random,
    } = self;

    archive.save("objects", objects);
    archive.save("player", player);
    archive.save("random", random);
  }
}

impl StateDigest for GameWorld {
  /// Digests the parts the walk saves.
  fn digest(&self, hasher: &mut StateHasher) {
    self.archive(&mut DigestArchive { hasher });
  }
}
