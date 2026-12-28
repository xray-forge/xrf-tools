use crate::panel::about::devtools_about_row::DevtoolsAboutRow;

/// Titled rows of the About panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DevtoolsAboutSection {
  pub title: String,
  pub rows: Vec<DevtoolsAboutRow>,
}
