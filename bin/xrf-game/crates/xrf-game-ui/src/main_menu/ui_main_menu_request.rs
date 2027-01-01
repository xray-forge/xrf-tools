/// Request of the main menu: a console line to run, the saves window in place of the buttons, or a preset of a
/// difficulty.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UiMainMenuRequest {
  Line(String),
  Saves,
  Preset { difficulty: String, preset: String },
}
