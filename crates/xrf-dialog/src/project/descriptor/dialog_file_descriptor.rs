use serde::{Deserialize, Serialize};

use crate::project::descriptor::dialog_summary_descriptor::DialogSummaryDescriptor;

/// Dialog file of a project, keyed by its logical path.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct DialogFileDescriptor {
  /// Host path of a loose file; absent for an archived one.
  pub physical_path: Option<String>,
  /// Whether an edit can be written back, false for an archived file.
  pub is_editable: bool,
  /// Encoding the file was decoded with, which a rewrite must use.
  pub encoding: String,
  pub dialogs: Vec<DialogSummaryDescriptor>,
}
