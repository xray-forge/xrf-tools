/// A path into one of the crate's own modules, as `crate::<module>` writes it.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct ModuleUse {
  /// Empty where the path hides its module, as `crate::{…}` and `super::super::` do.
  pub(super) module: String,
  pub(super) line: usize,
}
