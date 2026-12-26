use serde::{Deserialize, Serialize};
use xrf_collections::OrderedMap;
use xrf_vfs::XrayRoots;

use crate::project::descriptor::dialog_file_descriptor::DialogFileDescriptor;
use crate::project::dialog_finding::DialogFinding;
use crate::project::dialog_project_mode::DialogProjectMode;

/// Index of an opened dialog project.
///
/// Holds the prefixes it was read from, because the mode and any overrides decide them and a later read must use the
/// same ones.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct DialogProjectDescriptor {
  pub mode: DialogProjectMode,
  /// Roots the project was opened over.
  pub roots: XrayRoots,
  /// Logical prefix the dialogs were read from.
  pub dialogs_prefix: String,
  /// Logical prefix dialog text is read from.
  pub translations_prefix: String,
  /// Whether every file is loose, so an edit of any can be saved.
  pub is_editable: bool,
  /// Languages the text tree offers.
  pub languages: Vec<String>,
  /// Number of distinct translation keys in the text tree.
  pub text_keys: usize,
  /// Files by logical path, in logical-path order.
  #[cfg_attr(feature = "typescript-bindings", specta(type = xrf_collections::HashMap<String, DialogFileDescriptor>))]
  pub files: OrderedMap<String, DialogFileDescriptor>,
  pub findings: Vec<DialogFinding>,
}
