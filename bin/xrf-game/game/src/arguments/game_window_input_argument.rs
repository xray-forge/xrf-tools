use clap::ValueEnum;

/// Whether window input plays from the start, as `--window-input` names it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum GameWindowInputArgument {
  /// Window input plays.
  #[default]
  On,
  /// Only control endpoint input plays, so an agent-driven run holds its pose; `window_input on` restores the window.
  Off,
}
