use serde::Serialize;
use xrf_game_definition::Definition;

/// One of the sounds that play together when a weapon does something.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct WeaponSoundLayer {
  /// The sounds it may play, under `sounds`, one drawn each time.
  pub files: Vec<String>,
  /// How many times their own volume they play at.
  #[field(default = 1.0, min = 0)]
  pub volume: f32,
}
