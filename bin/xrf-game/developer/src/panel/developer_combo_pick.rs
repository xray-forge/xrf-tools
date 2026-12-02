/// Clicked picker entry: a name, or the empty choice when offered.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum DeveloperComboPick {
  Name(String),
  Empty,
}
