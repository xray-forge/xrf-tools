use xrf_error::XrfResult;
use xrf_game_server::GameLoadRequest;

use crate::launch::game_tree_options::GameTreeOptions;
use crate::launch::windowed::game_launch_endpoint::GameLaunchEndpoint;
use crate::launch::windowed::game_window_options::GameWindowOptions;
use crate::launch::windowed::game_windowed_start::GameWindowedStart;

/// A run in a window: the tree it plays, what it opens on, and its window, endpoint and settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameWindowedPlan {
  /// The tree every game of the run is started on.
  pub tree: GameTreeOptions,
  /// What the window opens on.
  pub start: GameWindowedStart,
  /// The window, endpoint and settings.
  pub window: GameWindowOptions,
}

impl GameWindowedPlan {
  /// Returns the game the run starts at once; `None` when it opens on the menu.
  ///
  /// # Errors
  ///
  /// Returns an error when no tree is found, or the replay's header or the save does not read or names no spawn.
  pub fn read_request(&self) -> XrfResult<Option<GameLoadRequest>> {
    self.start.read_request(self.tree.read_root()?)
  }

  /// Returns whether a person is taken to watch the run, so a dialog may wait for them: not for a bridge's child
  /// (`--mcp`) or a replay ending the run at its end, which a tool starts.
  pub fn is_attended(&self) -> bool {
    !self.start.is_exit_at_end() && self.window.endpoint != Some(GameLaunchEndpoint::Streams)
  }
}
