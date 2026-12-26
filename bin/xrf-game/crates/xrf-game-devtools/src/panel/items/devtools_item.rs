/// Item section listed by the items panel, which the game fills.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DevtoolsItem {
  pub section: String,
  /// Index of the category in `DevtoolsItems::categories`.
  pub category: usize,
  /// Name shown to the player.
  pub name: String,
  /// Line under the name: weight and cost.
  pub brief: String,
  /// Lines of the tooltip under the section: class and description.
  pub details: Vec<String>,
  /// Size of the picture in inventory cells, across and down, regardless of its pixels.
  pub cells: [u32; 2],
  /// URI of the picture; `None` while the game decodes it or has none.
  pub picture: Option<String>,
}
