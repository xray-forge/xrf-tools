use crate::console::devtools_entry_kind::DevtoolsEntryKind;

/// Console row: kind and single-line text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DevtoolsEntry {
  pub kind: DevtoolsEntryKind,
  pub text: String,
}
