use serde::Serialize;
use xrf_game_definition::Definition;

/// Effect of a hit on a bone. xray16: the parameters `CDamageManager` gives a `CBoneInstance`.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct BoneHitScale {
  /// Factor on the health that a burn or a wound takes.
  #[field(default = 1.0, min = 0)]
  pub hit: f32,
  /// Factor on the size of the wound the hit opens.
  #[field(default = 1.0, min = 0)]
  pub wound: f32,
}

impl Default for BoneHitScale {
  /// Creates a scale that counts hits in full.
  fn default() -> Self {
    Self { hit: 1.0, wound: 1.0 }
  }
}
