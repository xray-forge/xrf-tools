use crate::console_value::ConsoleValue;

/// Listed command argument at its position: its name and every accepted value. Declared from the list the command
/// parses, so `help <command>` and completion offer exactly what it accepts.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConsoleArgument {
  /// Argument name as `help` shows it, such as `kind`, `view` or `switch`.
  pub name: String,
  /// Accepted values in list order.
  pub values: Vec<ConsoleValue>,
}

impl ConsoleArgument {
  /// Creates argument `name` accepting `values`.
  pub fn new(name: impl Into<String>, values: impl IntoIterator<Item = ConsoleValue>) -> Self {
    Self {
      name: name.into(),
      values: values.into_iter().collect(),
    }
  }

  /// Describes it for `help <command>`, such as `kind: squads, smarts, switch`.
  pub fn describe(&self) -> String {
    let names: Vec<&str> = self.values.iter().map(|value| value.name.as_str()).collect();

    format!("{}: {}", self.name, names.join(", "))
  }
}
