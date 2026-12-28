/// Place in the source that an address belongs to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct SourceLocation {
  pub(crate) function: Option<String>,
  pub(crate) file: Option<String>,
  pub(crate) line: Option<u32>,
}
