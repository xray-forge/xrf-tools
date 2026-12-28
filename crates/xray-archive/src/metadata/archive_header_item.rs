/// One `name = value` line of a volume's `[header]`, as the engine reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArchiveHeaderItem {
  /// Name before the first `=`, trimmed, with its case kept.
  pub key: String,
  /// Value after the first `=`, without its comment and unquoted whitespace, quotes kept. Empty when there is none.
  pub value: String,
}
