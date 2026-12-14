use xrf_game_archive::Archived;

// todo: move difficulty to one game-wide setting the weapons, death loot and health read; a holder carries it until
// then.
/// The game's difficulty, which picks the player's hit power among a weapon's (`ESingleGameDifficulty`); everyone
/// else hits at the master's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Archived)]
pub enum WeaponDifficulty {
  #[archived(tag = 0)]
  Novice,
  #[archived(tag = 1)]
  #[default]
  Stalker,
  #[archived(tag = 2)]
  Veteran,
  #[archived(tag = 3)]
  Master,
}
