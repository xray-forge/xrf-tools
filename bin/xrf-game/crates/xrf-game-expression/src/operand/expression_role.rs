use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_serialization::{StateReader, StateSerialize, StateWriter};

/// Part that an entity plays in what a condition is evaluated for, by its name, such as `killer`.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ExpressionRole(Arc<str>);

impl ExpressionRole {
  /// Name of the role of whom or what an event is about.
  pub const SUBJECT: &'static str = "subject";

  pub fn new(name: &str) -> Self {
    Self(Arc::from(name))
  }

  /// Returns the word a text names it by.
  pub fn get_name(&self) -> &str {
    &self.0
  }
}

impl StateSerialize for ExpressionRole {
  fn write<W: StateWriter>(&self, writer: &mut W) {
    self.0.write(writer);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    Arc::<str>::read(reader).map(Self)
  }
}
