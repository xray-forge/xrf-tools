/// Bar menu item: label, the console line a click requests (shown as a hint), check state, and whether it starts a
/// group.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeveloperMenuItem {
  /// Label.
  pub label: String,
  /// Console line a click requests, shown as a hint.
  pub line: String,
  /// Whether it is checked, as for an open panel.
  pub is_checked: bool,
  /// Whether it starts a group, drawn with a separator above.
  pub is_group_start: bool,
}

impl DeveloperMenuItem {
  /// Creates an unchecked item labelled `label` requesting `line`, in the previous item's group.
  pub fn new(label: impl Into<String>, line: impl Into<String>) -> Self {
    Self {
      label: label.into(),
      line: line.into(),
      is_checked: false,
      is_group_start: false,
    }
  }
}
