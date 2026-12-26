use syn::Path;

/// Value of a field that a save lacks, or that is never saved.
pub(crate) enum ArchivedMissing {
  /// `Default` of the field's type.
  Default,
  /// Result of the function named by `#[archived(default = "path")]`.
  With(Path),
  /// No value: `#[archived(required)]` refuses a save without the field.
  Refused,
}
