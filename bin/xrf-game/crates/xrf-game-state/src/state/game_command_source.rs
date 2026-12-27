use serde::{Deserialize, Serialize};

/// Sender of a [`crate::GameCommand`]. Recordings keep it, and it never changes how the command applies.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameCommandSource {
  /// Player's keys, windows and menus.
  Player,
  /// Line typed in a console, the drawer's or a windowless run's.
  Console,
  /// Script of the simulation.
  Script,
  /// Developer panels and the control bridge.
  Tools,
  /// Game's own server, as when it enters a level it read.
  Server,
}
