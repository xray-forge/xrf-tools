use xrf_game_archive::Archived;

/// Player's summary for a list of saves.
#[derive(Clone, Debug, Default, PartialEq, Archived)]
pub struct SavePlayer {
  pub name: String,
  /// Health, from 0 to 1.
  pub health: f32,
}
