/// What a field is to a save and the digest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ArchivedFieldKind {
  /// Saved by name and digested in order: the default.
  Saved,
  /// Neither saved nor digested, `#[archived(transient = "why")]`: made again or meaningless after a load.
  Transient,
  /// Digested, not saved, `#[archived(derived = "why")]`: an index the type rebuilds from what it reads.
  Derived,
}
