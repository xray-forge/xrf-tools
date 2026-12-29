use xrf_game_overlay::OverlayImages;
use xrf_game_server::GameServerSaves;
use xrf_game_state::{GameDefinitions, GameRules};

/// State of the run that the main menu shows in one frame.
pub(crate) struct GameMainMenuSource<'a> {
  /// Whether a game runs, which the menu then shows over.
  pub(crate) is_over_game: bool,
  /// Definitions of the tree; `None` until the run's host is built.
  pub(crate) definitions: Option<&'a GameDefinitions>,
  /// Rules of the running game; `None` without one, and until its loop published them.
  pub(crate) rules: Option<&'a GameRules>,
  /// Whether the running game replays a recording, which takes no change.
  pub(crate) is_replaying: bool,
  /// Saves of the run; `None` for a run that keeps none.
  pub(crate) saves: Option<&'a GameServerSaves>,
  /// Leases of the saves' thumbnails.
  pub(crate) images: &'a OverlayImages,
}
