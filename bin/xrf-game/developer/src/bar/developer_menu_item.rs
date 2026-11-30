/// One item of a bar's menu: what it says, the console line a click asks, shown beside it as its hint, whether it is
/// marked, as an open panel is, and whether it begins a group of the menu, drawn with a line above it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeveloperMenuItem {
  /// What it says.
  pub label: String,
  /// The console line a click asks, shown beside it as its hint.
  pub line: String,
  /// Whether it is marked, as an open panel is.
  pub is_checked: bool,
  /// Whether it begins a group of the menu, drawn with a line above it.
  pub is_group_start: bool,
}

impl DeveloperMenuItem {
  /// An item saying `label` that asks `line`, unmarked, in the group of the item before it.
  pub fn new(label: impl Into<String>, line: impl Into<String>) -> Self {
    Self {
      label: label.into(),
      line: line.into(),
      is_checked: false,
      is_group_start: false,
    }
  }
}
