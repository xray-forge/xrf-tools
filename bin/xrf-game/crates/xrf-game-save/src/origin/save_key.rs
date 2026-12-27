use xrf_game_archive::Archived;

/// Entry of a game data table at the time of a save.
#[derive(Clone, Debug, Default, PartialEq, Eq, Archived)]
pub struct SaveKey {
  pub name: String,
  /// Fingerprint of what the entry said; `None` for one built into the game.
  pub fingerprint: Option<u64>,
}
