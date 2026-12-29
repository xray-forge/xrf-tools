use xrf_game_serialization::StateSerialize;

/// Player's summary for a list of saves, and what a load needs to know of it before the body is read.
#[derive(Clone, Debug, Default, PartialEq, StateSerialize)]
pub struct SavePlayer {
  pub name: String,
  /// Section of its creature. The game reads the player's settings from it before it opens the save.
  pub section: String,
  /// Health, from 0 to 1.
  pub health: f32,
}
