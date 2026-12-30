/// What was done to the pictures of one file.
#[derive(Default)]
pub(crate) struct FileLink {
  /// Pictures replaced by references.
  pub(crate) linked: usize,
  /// References to textures that are not in the file's own tree.
  pub(crate) elsewhere: usize,
  /// Files beside the model with a picture that it does not name any more.
  pub(crate) unused: Vec<String>,
  /// Why each of the other pictures was left.
  pub(crate) kept: Vec<String>,
  /// Bytes the file lost, or `None` when it stays as it was.
  pub(crate) saved: Option<u64>,
}
