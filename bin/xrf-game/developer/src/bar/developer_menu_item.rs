/// One item of a bar's menu: what it says, the console line a click asks, shown beside it as its hint, and whether it
/// is marked, as an open panel is.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeveloperMenuItem {
  pub label: String,
  pub line: String,
  pub is_checked: bool,
}

impl DeveloperMenuItem {
  /// An item saying `label` that asks `line`, unmarked.
  pub fn new(label: impl Into<String>, line: impl Into<String>) -> Self {
    Self {
      label: label.into(),
      line: line.into(),
      is_checked: false,
    }
  }
}
