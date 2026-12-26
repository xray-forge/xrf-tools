use crate::project::dialog_project_mode::DialogProjectMode;

/// Logical prefixes of the dialogs and their text inside the roots.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DialogProjectLayout {
  pub mode: DialogProjectMode,
  /// Dialogs prefix replacing the mode's default.
  pub dialogs_prefix: Option<String>,
  pub translations_prefix: Option<String>,
  /// Whether the text tree is left unread, so phrases show their keys.
  pub is_text_skipped: bool,
}

impl DialogProjectLayout {
  pub fn new(mode: DialogProjectMode) -> Self {
    Self {
      mode,
      dialogs_prefix: None,
      translations_prefix: None,
      is_text_skipped: false,
    }
  }

  /// Returns the prefix dialogs are read from.
  pub fn get_dialogs_prefix(&self) -> &str {
    self
      .dialogs_prefix
      .as_deref()
      .unwrap_or(DialogProjectMode::DIALOGS_PREFIX)
  }

  /// Returns the prefix dialog text is read from.
  pub fn get_translations_prefix(&self) -> &str {
    self
      .translations_prefix
      .as_deref()
      .unwrap_or_else(|| self.mode.get_translations_prefix())
  }
}
