use serde::Deserialize;

/// Whether the window's own keyboard and mouse play in a game the bridge starts, as `game_start`'s `window_input` and
/// the game's `--window-input` name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameLaunchWindowInput {
  /// They play, as for anyone sitting at the game: the game's default.
  On,
  /// Only the bridge's input plays, so whatever reaches the focused window moves nothing; the console's
  /// `window_input on` gives them back.
  Off,
}

impl GameLaunchWindowInput {
  /// The choice as the game's command line names it.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::On => "on",
      Self::Off => "off",
    }
  }
}
