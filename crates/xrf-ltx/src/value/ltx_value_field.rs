use std::fmt::{Display, Formatter, Result as FormatResult};

use crate::value::LtxValue;

/// Field of a record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LtxValueField {
  pub name: String,
  pub value: LtxValue,
}

impl Display for LtxValueField {
  /// Writes `name = value`.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
    write!(formatter, "{} = {}", self.name, self.value)
  }
}
