/// Treatment of a field in a save and in the digest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StateFieldKind {
  /// Saved by name and digested in declaration order; the default.
  Saved,
  /// Neither saved nor digested, from `#[state(transient = "why")]`.
  Transient,
  /// Digested but not saved, from `#[state(derived = "why")]`; the type rebuilds it after a load.
  Derived,
}
