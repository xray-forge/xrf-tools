use clap::builder::{PossibleValuesParser, TypedValueParser};

/// One value a flag offers, by the name the command line spells it.
#[derive(Clone, Copy, Debug)]
pub struct ArgumentChoice<T> {
  pub name: &'static str,
  pub value: T,
}

impl<T: Copy + Send + Sync + 'static> ArgumentChoice<T> {
  pub const fn new(name: &'static str, value: T) -> Self {
    Self { name, value }
  }

  /// Parses one of `table`'s names into its value, any other being a usage error that lists them.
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
