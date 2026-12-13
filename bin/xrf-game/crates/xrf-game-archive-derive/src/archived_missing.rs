use syn::Path;

/// What a field a save lacks reads as, or what a field no save holds starts as.
pub(crate) enum ArchivedMissing {
  /// Its type's `Default`.
  Default,
  /// The function `#[archived(default = "path")]` names.
  With(Path),
  /// Nothing: a save without it is refused, `#[archived(required)]`, for a field no default can stand for.
  Refused,
}
