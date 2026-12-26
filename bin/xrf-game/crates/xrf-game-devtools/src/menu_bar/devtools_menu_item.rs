/// Item of a menu, which runs a console line when clicked.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DevtoolsMenuItem {
  /// Label.
  pub label: String,
  /// Console line that a click runs, shown as a hint.
  pub line: String,
  /// Whether the item has a check mark, as for an open panel.
  pub is_checked: bool,
  /// Whether the item starts a group, with a separator above.
  pub is_group_start: bool,
}

impl DevtoolsMenuItem {
  /// Creates an unchecked item that runs `line`, in the previous item's group.
  pub fn new(label: impl Into<String>, line: impl Into<String>) -> Self {
    Self {
      label: label.into(),
      line: line.into(),
      is_checked: false,
      is_group_start: false,
    }
  }
}
