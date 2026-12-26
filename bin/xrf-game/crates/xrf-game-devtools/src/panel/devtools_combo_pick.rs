/// Clicked entry of a picker: a name, or the empty word when the list offers it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum DevtoolsComboPick {
  Name(String),
  Empty,
}
