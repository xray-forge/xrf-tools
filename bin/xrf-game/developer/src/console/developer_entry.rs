use crate::console::developer_entry_kind::DeveloperEntryKind;

/// Console row: kind and single-line text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeveloperEntry {
  pub kind: DeveloperEntryKind,
  pub text: String,
}
