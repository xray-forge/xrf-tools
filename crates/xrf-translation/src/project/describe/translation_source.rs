use serde::{Deserialize, Serialize};

/// Place of one language's copy of a file: its logical path, and its physical path when the file is loose.
///
/// An archived copy has no physical path and cannot be edited, since the bytes of a `.db` volume are not edited in
/// place.
///
/// The physical path is only for display. Its portable form loses names that are not Unicode, and any `\` a host allows
/// in a name. A save uses the logical path (`TranslationEditor::render_edits`) and commits through the VFS.
#[derive(Clone, Debug, Default, Eq, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct TranslationSource {
  pub logical_path: String,
  pub physical_path: Option<String>,
}

impl TranslationSource {
  pub fn new(logical_path: impl Into<String>, physical_path: Option<String>) -> Self {
    Self {
      logical_path: logical_path.into(),
      physical_path,
    }
  }

  /// Returns whether an edit of this copy can be written back.
  pub fn is_editable(&self) -> bool {
    self.physical_path.is_some()
  }
}
