use serde::Serialize;
use xrf_game_definition::Definition;

/// Push of a blast.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct BlastPush {
  /// Least speed at which it shoves a body.
  #[field(min = 0, unit = "metres a second")]
  pub shove: f32,
}
