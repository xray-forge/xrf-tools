use clap::builder::{PossibleValuesParser, TypedValueParser};

/// Value a flag offers, with its name on the command line.
#[derive(Clone, Copy, Debug)]
pub struct ArgumentChoice<T> {
  pub name: &'static str,
  pub value: T,
}

impl<T: Copy + Send + Sync + 'static> ArgumentChoice<T> {
  pub const fn new(name: &'static str, value: T) -> Self {
    Self { name, value }
  }

  /// Returns a parser from the names in `table` to their values; any other name is a usage error that lists them.
  pub fn parser(table: &'static [Self]) -> impl TypedValueParser<Value = T> {
    PossibleValuesParser::new(table.iter().map(|choice| choice.name)).map(move |name: String| {
      table
        .iter()
        .find(|choice| choice.name == name)
        .expect("Expected every possible value to name a choice of the table")
        .value
    })
  }
}
