/// `DeveloperTable` column: header name, and whether it holds right-aligned numbers or left-aligned text.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DeveloperTableColumn {
  name: &'static str,
  is_number: bool,
}

impl DeveloperTableColumn {
  /// Creates a left-aligned text column, for names, word ids or states.
  pub fn text(name: &'static str) -> Self {
    Self { name, is_number: false }
  }

  /// Creates a right-aligned number column; cells may be blank or a dash.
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
