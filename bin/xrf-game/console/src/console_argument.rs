use crate::console_value::ConsoleValue;

/// One word a command takes from a list, at its place after the command's name: what it is called and every value it
/// takes. Declared once on the command from the list the command parses the word by, so `help <command>` and
/// completion offer what the command accepts.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConsoleArgument {
  /// What the word is, as `help` names it: `kind`, `view`, `switch`.
  pub name: String,
  /// Every value it takes, in the order listed.
  pub values: Vec<ConsoleValue>,
}

impl ConsoleArgument {
  /// The argument `name`, taking `values`.
  pub fn new(name: impl Into<String>, values: impl IntoIterator<Item = ConsoleValue>) -> Self {
    Self {
      name: name.into(),
      values: values.into_iter().collect(),
    }
  }

  /// The line `help <command>` shows for it: its name, then its values' names, as `kind: squads, smarts, switch`.
  pub fn describe(&self) -> String {
    let names: Vec<&str> = self.values.iter().map(|value| value.name.as_str()).collect();

    format!("{}: {}", self.name, names.join(", "))
  }
}
