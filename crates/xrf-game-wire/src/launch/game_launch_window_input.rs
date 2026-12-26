use serde::Deserialize;

/// Whether the window's keyboard and mouse control a game started by a bridge, the value of `game_start`'s
/// `window_input` and of `--window-input`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameLaunchWindowInput {
  /// Window input reaches the game, the default.
  On,
  /// Only bridge input reaches the game, even in a focused window; the console's `window_input on` restores the
  /// window's.
  Off,
}

impl GameLaunchWindowInput {
  /// Returns the command-line name.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::On => "on",
      Self::Off => "off",
    }
  }
}
