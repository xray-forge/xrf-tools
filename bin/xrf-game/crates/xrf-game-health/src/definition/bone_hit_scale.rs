use serde::Serialize;
use xrf_game_definition::Definition;

/// How a hit on a bone counts. xray16: the parameters `CDamageManager` gives a `CBoneInstance`.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct BoneHitScale {
  /// What the health a burn or a wound takes is multiplied by.
  #[field(default = 1.0, min = 0)]
  pub hit: f32,
  /// What the size of the wound it opens is multiplied by.
  #[field(default = 1.0, min = 0)]
  pub wound: f32,
}

impl Default for BoneHitScale {
  /// Counting a hit whole.
  fn default() -> Self {
    Self { hit: 1.0, wound: 1.0 }
  }
}
