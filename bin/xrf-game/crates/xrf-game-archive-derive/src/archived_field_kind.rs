/// Treatment of a field in a save and in the digest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ArchivedFieldKind {
  /// Saved by name and digested in declaration order; the default.
  Saved,
  /// Neither saved nor digested, from `#[archived(transient = "why")]`.
  Transient,
  /// Digested but not saved, from `#[archived(derived = "why")]`; the type rebuilds it after a load.
  Derived,
}
