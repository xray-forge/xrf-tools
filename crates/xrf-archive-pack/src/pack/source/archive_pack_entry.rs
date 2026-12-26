use std::path::PathBuf;

use crate::pack::source::ArchivePackOrigin;

/// One file selected for packing: its archive name and the place its bytes are read from.
#[derive(Clone, Debug)]
pub(crate) struct ArchivePackEntry {
  /// Authored name, relative to the source root, with `\` separators. The engine folds its case on registration.
  pub(crate) name: String,
  pub(crate) origin: ArchivePackOrigin,
}

impl ArchivePackEntry {
  /// Creates an entry for a file on the host.
  pub(crate) fn of_host(name: impl Into<String>, path: impl Into<PathBuf>) -> Self {
    Self {
      name: name.into(),
      origin: ArchivePackOrigin::Host(path.into()),
    }
  }

  /// Creates an entry for a file of a mounted world, by its engine name.
  pub(crate) fn of_mounted(name: impl Into<String>) -> Self {
    Self {
      name: name.into(),
      origin: ArchivePackOrigin::Mounted,
    }
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use super::{ArchivePackEntry, ArchivePackOrigin};

  #[test]
  fn an_origin_costs_no_more_than_the_host_path_it_replaced() {
    // A real tree has hundreds of thousands of entries, so the enum must stay the size of its path.
    assert_eq!(size_of::<ArchivePackOrigin>(), size_of::<PathBuf>());
    assert_eq!(
      size_of::<ArchivePackEntry>(),
      size_of::<String>() + size_of::<PathBuf>()
    );
  }
}
