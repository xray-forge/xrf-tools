use xrf_game_console::ConsoleAnswer;

/// A console line ready for the drawer: what was typed, and its answer.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameConsoleShown {
  pub text: String,
  pub answer: ConsoleAnswer,
}
