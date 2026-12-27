use xrf_game_serialization::StateSerialize;

/// Player's summary for a list of saves.
#[derive(Clone, Debug, Default, PartialEq, StateSerialize)]
pub struct SavePlayer {
  pub name: String,
  /// Health, from 0 to 1.
  pub health: f32,
}
