/// What was clicked in a panel's list: one of its names, or its empty choice where it offers one.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum DeveloperComboPick {
  Name(String),
  Empty,
}
