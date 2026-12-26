use serde::Serialize;
use xrf_game_definition::Definition;

/// The bones hits count alike on.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct BoneZone {
  /// The bones of the creature's model it covers.
  pub bones: Vec<String>,
  /// What the health a burn or a wound takes is multiplied by.
  #[field(min = 0)]
  pub hit: f32,
  /// What the size of the wound it opens is multiplied by.
  #[field(min = 0)]
  pub wound: f32,
}
