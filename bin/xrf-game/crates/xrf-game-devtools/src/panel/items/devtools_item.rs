/// One item section the items panel lists, as the game fills it: its category by index, the texts its row and tooltip
/// show, and its picture's size in inventory cells with the URI it is drawn from while the game has one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DevtoolsItem {
  pub section: String,
  /// Its category's index in `DevtoolsItems::categories`.
  pub category: usize,
  /// The name a player reads.
  pub name: String,
  /// One line under its name: weight and cost.
  pub brief: String,
  /// Its tooltip's lines under its section: class and description.
  pub details: Vec<String>,
  /// Its picture's cells across and down, which size it, whatever its pixels.
  pub cells: [u32; 2],
  /// The image it is drawn from; `None` while the game decodes it or has none.
  pub picture: Option<String>,
}
