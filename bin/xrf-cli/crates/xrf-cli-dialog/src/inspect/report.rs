use serde::Serialize;
use xrf_dialog::DialogDescriptor;

/// Report of `dialog inspect`: one dialog with the file it was read from, and the other files declaring its id.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DialogInspectReport {
  pub dialog: DialogDescriptor,
  /// Logical paths of the other files declaring the id, in order; `--file` selects one.
  pub also_declared_in: Vec<String>,
}
