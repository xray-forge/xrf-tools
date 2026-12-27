use syn::Path;

/// Value of a field that a save lacks, or that is never saved.
pub(crate) enum StateMissing {
  /// `Default` of the field's type.
  Default,
  /// Result of the function named by `#[state(default = "path")]`.
  With(Path),
  /// No value: `#[state(required)]` refuses a save without the field.
  Refused,
}
