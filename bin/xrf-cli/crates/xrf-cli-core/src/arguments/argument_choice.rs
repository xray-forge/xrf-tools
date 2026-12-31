use clap::builder::{PossibleValue, PossibleValuesParser, TypedValueParser};

/// Value a flag offers, with its name on the command line.
#[derive(Clone, Copy, Debug)]
pub struct ArgumentChoice<T> {
  pub name: &'static str,
  /// Effect of choosing the name, where the name alone does not say it.
  pub help: Option<&'static str>,
  pub value: T,
}

impl<T: Copy + Send + Sync + 'static> ArgumentChoice<T> {
  pub const fn new(name: &'static str, value: T) -> Self {
    Self {
      name,
      help: None,
      value,
    }
  }

  /// Creates a choice whose help explains it.
  pub const fn explained(name: &'static str, value: T, help: &'static str) -> Self {
    Self {
      name,
      help: Some(help),
      value,
    }
  }

  /// Returns a parser from the names in `table` to their values; any other name is a usage error that lists them.
  pub fn parser(table: &'static [Self]) -> impl TypedValueParser<Value = T> {
    PossibleValuesParser::new(
      table
        .iter()
        .map(|choice| PossibleValue::new(choice.name).help(choice.help)),
    )
    .map(move |name: String| {
      table
        .iter()
        .find(|choice| choice.name == name)
        .expect("Expected every possible value to name a choice of the table")
        .value
    })
  }
}
