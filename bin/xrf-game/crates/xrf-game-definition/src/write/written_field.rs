/// A field of a definition being written.
#[derive(Clone, Debug)]
pub(crate) struct WrittenField {
  /// The part whose header it stands under, empty for the definition's own.
  pub(crate) part: String,
  /// Its path in that part.
  pub(crate) name: String,
  pub(crate) text: String,
  /// Whether the definition says the same without it.
  pub(crate) is_default: bool,
}

impl WrittenField {
  /// Returns its path in the definition.
  pub(crate) fn get_path(&self) -> String {
    if self.part.is_empty() {
      self.name.clone()
    } else {
      format!("{}.{}", self.part, self.name)
    }
  }

  /// Returns whether it stands in the part at `path`.
  pub(crate) fn is_in(&self, path: &str) -> bool {
    self
      .get_path()
      .strip_prefix(path)
      .is_some_and(|rest| rest.starts_with('.'))
  }
}
