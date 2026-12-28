use crate::panel::about::devtools_about_section::DevtoolsAboutSection;

/// Contents of the About panel.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DevtoolsAbout {
  pub sections: Vec<DevtoolsAboutSection>,
  /// Everything as text, for the clipboard.
  pub text: String,
}
