/// A click in the saves window, which the game turns into its console lines.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UiSavesAction {
  /// Loads the save named.
  Load(String),
  /// Deletes the save named, once its confirm was clicked.
  Delete(String),
  /// Saves the game played under the name typed.
  Save(String),
  /// Goes back to the main menu's buttons.
  Back,
}
