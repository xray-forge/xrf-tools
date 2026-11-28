/// A column of a `DeveloperTable`: the name its header shows, and whether it holds numbers, which line up on the right,
/// or text, which lines up on the left.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DeveloperTableColumn {
  name: &'static str,
  is_number: bool,
}

impl DeveloperTableColumn {
  /// A column of text, lined up on the left, as names, ids written as words, or states.
  pub fn text(name: &'static str) -> Self {
    Self { name, is_number: false }
  }

  /// A column of numbers, lined up on the right; a cell may be blank or a dash where there is none.
  pub fn number(name: &'static str) -> Self {
    Self { name, is_number: true }
  }

  pub fn get_name(&self) -> &'static str {
    self.name
  }

  pub fn is_number(&self) -> bool {
    self.is_number
  }
}
