use crate::console::flight::game_console_source::GameConsoleSource;

/// Why play was asked to end, which the exit line logs, so a log tells a closed window from a `quit` or the bridge.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameQuitReason {
  /// The platform asked: the window's close button, or the system's quit (Cmd+Q, a log-out).
  Window,
  /// A `quit` console line, from where it was entered.
  Console(GameConsoleSource),
  /// The bridge's `game_quit` to a game it attached to.
  BridgeAsked,
  /// The bridge's input ended under `--mcp`, which serves nobody after it: its `game_quit` to a game it started closes
  /// it, as the bridge's own exit does.
  BridgeEnded,
  /// `export-shaders` wrote the shaders, all the run was for.
  ShadersExported,
  /// A `quit` line of the `console` verb's input.
  InputQuit,
  /// The `console` verb's input ended.
  InputEnded,
}

impl GameQuitReason {
  /// Says why play ended, for the exit line.
  pub(crate) fn describe(self) -> String {
    match self {
      Self::Window => String::from("the window was closed or the system asked the game to quit"),
      Self::Console(source) => format!("`quit` from {}", source.get_name()),
      Self::BridgeAsked => String::from("the bridge asked the game to quit"),
      Self::BridgeEnded => String::from("the bridge's input ended, by its `game_quit` or its exit"),
      Self::ShadersExported => String::from("the shaders were exported"),
      Self::InputQuit => String::from("`quit` from the console's input"),
      Self::InputEnded => String::from("the console's input ended"),
    }
  }
}
