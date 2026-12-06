use xrf_game_alife::Alife;
use xrf_game_objects::{ObjectId, ObjectRegistry, StateDigest, StateHasher};

use crate::time::game_time::GameTime;

/// Game progress a save holds, kept across levels: seed, game time, objects, A-Life and the player object.
#[derive(Clone, Debug, PartialEq)]
pub struct GameProgress {
  pub seed: u64,
  pub time: GameTime,
  pub objects: ObjectRegistry,
  pub alife: Alife,
  /// Player object, whose record the registry holds for the whole game.
  pub player: ObjectId,
}

impl StateDigest for GameProgress {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      seed,
      time,
      objects,
      alife,
      player,
    } = self;

    seed.digest(hasher);
    time.digest(hasher);
    objects.digest(hasher);
    alife.digest(hasher);
    player.digest(hasher);
  }
}
