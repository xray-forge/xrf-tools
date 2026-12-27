use xrf_game_serialization::StateSerialize;

/// Entry of a game data table at the time of a save.
#[derive(Clone, Debug, Default, PartialEq, Eq, StateSerialize)]
pub struct SaveKey {
  pub name: String,
  /// Fingerprint of what the entry said; `None` for one built into the game.
  pub fingerprint: Option<u64>,
}
