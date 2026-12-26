/// Request of a main menu button: a console line to run, the saves window in place of the buttons, or the next
/// difficulty for a new game.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UiMainMenuAsk {
  Line(String),
  Saves,
  Difficulty,
}
