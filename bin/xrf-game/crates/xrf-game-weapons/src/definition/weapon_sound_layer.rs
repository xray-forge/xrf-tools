use serde::Serialize;
use xrf_game_definition::Definition;

/// Sound that plays together with the other layers of a weapon's event.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct WeaponSoundLayer {
  /// Sound files under `sounds`. One is drawn each time.
  pub files: Vec<String>,
  /// Factor on the volume of the files.
  #[field(default = 1.0, min = 0)]
  pub volume: f32,
}
