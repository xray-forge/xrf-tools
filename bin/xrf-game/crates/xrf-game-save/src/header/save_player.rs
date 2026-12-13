use xrf_game_objects::Archived;

/// The player as a list of saves shows it.
#[derive(Clone, Debug, Default, PartialEq, Archived)]
pub struct SavePlayer {
  pub name: String,
  /// Health, 0 to 1.
  pub health: f32,
}
