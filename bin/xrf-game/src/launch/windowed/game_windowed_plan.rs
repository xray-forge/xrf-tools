use xrf_error::XrfResult;
use xrf_game_platform::PlatformDisplay;
use xrf_game_server::GameLoadRequest;

use crate::launch::game_tree_options::GameTreeOptions;
use crate::launch::windowed::game_launch_endpoint::GameLaunchEndpoint;
use crate::launch::windowed::game_window_options::GameWindowOptions;
use crate::launch::windowed::game_windowed_start::GameWindowedStart;

/// Run in a window: its tree, the game or menu it opens on, and its window options.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameWindowedPlan {
  /// Tree of every game the run starts.
  pub tree: GameTreeOptions,
  /// Menu or game the window opens on.
  pub start: GameWindowedStart,
  /// Window, endpoint and settings options.
  pub window: GameWindowOptions,
}

impl GameWindowedPlan {
  /// Returns the game the run starts at once; `None` when it opens on the menu.
  ///
  /// # Errors
  ///
  /// Returns an error when no tree is found, when the replay's header or the save does not read, or when the save holds
  /// no valid spawn name.
  pub fn read_request(&self) -> XrfResult<Option<GameLoadRequest>> {
    self.start.read_request(self.tree.read_root()?)
  }

  /// Returns whether a person is assumed to watch the run, so that a dialog or the menu may wait for them. Nobody
  /// watches a bridge's child (`--mcp`), a replay that ends the run, or a run that opens no window (`--offscreen`).
  pub fn is_attended(&self) -> bool {
    !self.start.is_exit_at_end()
      && self.window.endpoint != Some(GameLaunchEndpoint::Streams)
      && self.window.display != PlatformDisplay::Offscreen
  }
}
