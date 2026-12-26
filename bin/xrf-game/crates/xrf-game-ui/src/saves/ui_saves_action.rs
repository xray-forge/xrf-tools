/// A click in the saves window, which the game turns into its console lines.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UiSavesAction {
  /// Loads the named save.
  Load(String),
  /// Deletes the named save, after confirmation.
  Delete(String),
  /// Saves the current game under the typed name.
  Save(String),
  /// Returns to the main menu's buttons.
  Back,
}
