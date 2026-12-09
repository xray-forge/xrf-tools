/// Place of an archived file relative to the gamedata directory.
pub(crate) enum EntryPlace {
  /// Inside it, at this engine identity.
  Logical(String),
  /// Outside it, at this normalized path relative to `$fs_root$`.
  Outside(String),
  /// Nowhere, since the authored name is not a valid X-Ray path.
  Unnamed,
}
