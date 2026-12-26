use std::time::{Duration, Instant};

/// Result of one overlay build, passed to the developer tools.
#[derive(Clone, Copy, Debug)]
pub struct GameOverlayBuilt {
  pub began: Instant,
  pub game_side: Duration,
  /// Whether a copy found nothing selected; the tools then copy the rows of their drawer.
  pub is_copy_unselected: bool,
}
