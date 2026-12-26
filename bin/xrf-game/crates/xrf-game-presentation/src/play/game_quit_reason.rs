use crate::console::flight::game_console_source::GameConsoleSource;

/// Reason play was asked to end, for the log's exit line.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameQuitReason {
  /// Window's close button, or the system's quit (Cmd+Q, a log-out).
  Window,
  /// `quit` console line, with its source.
  Console(GameConsoleSource),
  /// Bridge's `game_quit` to a game it attached to.
  BridgeAsked,
  /// End of the bridge's input under `--mcp`, caused by its `game_quit` to a game it started or by its own exit.
  BridgeEnded,
}

impl GameQuitReason {
  /// Describes the reason for the exit line.
  pub(crate) fn describe(self) -> String {
    match self {
      Self::Window => String::from("the window was closed or the system asked the game to quit"),
      Self::Console(source) => format!("`quit` from {}", source.get_name()),
      Self::BridgeAsked => String::from("the bridge asked the game to quit"),
      Self::BridgeEnded => String::from("the bridge's input ended, by its `game_quit` or its exit"),
    }
  }
}
