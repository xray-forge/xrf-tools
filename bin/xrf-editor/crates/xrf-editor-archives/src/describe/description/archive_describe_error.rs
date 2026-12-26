use serde::Serialize;

/// Reason an entry was not described.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ArchiveDescribeError {
  /// Format without a describer, in a file that is not a chunked container either. The extension keeps its authored
  /// spelling and is empty for a name without one.
  NoDescriber { extension: String },
  /// Entry larger than the read policy allows for a read of the whole payload.
  TooLarge { size: u64, maximum: u64 },
}
