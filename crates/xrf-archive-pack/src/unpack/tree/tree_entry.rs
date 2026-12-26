use xrf_fs::HostRelativePath;

/// One entry to write below the destination root.
pub(crate) struct TreeEntry<T> {
  /// Source of the payload, such as a volume descriptor or a mounted entry.
  pub(crate) source: T,
  /// Host path relative to the destination root.
  pub(crate) relative: HostRelativePath,
  /// Whether the entry is a directory record without a payload.
  pub(crate) is_directory: bool,
}
