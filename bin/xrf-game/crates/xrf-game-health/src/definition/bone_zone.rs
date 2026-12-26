use serde::Serialize;
use xrf_game_definition::Definition;

/// Bones on which hits have the same effect.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct BoneZone {
  /// Bones of the creature's model in the zone.
  pub bones: Vec<String>,
  /// Factor on the health that a burn or a wound takes.
  #[field(min = 0)]
  pub hit: f32,
  /// Factor on the size of the wound the hit opens.
  #[field(min = 0)]
  pub wound: f32,
}
