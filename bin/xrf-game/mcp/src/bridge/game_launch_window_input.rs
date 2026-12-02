use serde::Deserialize;

/// Whether window keyboard and mouse play in a bridge-started game, as `game_start`'s `window_input` and
/// `--window-input` name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameLaunchWindowInput {
  /// Window input plays, the game's default.
  On,
  /// Only bridge input plays, so focused window input moves nothing; the console's `window_input on` restores it.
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
