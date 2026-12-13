/// What a main menu button asks: a console line for the game to run, or the saves window in place of the buttons.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UiMainMenuAsk {
  Line(String),
  Saves,
}
