use crate::console::developer_entry_kind::DeveloperEntryKind;

/// One row of the console: what it is, and its text on one line.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeveloperEntry {
  pub kind: DeveloperEntryKind,
  pub text: String,
}
