use xrf_game_objects::{StateDigest, StateHasher};

// todo: move difficulty to one game-wide setting the weapons, death loot and health read; a holder carries it until
// then.
/// The game's difficulty, which picks the player's hit power among a weapon's (`ESingleGameDifficulty`); everyone
/// else hits at the master's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WeaponDifficulty {
  Novice,
  #[default]
  Stalker,
  Veteran,
  Master,
}

impl StateDigest for WeaponDifficulty {
  fn digest(&self, hasher: &mut StateHasher) {
    hasher.write_tag(match self {
      Self::Novice => 0,
      Self::Stalker => 1,
      Self::Veteran => 2,
      Self::Master => 3,
    });
  }
}
