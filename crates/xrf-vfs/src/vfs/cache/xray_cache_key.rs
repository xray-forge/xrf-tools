use std::any::TypeId;

use crate::input::XrayRevision;

/// Identity of a retained value: its type, and the copy and revision it was parsed from.
///
/// The copy is the path in its opened source, not the logical path, so every search that answers with the copy shares
/// the value. The source is named by its mount's opening, because forks sharing the cache may mount different sources
/// at one id, and two single volumes of one directory share a root path.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct XrayCacheKey {
  type_id: TypeId,
  opening: u64,
  path: String,
  revision: XrayRevision,
}

impl XrayCacheKey {
  /// Creates the key of type `T` parsed from the copy at `path` in the source opened as `opening`, at `revision`.
  pub(crate) fn of<T: 'static>(opening: u64, path: &str, revision: XrayRevision) -> Self {
    Self {
      type_id: TypeId::of::<T>(),
      opening,
      path: path.to_owned(),
      revision,
    }
  }

  /// Returns whether the value was parsed from this copy, whatever its type or revision.
  pub(crate) fn is_copy(&self, opening: u64, path: &str) -> bool {
    self.opening == opening && self.path == path
  }

  pub(crate) fn get_opening(&self) -> u64 {
    self.opening
  }

  pub(crate) fn get_path(&self) -> &str {
    &self.path
  }

  pub(crate) fn get_revision(&self) -> XrayRevision {
    self.revision
  }
}
