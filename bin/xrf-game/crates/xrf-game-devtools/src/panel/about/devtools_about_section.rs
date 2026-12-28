use crate::panel::property::devtools_property::DevtoolsProperty;

/// Titled rows of the About panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DevtoolsAboutSection {
  pub title: String,
  pub rows: Vec<DevtoolsProperty>,
}
