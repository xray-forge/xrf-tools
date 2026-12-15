use std::time::{Duration, Instant};

/// What one build of the game's overlay leaves its tools to follow: when the draw building it began, how long the
/// game's side took before the host built, and whether a copy asked in it found no field's selection.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GameOverlayBuilt {
  pub began: Instant,
  pub game_side: Duration,
  /// Whether a copy found nothing selected, which the tools answer with the rows their drawer shows.
  pub is_copy_unselected: bool,
}
