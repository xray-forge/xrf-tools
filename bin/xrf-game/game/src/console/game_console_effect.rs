/// What a console line asks of play beyond the settings, which it sets in the store, and the running game, which it
/// reads or sends commands to itself: applied by play after the line runs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GameConsoleEffect {
  Quit,
}
