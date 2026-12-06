use xrf_game_objects::{ObjectId, ObjectRegistry, StateDigest, StateHasher};

use crate::archive::digest_archive::DigestArchive;
use crate::archive::state_archive::StateArchive;
use crate::random::random_streams::RandomStreams;
use crate::world::world_stores::WorldStores;

/// The game's state reachable by one borrow, as Bevy's `World` is: the object registry, the player's id, the game's
/// random streams and the per-object stores grouped by domain (`S`), which the composing game names since their row
/// types live in the crates whose rules write them. It is a plain struct of public parts, so the composing state lends
/// each step the parts its context names, and a walk (`archive`) names every part for saves and digests.
#[derive(Clone, Debug, PartialEq)]
pub struct GameWorld<S = ()> {
  pub objects: ObjectRegistry,
  /// Player object, whose record the registry holds for the whole game.
  pub player: ObjectId,
  pub random: RandomStreams,
  pub stores: S,
}

impl<S: WorldStores> GameWorld<S> {
  /// Walks every part, each named saved or transient; a new part does not build until it is listed here.
  pub fn archive(&self, archive: &mut dyn StateArchive) {
    let Self {
      objects,
      player,
      random,
      stores,
    } = self;

    archive.save("objects", objects);
    archive.save("player", player);
    archive.save("random", random);
    stores.archive(archive);
  }
}

impl<S: WorldStores> StateDigest for GameWorld<S> {
  /// Digests the parts the walk saves.
  fn digest(&self, hasher: &mut StateHasher) {
    self.archive(&mut DigestArchive { hasher });
  }
}
