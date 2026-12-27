/// Node of a `DevtoolsGraph`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DevtoolsGraphNode {
  pub name: String,
  /// Whether it is where the graph's owner stands now, drawn filled.
  pub is_current: bool,
  /// Whether nothing leaves it, drawn with a double border.
  pub is_final: bool,
}
