use clap::ValueEnum;

/// Whether the window's own keyboard, mouse and gamepads play from the start, as `--window-input` names it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum GameWindowInputArgument {
  /// The window's input plays, as for anyone sitting at the game.
  #[default]
  On,
  /// Only the control endpoint's input plays, so a run an agent drives holds its pose whatever reaches the focused
  /// window; the console's `window_input on` gives the window its input back.
  Off,
}
