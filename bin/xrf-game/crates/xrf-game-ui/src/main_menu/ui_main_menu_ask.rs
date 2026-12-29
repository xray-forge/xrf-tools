/// Request of a main menu button: a console line to run, or the saves window in place of the buttons.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UiMainMenuAsk {
  Line(String),
  Saves,
}
