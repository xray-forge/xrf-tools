use serde::Serialize;
use xrf_dialog::DialogReferenceDescriptor;

/// Report of `dialog find`: the searched names and every element that names one of them.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DialogFindReport {
  /// Searched info portions, as given.
  pub infos: Vec<String>,
  /// Searched script functions, as given.
  pub functors: Vec<String>,
  /// Every matching element, in file, dialog and document order.
  pub references: Vec<DialogReferenceDescriptor>,
}
