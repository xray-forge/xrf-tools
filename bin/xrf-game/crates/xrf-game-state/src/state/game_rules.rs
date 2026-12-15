use xrf_game_archive::Archived;
use xrf_game_contract::Difficulty;

/// The rules a game is played by, chosen for the whole game and kept across levels: saved and digested beside its
/// progress, so a load and a replay play by the rules the game was played by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Archived)]
pub struct GameRules {
  /// The hit power of the player's shots and the counts of a dead stalker's drops.
  pub difficulty: Difficulty,
}
