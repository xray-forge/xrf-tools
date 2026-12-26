/// Operation a section header's prefix asks for.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LtxSectionOperation {
  /// `[section]`: declare it.
  #[default]
  Declare,
  /// `![section]`: override an existing one; the engine drops it when the section does not exist.
  Override,
  /// `@[section]`: override it, creating an empty base first when it does not exist.
  SafeOverride,
  /// `!![section]`: delete it after everything else resolves.
  Delete,
}

impl LtxSectionOperation {
  /// Returns whether this is a DLTX operation rather than a plain declaration.
  pub fn is_patch(&self) -> bool {
    !matches!(self, Self::Declare)
  }

  /// Returns the prefix that spells the operation.
  pub fn as_prefix(&self) -> &'static str {
    match self {
      Self::Declare => "",
      Self::Override => "!",
      Self::SafeOverride => "@",
      Self::Delete => "!!",
    }
  }
}
