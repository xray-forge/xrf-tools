use serde::Serialize;

/// Project revision of the change that last affected an input. Zero means unchanged since it was mounted, as archived
/// entries always are. Serialized as a bare number.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(transparent)]
pub struct XrayRevision(#[cfg_attr(feature = "typescript-bindings", specta(type = u64))] u64);

impl XrayRevision {
  /// Revision of everything unchanged since it was mounted.
  pub const MOUNTED: Self = Self(0);

  pub fn get(self) -> u64 {
    self.0
  }

  /// Returns the revision after this one.
  pub fn next(self) -> Self {
    Self(self.0 + 1)
  }

  /// Creates a revision from its number.
  pub(crate) const fn from_count(revision: u64) -> Self {
    Self(revision)
  }
}
