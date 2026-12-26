use std::path::PathBuf;

/// Place an entry's bytes are read from.
#[derive(Clone, Debug)]
pub(crate) enum ArchivePackOrigin {
  /// File on the host at the path the source walk found.
  Host(PathBuf),
  /// File of the mounted world, under the entry's own name.
  Mounted,
}
