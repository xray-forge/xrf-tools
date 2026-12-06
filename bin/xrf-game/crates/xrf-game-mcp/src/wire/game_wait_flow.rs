use serde::{Deserialize, Serialize};

/// Where the game's flow stands, as a `flow` wait names it and the status read's `flow` gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameWaitFlow {
  /// No game runs and none loads: the menu shows.
  Menu,
  /// A game loads under the loading view.
  Loading,
  /// A game is played, its menu open over it or not.
  Playing,
}
