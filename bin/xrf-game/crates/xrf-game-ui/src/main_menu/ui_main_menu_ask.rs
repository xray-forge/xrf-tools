/// What a main menu button asks: a console line for the game to run, the saves window in place of the buttons, or the
/// next difficulty for the game its Start or New game starts.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UiMainMenuAsk {
  Line(String),
  Saves,
  Difficulty,
}
