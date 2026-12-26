use serde::{Deserialize, Serialize};

/// Stage of the game's flow, in a `flow` wait and in the status read's `flow`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameWaitFlow {
  /// The menu shows, with no game running or loading.
  Menu,
  /// A game is loading under the loading view.
  Loading,
  /// A game is running, with or without the menu open over it.
  Playing,
}
