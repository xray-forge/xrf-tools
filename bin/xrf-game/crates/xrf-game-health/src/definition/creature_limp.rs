use serde::Serialize;
use xrf_game_definition::Definition;

/// Where a condition of a creature, its health or its stamina, has it limp, unable to run: from below one threshold
/// until above a higher one, so it cannot flicker at a boundary.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct CreatureLimp {
  /// The value below which it starts.
  #[field(min = 0)]
  pub begin: f32,
  /// The value above which it may end.
  #[field(min = 0)]
  pub end: f32,
}
