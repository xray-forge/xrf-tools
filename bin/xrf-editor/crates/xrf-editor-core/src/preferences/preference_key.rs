/// Name of a stored preference, spelled `<owner>.<value>`, such as `window.geometry`. Each owner declares its keys
/// beside their values.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PreferenceKey(&'static str);

impl PreferenceKey {
  pub const fn new(name: &'static str) -> Self {
    Self(name)
  }

  /// Returns the name as the file spells it.
  pub const fn as_str(&self) -> &'static str {
    self.0
  }
}
